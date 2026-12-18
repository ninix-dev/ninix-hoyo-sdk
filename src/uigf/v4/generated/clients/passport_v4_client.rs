// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::v4::generated::clients::PassportV4SessionApiClient;
use azure_core::{
    Result,
    fmt::SafeDebug,
    http::{ClientOptions, Pipeline, Url},
    tracing,
};

/// 使用 V4 接口校验合法取得的 LToken Cookie。
#[tracing::client]
pub struct PassportV4Client {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

/// 创建 [`PassportV4Client`](PassportV4Client) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportV4ClientOptions {
    /// 设置客户端的可选参数。
    pub client_options: ClientOptions,
}

impl PassportV4Client {
    /// 创建无需身份验证的 `PassportV4Client`。
    ///
    /// # 参数
    ///
    /// * `endpoint` 为服务地址。
    /// * `options` 为客户端的可选配置。
    #[tracing::new("UIGF.Mihoyo.PassportV4")]
    pub fn with_no_credential(
        endpoint: &str,
        options: Option<PassportV4ClientOptions>,
    ) -> Result<Self> {
        let options = options.unwrap_or_default();
        let endpoint = Url::parse(endpoint)?;
        if !endpoint.scheme().starts_with("http") {
            return Err(azure_core::Error::with_message(
                azure_core::error::ErrorKind::Other,
                format!("{endpoint} must use http(s)"),
            ));
        }
        Ok(Self {
            endpoint,
            pipeline: Pipeline::new(
                option_env!("CARGO_PKG_NAME"),
                option_env!("CARGO_PKG_VERSION"),
                options.client_options,
                Vec::default(),
                Vec::default(),
                None,
            ),
        })
    }

    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// 返回新的 `PassportV4SessionApiClient` 实例。
    #[tracing::subclient]
    pub fn get_passport_v4_session_api_client(&self) -> PassportV4SessionApiClient {
        PassportV4SessionApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }
}
