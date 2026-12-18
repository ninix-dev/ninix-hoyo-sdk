use super::{Error, History, Region};
use memchr::memmem;
use std::{collections::BTreeMap, fmt};
use url::{Url, form_urlencoded};

const MAX_LINK: usize = 32 * 1024;
const HISTORIES: [History; 4] = [
    History::Genshin,
    History::Beyond,
    History::StarRail,
    History::Zenless,
];
const REGIONS: [Region; 2] = [Region::China, Region::Global];

pub(crate) fn is_endpoint(base: &str) -> bool {
    HISTORIES
        .iter()
        .any(|&h| REGIONS.iter().any(|&r| h.is_api(base, r)))
}

impl History {
    fn event(self, region: Region) -> &'static str {
        match (self, region) {
            (Self::Genshin, Region::China) => {
                "https://webstatic.mihoyo.com/hk4e/event/e20190909gacha"
            }
            (Self::Genshin, Region::Global) => {
                "https://gs.hoyoverse.com/genshin/event/e20190909gacha"
            }
            (Self::Beyond, Region::China) => {
                "https://webstatic.mihoyo.com/hk4e/event/e20250716gacha"
            }
            (Self::Beyond, Region::Global) => {
                "https://gs.hoyoverse.com/genshin/event/e20250716gacha"
            }
            (Self::StarRail, Region::China) => {
                "https://webstatic.mihoyo.com/hkrpg/event/e20211215gacha"
            }
            (Self::StarRail, Region::Global) => {
                "https://gs.hoyoverse.com/hkrpg/event/e20211215gacha"
            }
            (Self::Zenless, Region::China) => {
                "https://webstatic.mihoyo.com/nap/event/e20230424gacha"
            }
            (Self::Zenless, Region::Global) => "https://gs.hoyoverse.com/nap/event/e20230424gacha",
        }
    }

    fn api(self, region: Region, pool: u32) -> String {
        let (game, path) = match self {
            Self::Genshin => ("hk4e", "/gacha_info/api/getGachaLog"),
            Self::Beyond => ("hk4e", "/gacha_info/api/getBeyondGachaLog"),
            Self::StarRail if matches!(pool, 21 | 22) => {
                ("hkrpg", "/common/hkrpg_gacha_record/api/getLdGachaLog")
            }
            Self::StarRail => ("hkrpg", "/common/hkrpg_gacha_record/api/getGachaLog"),
            Self::Zenless => ("nap", "/common/gacha_record/api/getGachaLog"),
        };
        let domain = match region {
            Region::China => ".mihoyo.com",
            Region::Global => "-sg.hoyoverse.com",
        };
        format!("https://public-operation-{game}{domain}{path}")
    }

    fn is_api(self, base: &str, region: Region) -> bool {
        base == self.api(region, 0) || (self == History::StarRail && base == self.api(region, 21))
    }

    fn accepts_biz(self, region: Region, value: &str) -> bool {
        let game = match self {
            Self::Genshin | Self::Beyond => "hk4e",
            Self::StarRail => "hkrpg",
            Self::Zenless => "nap",
        };
        value.split_once('_').is_some_and(|(key, server)| {
            key == game
                && matches!(
                    (region, server),
                    (Region::China, "cn" | "bilibili") | (Region::Global, "global")
                )
        })
    }
}

/// 临时授权仅保存在内存中，不支持序列化。调试输出会隐藏授权参数。
#[derive(Clone)]
pub struct Grant {
    history: History,
    region: Region,
    fields: BTreeMap<String, String>,
    pub(super) uid: Option<u64>,
}

impl fmt::Debug for Grant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Grant")
            .field("history", &self.history)
            .field("region", &self.region)
            .finish_non_exhaustive()
    }
}

impl Grant {
    pub fn history(&self) -> History {
        self.history
    }
    pub fn region(&self) -> Region {
        self.region
    }

    /// 比较两份授权的历史类型、发行区和密钥，忽略语言、时间戳和页码的变化。
    pub fn same_key(&self, other: &Self) -> bool {
        self.history == other.history
            && self.region == other.region
            && self.fields["authkey"] == other.fields["authkey"]
    }

    /// 从粘贴的官方历史页或已保存的规范接口地址识别游戏和发行区。
    pub fn parse(input: &str) -> Result<Self, Error> {
        let input = input.trim();
        if input.len() > MAX_LINK {
            return Err(Error::InvalidPage);
        }
        let (base, _) = input.split_once('?').ok_or(Error::InvalidPage)?;
        for history in HISTORIES {
            for region in REGIONS {
                if base.starts_with(history.event(region)) || history.is_api(base, region) {
                    return Self::from_page(input, history, region);
                }
            }
        }
        Err(Error::InvalidPage)
    }

    /// 仅供宿主加密保存的规范授权地址。调用方必须按官方响应确认的 UID 隔离存储。
    pub fn expose_for_storage(&self) -> String {
        self.canonical_url(0).into()
    }

    pub fn language(&self) -> &str {
        &self.fields["lang"]
    }

    /// 读取调用者已获授权的游戏历史缓存快照，优先使用末尾的完整记录。
    pub fn from_cache(data: &[u8], history: History, region: Region) -> Result<Self, Error> {
        Self::from_snapshot(data, history, Some(region))
    }

    pub(super) fn from_snapshot(
        data: &[u8],
        history: History,
        filter: Option<Region>,
    ) -> Result<Self, Error> {
        let mut error = Error::PageNotFound;
        for offset in memmem::rfind_iter(data, b"https://") {
            let bytes = &data[offset..];
            let Some(region) = REGIONS.into_iter().find(|&region| {
                filter.is_none_or(|wanted| wanted == region)
                    && bytes.starts_with(history.event(region).as_bytes())
            }) else {
                continue;
            };
            // 不把外部页面参数中嵌套的历史链接当成独立缓存条目。
            if offset > 0 && matches!(data[offset - 1], b'=' | b'?' | b'&' | b'#') {
                continue;
            }
            let n = bytes
                .iter()
                .take(MAX_LINK + 1)
                .take_while(|&&c| c.is_ascii_graphic() && !b"\"'<>\\".contains(&c))
                .count();
            if n > MAX_LINK {
                continue;
            }
            let Ok(text) = std::str::from_utf8(&bytes[..n]) else {
                continue;
            };
            if !text.contains("authkey=") {
                continue;
            }
            match Self::from_page(text, history, region) {
                Ok(grant) => return Ok(grant),
                Err(e) => error = e,
            }
        }
        Err(error)
    }

    /// 接受指定游戏的官方历史页和对应的 API 链接。不会访问传入的地址。
    pub fn from_page(input: &str, history: History, region: Region) -> Result<Self, Error> {
        let input = input.trim();
        if input.len() > MAX_LINK || input.chars().any(|c| c.is_control() || c == '\\') {
            return Err(Error::InvalidPage);
        }
        let (base, query) = input.split_once('?').ok_or(Error::InvalidPage)?;
        let page = base.strip_suffix("#/log").unwrap_or(base);
        if let Some(suffix) = page.strip_prefix(history.event(region)) {
            // 构建标签随版本变化。只检查活动路径、标签格式和页面文件名，不限定版本号或哈希长度。
            let tag = suffix
                .strip_suffix("/index.html")
                .or_else(|| suffix.strip_suffix('/'))
                .unwrap_or(suffix);
            if !tag.is_empty()
                && !tag.strip_prefix('-').is_some_and(|t| {
                    !t.is_empty()
                        && t.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
                })
            {
                return Err(Error::InvalidPage);
            }
        } else if !history.is_api(base, region) {
            return Err(Error::RegionMismatch);
        }
        let query = query.split('#').next().unwrap_or_default();
        if query.contains("://")
            || query.as_bytes().iter().enumerate().any(|(i, b)| {
                *b == b'%'
                    && !query
                        .as_bytes()
                        .get(i + 1..i + 3)
                        .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit))
            })
        {
            return Err(Error::InvalidPage);
        }
        let mut grant = Self {
            history,
            region,
            fields: BTreeMap::new(),
            uid: None,
        };
        // 游戏可能直接写入 Base64 中的加号。先转义加号，防止表单解析器将其替换为空格。
        let query = query.replace('+', "%2B");
        for (key, value) in form_urlencoded::parse(query.as_bytes()) {
            match key.as_ref() {
                "uid" | "game_uid" | "role_id" => {
                    let uid = value
                        .parse::<u64>()
                        .ok()
                        .filter(|&id| id > 0)
                        .ok_or(Error::InvalidPage)?;
                    if grant.uid.is_some_and(|previous| previous != uid) {
                        return Err(Error::AccountMismatch);
                    }
                    grant.uid = Some(uid);
                    continue;
                }
                "game_biz" if !history.accepts_biz(region, &value) => {
                    return Err(Error::RegionMismatch);
                }
                "authkey" | "authkey_ver" | "auth_appid" | "sign_type" | "lang" | "game_biz"
                | "game_version" | "region" | "gacha_id" | "no_joypad_close" | "device_type"
                | "init_type" | "timestamp" | "win_mode" | "game" | "plat_type" | "platform"
                | "business" | "gacha_category" | "channel_id" | "bundle_id" => (),
                _ => continue,
            }
            if value.contains('\u{fffd}')
                || value.chars().any(char::is_control)
                || grant
                    .fields
                    .insert(key.into_owned(), value.into_owned())
                    .is_some()
            {
                return Err(Error::InvalidPage);
            }
        }
        if grant
            .fields
            .get("authkey")
            .is_none_or(|v| v.is_empty() || v.chars().any(char::is_whitespace))
        {
            return Err(Error::InvalidPage);
        }
        grant.defaults();
        Ok(grant)
    }

    /// 接受用户已取得的未编码临时授权值，例如米游社接口的授权结果。
    pub fn from_key(key: &str, history: History, region: Region) -> Result<Self, Error> {
        if key.is_empty()
            || key.len() > MAX_LINK
            || key.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(Error::InvalidPage);
        }
        let mut grant = Self {
            history,
            region,
            fields: BTreeMap::from([("authkey".to_owned(), key.to_owned())]),
            uid: None,
        };
        grant.defaults();
        Ok(grant)
    }

    fn defaults(&mut self) {
        self.fields
            .entry("lang".into())
            .or_insert_with(|| "zh-cn".into());
        if matches!(self.history, History::Genshin | History::Beyond) {
            for (key, value) in [
                ("auth_appid", "webview_gacha"),
                ("authkey_ver", "1"),
                ("sign_type", "2"),
            ] {
                self.fields
                    .entry(key.into())
                    .or_insert_with(|| value.into());
            }
        }
    }

    fn canonical_url(&self, pool: u32) -> Url {
        let mut url = Url::parse(&self.history.api(self.region, pool)).expect("fixed API origin");
        url.query_pairs_mut().extend_pairs(&self.fields);
        url
    }

    pub(super) fn request(&self, pool: u32, page: u32, cursor: u64) -> Request {
        let mut url = self.canonical_url(pool);
        let pool_key = if self.history == History::Zenless {
            "real_gacha_type"
        } else {
            "gacha_type"
        };
        url.query_pairs_mut()
            .append_pair(pool_key, &pool.to_string())
            .append_pair("page", &page.to_string())
            .append_pair("size", &self.history.page_size().to_string())
            .append_pair("end_id", &cursor.to_string());
        Request { url, pool, page }
    }
}

/// 单页 GET 请求。只将非敏感的卡池与页码用于进度展示。
pub struct Request {
    pub(super) url: Url,
    pub pool: u32,
    pub page: u32,
}

impl Request {
    /// 通过宿主的同步传输请求本页。错误不会附带 URL 或上游错误正文。
    pub fn send(&self, transport: &impl crate::Transport) -> Result<Vec<u8>, Error> {
        transport
            .get(self.expose_url(), &[])
            .map_err(|_| Error::Network)
    }

    /// 仅供自定义 HTTP 传输使用。地址包含临时授权，严禁记录或分享。
    pub fn expose_url(&self) -> &str {
        self.url.as_str()
    }
}

impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Request")
            .field("pool", &self.pool)
            .field("page", &self.page)
            .finish_non_exhaustive()
    }
}
