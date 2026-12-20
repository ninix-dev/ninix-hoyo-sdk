//! 为生成的客户端提供动态签名（DS）。
//!
//! 由调用方在调用时提供盐值。此底层模块不维护盐值表，
//! 也不会在运行时查找盐值。已持有盐值的调用方可以
//! 在生成的客户端选项中调用 [`DsSigner::configure`]，
//! 为需要 DS 且未指定该请求头的操作自动附加签名。
//!
//! V1 签名使用 `salt={salt}&t={timestamp}&r={nonce}`。V2 还会追加实际发送的
//! 序列化请求体和排好序的查询串，追加格式为 `&b={body}&q={query}`。
//!
//! 本模块的所有 `Debug` 实现均隐藏盐值，
//! 防止诊断信息和异常消息泄露该值。

use std::sync::Arc;

use azure_core::error::ErrorKind;
use azure_core::http::headers::{HeaderName, HeaderValue};
use azure_core::http::policies::{Policy, PolicyResult};
use azure_core::http::{Body, ClientOptions, Context, Request};
use azure_core::Error;

use crate::ds_operation_map;

/// 携带 DS 签名的请求头。
const DS_HEADER: HeaderName = HeaderName::from_static("ds");

/// 生成 V1 随机串时可用的字符。
const LOWER_ALPHANUMERIC: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

/// 支持两种 DS 签名数据格式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DsGeneration {
    /// 签名格式为 `salt={salt}&t={timestamp}&r={nonce}`。
    V1,
    /// 签名格式为 `salt={salt}&t={timestamp}&r={nonce}&b={body}&q={query}`。
    V2,
}

/// 生成 DS 签名时可能遇到的错误。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DsError {
    /// 调用方未提供盐值。
    MissingSalt,
    /// V1 随机串必须恰好包含六个小写字母或数字。
    InvalidV1Nonce(String),
    /// V2 随机串只能包含数字。
    InvalidV2Nonce(String),
    /// 操作系统未提供生成随机串需要的随机字节。
    Entropy,
}

impl std::fmt::Display for DsError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DsError::MissingSalt => write!(formatter, "DS salt must be provided by the caller."),
            DsError::InvalidV1Nonce(nonce) => write!(
                formatter,
                "V1 DS nonce must contain exactly six lowercase alphanumeric characters, got '{nonce}'."
            ),
            DsError::InvalidV2Nonce(nonce) => {
                write!(formatter, "V2 DS nonce must be numeric, got '{nonce}'.")
            }
            DsError::Entropy => write!(formatter, "The operating system did not provide random bytes."),
        }
    }
}

impl std::error::Error for DsError {}

/// 在 `Debug` 输出中替换敏感的签名材料。
const REDACTED: &str = "<redacted>";

/// DS 签名算法的输入。
///
/// 调用方提供 `salt`。此底层模块不内置服务端的盐值，
/// 也不会在运行时查找盐值。
#[derive(Clone)]
pub struct DsSigningOptions {
    salt: String,
    generation: DsGeneration,
    body: Option<String>,
    query: Option<String>,
    timestamp: Option<u64>,
    nonce: Option<String>,
}

// 盐值属于敏感的签名材料，自动派生 `Debug` 会将其写入
// 日志和异常消息中。
impl std::fmt::Debug for DsSigningOptions {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DsSigningOptions")
            .field("salt", &REDACTED)
            .field("generation", &self.generation)
            .field("body", &self.body)
            .field("query", &self.query)
            .field("timestamp", &self.timestamp)
            .field("nonce", &self.nonce)
            .finish()
    }
}

impl DsSigningOptions {
    /// 使用调用方提供的盐值为 `generation` 构造签名输入。
    pub fn new(salt: impl Into<String>, generation: DsGeneration) -> Self {
        Self {
            salt: salt.into(),
            generation,
            body: None,
            query: None,
            timestamp: None,
            nonce: None,
        }
    }

    /// 设置 V2 签名使用的 HTTP 请求体，必须与实际序列化结果一致。
    pub fn with_body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// 设置 V2 的 HTTP 查询字符串，签名前会对各个参数片段排序。
    pub fn with_query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    /// 设置以秒为单位的 Unix 时间戳，便于复现签名。
    pub fn with_timestamp(mut self, timestamp: u64) -> Self {
        self.timestamp = Some(timestamp);
        self
    }

    /// 设置 V1 的六位随机串或 V2 的数字随机串，便于复现签名。
    pub fn with_nonce(mut self, nonce: impl Into<String>) -> Self {
        self.nonce = Some(nonce.into());
        self
    }
}

/// 生成的 DS 请求头及其签名输入。
#[derive(Clone, PartialEq, Eq)]
pub struct DsSignature {
    /// 用于 HTTP `DS` 请求头的值。
    pub value: String,
    /// 生成签名时使用的 Unix 时间戳，单位为秒。
    pub timestamp: u64,
    /// 生成签名时使用的随机串。
    pub nonce: String,
    /// [`DsSignature::payload`] 的小写十六进制 MD5 摘要。
    pub digest: String,
    /// 待签名的原始数据，含调用方提供的盐值。
    /// 此字段已从 `Debug` 输出中隐藏，请勿记录到日志。
    pub payload: String,
}

// `payload` 是 MD5 的输入，以 `salt=` 开头。自动派生 `Debug`
// 会泄露 `DsSigningOptions` 已隐藏的盐值。
impl std::fmt::Debug for DsSignature {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DsSignature")
            .field("value", &self.value)
            .field("timestamp", &self.timestamp)
            .field("nonce", &self.nonce)
            .field("digest", &self.digest)
            .field("payload", &REDACTED)
            .finish()
    }
}

/// 生成 DS 请求头，并返回用于复核签名的输入和结果。
pub fn create(options: &DsSigningOptions) -> Result<DsSignature, DsError> {
    create_with_canonical_query(options, &canonicalize_query(options.query.as_deref().unwrap_or_default()))
}

// H5 传入键值对象。解码后参数值本身可能包含 &，不能再按 URL 分隔符拆分排序。
pub(crate) fn create_with_canonical_query(options: &DsSigningOptions, query: &str) -> Result<DsSignature, DsError> {
    if options.salt.is_empty() {
        return Err(DsError::MissingSalt);
    }

    let timestamp = options.timestamp.unwrap_or_else(current_timestamp);
    let nonce = match &options.nonce {
        Some(nonce) => nonce.clone(),
        None => create_nonce(options.generation)?,
    };
    validate_nonce(options.generation, &nonce)?;

    let prefix = format!("salt={}&t={timestamp}&r={nonce}", options.salt);
    let payload = match options.generation {
        DsGeneration::V1 => prefix,
        DsGeneration::V2 => format!("{prefix}&b={}&q={query}", options.body.as_deref().unwrap_or_default()),
    };
    let digest = format!("{:x}", md5::compute(payload.as_bytes()));

    Ok(DsSignature {
        value: format!("{timestamp},{nonce},{digest}"),
        timestamp,
        nonce,
        digest,
        payload,
    })
}

/// 仅生成 HTTP `DS` 请求头所需的值。
pub fn create_header(options: &DsSigningOptions) -> Result<String, DsError> {
    create(options).map(|signature| signature.value)
}

/// 按参考桌面客户端的规则对已序列化的查询片段排序，
/// 用于 V2 签名。忽略开头的 `?`。
pub fn canonicalize_query(query: &str) -> String {
    let query = query.strip_prefix('?').unwrap_or(query);
    if query.is_empty() {
        return String::new();
    }

    let mut segments: Vec<&str> = query.split('&').collect();
    segments.sort_unstable();
    segments.join("&")
}

/// 为生成的客户端配置自动 DS 签名。
///
/// 每次尝试发送请求前，签名策略都会在传输层之前运行，
/// 确保签名覆盖实际发送的字节。如果已有非空的 `DS` 请求头，
/// 则保留该请求头。
pub struct DsSigner;

impl DsSigner {
    /// 向 `options` 追加 DS 签名策略，保留已有策略。
    pub fn configure(options: &mut ClientOptions, salt: impl Into<String>) -> Result<(), DsError> {
        let policy = DsSigner::create_policy(salt)?;
        options.per_try_policies.push(policy);
        Ok(())
    }

    /// 为自行构建请求管线的调用方创建签名策略。
    pub fn create_policy(salt: impl Into<String>) -> Result<Arc<dyn Policy>, DsError> {
        let salt = salt.into();
        if salt.is_empty() {
            return Err(DsError::MissingSalt);
        }

        Ok(Arc::new(DsSigningPolicy { salt }))
    }
}

struct DsSigningPolicy {
    salt: String,
}

// `Policy` 要求实现 `Debug`，而管线可能打印策略，
// 因此需要手动隐藏盐值。
impl std::fmt::Debug for DsSigningPolicy {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DsSigningPolicy")
            .field("salt", &REDACTED)
            .finish()
    }
}

#[async_trait::async_trait]
impl Policy for DsSigningPolicy {
    async fn send(
        &self,
        ctx: &Context,
        request: &mut Request,
        next: &[Arc<dyn Policy>],
    ) -> PolicyResult {
        self.sign(request)?;
        next[0].send(ctx, request, &next[1..]).await
    }
}

impl DsSigningPolicy {
    fn sign(&self, request: &mut Request) -> azure_core::Result<()> {
        let Some(generation) = ds_operation_map::generation(request.url().path()) else {
            return Ok(());
        };

        if let Some(existing) = request.headers().get_optional_str(&DS_HEADER) {
            if !existing.is_empty() {
                return Ok(());
            }
        }

        let options = DsSigningOptions::new(self.salt.clone(), generation)
            .with_body(request_body(request))
            .with_query(request.url().query().unwrap_or_default().to_owned());
        let signature = create(&options).map_err(to_azure_error)?;
        request.insert_header(DS_HEADER.clone(), HeaderValue::from(signature.value));
        Ok(())
    }
}

/// 读取生成的客户端放入请求体的序列化字节。
/// 流式请求体需要先缓冲才能签名，因此此处按空请求体处理。
fn request_body(request: &Request) -> String {
    match request.body() {
        Body::Bytes(bytes) => String::from_utf8_lossy(bytes).into_owned(),
        Body::SeekableStream(_) => String::new(),
    }
}

fn to_azure_error(error: DsError) -> Error {
    Error::with_message(ErrorKind::Other, error.to_string())
}

fn current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

fn create_nonce(generation: DsGeneration) -> Result<String, DsError> {
    match generation {
        DsGeneration::V1 => {
            let mut bytes = [0u8; 6];
            getrandom::fill(&mut bytes).map_err(|_| DsError::Entropy)?;
            Ok(bytes
                .iter()
                .map(|byte| LOWER_ALPHANUMERIC[usize::from(*byte) % LOWER_ALPHANUMERIC.len()] as char)
                .collect())
        }
        DsGeneration::V2 => {
            let mut bytes = [0u8; 4];
            getrandom::fill(&mut bytes).map_err(|_| DsError::Entropy)?;
            let value = u32::from_le_bytes(bytes);
            Ok((100_000 + (value % 100_000)).to_string())
        }
    }
}

fn validate_nonce(generation: DsGeneration, nonce: &str) -> Result<(), DsError> {
    match generation {
        DsGeneration::V1 => {
            let valid = nonce.len() == 6
                && nonce
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || byte.is_ascii_lowercase());
            if valid {
                Ok(())
            } else {
                Err(DsError::InvalidV1Nonce(nonce.to_owned()))
            }
        }
        DsGeneration::V2 => {
            if !nonce.is_empty() && nonce.bytes().all(|byte| byte.is_ascii_digit()) {
                Ok(())
            } else {
                Err(DsError::InvalidV2Nonce(nonce.to_owned()))
            }
        }
    }
}
