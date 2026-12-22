//! 米游社国服公开资料、绑定角色、游戏战绩和月度收入。
//! 传输由宿主提供。携带会话的请求只接受游戏、角色和预定义的查询类型。

use crate::{Game, Transport, ds};
use serde_json::Value;
use std::collections::HashSet;

mod avatar;
pub mod notes;
pub use avatar::{Avatar, avatar_id, avatars, display_name, role_avatar, roster};

#[cfg(test)]
mod tests;

pub const BINDING: &str =
    "https://passport-api.mihoyo.com/binding/api/getUserGameRolesByCookieToken";
pub(crate) const PROFILE: &str = "https://bbs-api.miyoushe.com/user/wapi/getUserFullInfo";
pub(crate) const RECORD: &str = "https://api-takumi-record.mihoyo.com";
const LEDGER: &str = "https://hk4e-api.mihoyo.com/event/ys_ledger";
const SR_LEDGER: &str = "https://api-takumi.mihoyo.com/event/srledger";
const ZZZ_LEDGER: &str = "https://api-takumi.mihoyo.com/event/nap_ledger";
/// 绳网月报仅这两个请求使用与战绩相同的设备字段。
pub const ZZZ_LEDGER_ENDPOINTS: [&str; 2] = [
    "https://api-takumi.mihoyo.com/event/nap_ledger/month_info",
    "https://api-takumi.mihoyo.com/event/nap_ledger/month_detail",
];
/// 绳网月报按菲林、母带、邦布券排序，母带类型沿用官方接口的拼写。
pub const MONTHLY_TYPES: [&str; 3] = ["PolychromesData", "MatserTapeData", "BooponsData"];
/// 国服战绩客户端与网页使用同一应用版本。
pub const VERSION: &str = "2.119.2";
pub const CHANNEL: &str = "miyousheluodi";
const RECORD_SALT: &str = "xV8v4Qu54lUKrEYFZkJhB8cuOh9Asafs";

/// Starward 0.19.6 的 GameRecordClientBase.HyperionUAContent。
pub fn user_agent() -> &'static str {
    static UA: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        format!(
            "Mozilla/5.0 (Linux; Android 17) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/157.0.0.0 Mobile Safari/537.36 miHoYoBBS/{VERSION}"
        )
    });
    &UA
}

fn common_headers() -> [(&'static str, &'static str); 2] {
    [("Accept", "application/json"), ("User-Agent", user_agent())]
}

/// 仅明确的会话错误会返回 [`Error::Expired`]。错误不包含请求、响应原文或传输错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("请提供本人有效的米游社会话，不要包含换行或其他请求头")]
    InvalidCookie,
    #[error("缺少米游社账号 ID，请重新登录")]
    MissingAccount,
    #[error("会话中的账号不一致，请重新登录")]
    ConflictingAccount,
    #[error("尚未获得战绩授权，请在官网重新登录")]
    MissingAuthorization,
    #[error("米游社公开资料与账号不符或信息不完整")]
    InvalidProfile,
    #[error("米游社连接失败，请检查网络后刷新")]
    Network,
    #[error("米游社请求签名失败，请稍后再试")]
    Signing,
    #[error("米游社返回的内容无法读取，请稍后再试")]
    InvalidResponse,
    #[error("米游社响应缺少状态码")]
    MissingCode,
    #[error("返回结果缺少战绩数据")]
    MissingData,
    #[error("米游社会话已失效，请重新登录")]
    Expired,
    #[error("米游社未开放这项数据，请在米游社战绩页检查展示设置")]
    Private,
    #[error("需要安全验证，请在米游社官方页面完成验证后刷新。")]
    Verification,
    #[error("米游社暂时限制了查询（5003）。如官方页面提示验证，请完成后再刷新。")]
    Restricted,
    #[error("米游社限制了查询（5003）。当前会话缺少设备信息，请通过官网重新登录同一账号。")]
    MissingDevice,
    #[error("查询次数已达限制，请稍后再试")]
    RateLimited,
    #[error("米游社暂时无法提供这项数据（错误码 {0}）")]
    Api(i64),
    #[error("缺少角色列表，请检查战绩 JSON 的 roles 字段")]
    MissingRoles,
    #[error("角色数量超出限制")]
    TooManyRoles,
    #[error("角色缺少受支持的 game_biz")]
    UnsupportedGame,
    #[error("返回的角色与所选游戏不符")]
    GameMismatch,
    #[error("角色 UID 或服务器格式无效")]
    InvalidRole,
    #[error("战绩中存在重复角色")]
    DuplicateRole,
    #[error("此游戏不支持该战绩模块")]
    UnsupportedQuery,
    #[error("战绩周期、月份、货币或页码无效")]
    InvalidQuery,
}

/// 校验米游社会话的请求头格式。是否已过期由服务端判断。
pub fn validate_cookie(cookie: &str) -> Result<(), Error> {
    if cookie.len() <= 16 * 1024
        && cookie.contains('=')
        && cookie.bytes().all(|c| c == b' ' || c.is_ascii_graphic())
    {
        Ok(())
    } else {
        Err(Error::InvalidCookie)
    }
}

/// 用户确认登录后，仅接收官方登录页授予的下列会话字段。
pub fn is_session_field(name: &str) -> bool {
    matches!(
        name,
        "account_id"
            | "account_id_v2"
            | "account_mid_v2"
            | "cookie_token"
            | "cookie_token_v2"
            | "ltoken"
            | "ltoken_v2"
            | "ltuid"
            | "ltuid_v2"
            | "ltmid_v2"
            | "stoken"
            | "stmid"
            | "mid"
            | "_MHYUUID"
            | "DEVICEFP"
            | "device_fp"
    )
}

/// 一个米游社账号的会话。`launch` 仅用于启动游戏，不能发送至战绩接口。
pub struct Session {
    pub id: String,
    pub records: String,
    pub launch: String,
}

impl Session {
    /// 网页活动只使用账号会话。设备字段由战绩客户端单独管理。
    pub(crate) fn web_cookie(&self) -> Result<String, Error> {
        Ok(RecordSession::parse(&self.records)?.cookie)
    }

    pub fn parse(cookie: &str) -> Result<Self, Error> {
        validate_cookie(cookie)?;
        let mut values = std::collections::BTreeMap::new();
        for part in cookie.split(';') {
            let Some((name, value)) = part.trim().split_once('=') else {
                continue;
            };
            if !is_session_field(name) || value.is_empty() {
                continue;
            }
            let name = if name == "device_fp" {
                "DEVICEFP"
            } else {
                name
            };
            if !(value.bytes().all(|b| b.is_ascii_graphic())
                && values.insert(name, value).is_none_or(|old| old == value))
            {
                return Err(Error::InvalidCookie);
            }
        }
        let ids = ["account_id_v2", "account_id", "ltuid_v2", "ltuid"];
        let mut found = ids.iter().filter_map(|k| values.get(k).copied());
        let id = found.next().ok_or(Error::MissingAccount)?;
        if !(id.bytes().all(|c| c.is_ascii_digit())
            && id.parse::<u64>().is_ok_and(|i| i > 0)
            && found.all(|other| other == id))
        {
            return Err(Error::ConflictingAccount);
        }
        if !(values.contains_key("cookie_token_v2") || values.contains_key("cookie_token")) {
            return Err(Error::MissingAuthorization);
        }
        let mut records = Vec::new();
        let mut launch = Vec::new();
        let can_login = values.contains_key("stoken")
            && ["mid", "stmid", "account_mid_v2"]
                .iter()
                .any(|k| values.contains_key(k));
        for (k, v) in values {
            if !matches!(k, "stoken" | "mid" | "stmid") {
                records.push(format!("{k}={v}"));
            }
            if can_login
                && matches!(
                    k,
                    "stoken" | "mid" | "stmid" | "account_mid_v2" | "DEVICEFP"
                )
            {
                launch.push(format!("{k}={v}"));
            }
        }
        Ok(Self {
            id: id.into(),
            records: records.join("; "),
            launch: launch.join("; "),
        })
    }
}

/// 校验米游社在线响应或备份中的状态码和数据格式。
pub fn check_response(response: &Value) -> Result<(), Error> {
    match response["retcode"].as_i64().ok_or(Error::MissingCode)? {
        0 if response["data"].is_object() => Ok(()),
        0 => Err(Error::MissingData),
        -100 | -101 | 10001 | 10002 => Err(Error::Expired),
        10102 => Err(Error::Private),
        1034 | 10035 | 10041 | 10053 => Err(Error::Verification),
        5003 => Err(Error::Restricted),
        10101 | -110 => Err(Error::RateLimited),
        code => Err(Error::Api(code)),
    }
}

fn decode_response(bytes: &[u8]) -> Result<Value, Error> {
    let mut response: Value = serde_json::from_slice(bytes).map_err(|_| Error::InvalidResponse)?;
    check_response(&response)?;
    Ok(response["data"].take())
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn first<'a>(values: &[&'a Value]) -> &'a Value {
    values
        .iter()
        .copied()
        .find(|v| !v.is_null() && v.as_str() != Some(""))
        .unwrap_or(&Value::Null)
}

fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.trim().chars().take(120).collect(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

pub struct PublicProfile {
    pub nickname: String,
    /// 已验证来源并移除查询参数和片段。下载时不可附带会话。
    pub avatar_url: Option<String>,
}

/// 验证战绩、资料和本地快照中的公开头像，去除临时参数。
pub fn avatar_url(raw: &str) -> Option<String> {
    let mut url = crate::checked_get(raw.split('#').next()?, &[])?;
    if !crate::official::avatar_source(&url) {
        return None;
    }
    url.set_query(None);
    Some(url.into())
}

/// 公开资料使用独立域名，只发送数字账号 ID 和公开来源页。
pub fn public_profile(transport: &dyn Transport, id: &str) -> Result<PublicProfile, Error> {
    let uid = id.parse::<u64>().map_err(|_| Error::InvalidProfile)?;
    let url = format!("{PROFILE}?uid={uid}");
    let mut headers = common_headers().to_vec();
    headers.push(("Referer", "https://www.miyoushe.com/"));
    let bytes = transport.get(&url, &headers).map_err(|_| Error::Network)?;
    let data = decode_response(&bytes)?;
    let info = &data["user_info"];
    if text(&info["uid"]) != id {
        return Err(Error::InvalidProfile);
    }
    let nickname = info["nickname"]
        .as_str()
        .ok_or(Error::InvalidProfile)?
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(40)
        .collect::<String>();
    if nickname.is_empty() {
        return Err(Error::InvalidProfile);
    }
    Ok(PublicProfile {
        nickname,
        avatar_url: info["avatar_url"].as_str().and_then(avatar_url),
    })
}

/// 从绑定列表取得的角色，不包含战绩、会话或请求地址。
pub struct Role {
    pub game: Game,
    pub uid: String,
    pub region: String,
    pub name: String,
    pub server: String,
    pub level: String,
}

pub(crate) fn validate_role(uid: &str, region: &str) -> Result<(), Error> {
    if (1..=20).contains(&uid.len())
        && uid.bytes().all(|b| b.is_ascii_digit())
        && (1..=32).contains(&region.len())
        && region
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        Ok(())
    } else {
        Err(Error::InvalidRole)
    }
}

/// 按原顺序校验角色列表。指定游戏时允许服务端省略 `game_biz`，但不接受其他游戏的角色。
pub fn parse_roles(entries: &[Value], expected: Option<Game>) -> Result<Vec<Role>, Error> {
    if entries.len() > 128 {
        return Err(Error::TooManyRoles);
    }
    let mut seen = HashSet::new();
    let mut roles = Vec::with_capacity(entries.len());
    for entry in entries {
        let game = match entry["game_biz"].as_str() {
            Some(biz) => Game::ALL.into_iter().find(|game| game.biz() == biz),
            None => expected,
        }
        .ok_or(Error::UnsupportedGame)?;
        if expected.is_some_and(|g| g != game) {
            return Err(Error::GameMismatch);
        }
        let uid = text(&entry["game_uid"]);
        let region = text(&entry["region"]);
        validate_role(&uid, &region)?;
        if !seen.insert((game, uid.clone(), region.clone())) {
            return Err(Error::DuplicateRole);
        }
        roles.push(Role {
            game,
            uid,
            name: entry["nickname"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or("未命名角色")
                .chars()
                .take(40)
                .collect(),
            server: entry["region_name"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or(&region)
                .chars()
                .take(40)
                .collect(),
            region,
            level: text(&entry["level"]),
        });
    }
    Ok(roles)
}

/// 分期玩法的 `schedule` 可取 1 或 2。月度汇总用 0 查询最新月份，札记用月号，开拓月历和绳网月报用 YYYYMM。
/// 月历明细的 `currency` 为 1 星琼或 2 星轨票，绳网月报按 [`MONTHLY_TYPES`] 从 1 编号。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Query {
    Overview,
    Notes,
    MonthInfo { month: u8 },
    MonthDetail { month: u8, currency: u8, page: u16 },
    Abyss { schedule: u8 },
    Theater,
    Onslaught,
    Calendar { month: u32 },
    CalendarDetail { month: u32, currency: u8, page: u16 },
    Universe,
    Hall { schedule: u8 },
    Fiction { schedule: u8 },
    Shadow { schedule: u8 },
    Peak,
    Monthly { month: u32 },
    MonthlyDetail { month: u32, currency: u8, page: u16 },
    Shiyu { schedule: u8 },
    Assault { schedule: u8 },
}

impl Query {
    /// 对应的官方接口名，也用于识别备份中的战绩模块。
    pub fn api(self, game: Game) -> Result<&'static str, Error> {
        use Game::*;
        match (game, self) {
            (_, Self::Overview) => Ok("index"),
            (Genshin, Self::Notes) => Ok("dailyNote"),
            (_, Self::Notes) => Ok("note"),
            (Genshin, Self::MonthInfo { .. }) => Ok("monthInfo"),
            (Genshin, Self::MonthDetail { .. }) => Ok("monthDetail"),
            (Genshin, Self::Abyss { .. }) => Ok("spiralAbyss"),
            (Genshin, Self::Theater) => Ok("role_combat"),
            (Genshin, Self::Onslaught) => Ok("hard_challenge"),
            (StarRail, Self::Calendar { .. }) | (Zenless, Self::Monthly { .. }) => Ok("month_info"),
            (StarRail, Self::CalendarDetail { .. }) | (Zenless, Self::MonthlyDetail { .. }) => {
                Ok("month_detail")
            }
            (StarRail, Self::Universe) => Ok("rogue"),
            (StarRail, Self::Hall { .. }) => Ok("challenge"),
            (StarRail, Self::Fiction { .. }) => Ok("challenge_story"),
            (StarRail, Self::Shadow { .. }) => Ok("challenge_boss"),
            (StarRail, Self::Peak) => Ok("challenge_peak"),
            (Zenless, Self::Shiyu { .. }) => Ok("hadal_info_v2"),
            (Zenless, Self::Assault { .. }) => Ok("hadal_mem_detail_v2"),
            _ => Err(Error::UnsupportedQuery),
        }
    }

    fn ledger(self) -> bool {
        matches!(
            self,
            Self::MonthInfo { .. }
                | Self::MonthDetail { .. }
                | Self::Calendar { .. }
                | Self::CalendarDetail { .. }
                | Self::Monthly { .. }
                | Self::MonthlyDetail { .. }
        )
    }
}

fn record_base(game: Game) -> &'static str {
    match game {
        Game::Genshin => "game_record/app/genshin/api",
        Game::StarRail => "game_record/app/hkrpg/api",
        Game::Zenless => "event/game_record_zzz/api/zzz",
    }
}

pub(crate) fn is_private_endpoint(base: &str) -> bool {
    if base == BINDING {
        return true;
    }
    let Some((prefix, name)) = base.rsplit_once('/') else {
        return false;
    };
    if prefix == LEDGER {
        return matches!(name, "monthInfo" | "monthDetail");
    }
    if matches!(prefix, SR_LEDGER | ZZZ_LEDGER) {
        return matches!(name, "month_info" | "month_detail");
    }
    let Some(path) = prefix
        .strip_prefix(RECORD)
        .and_then(|s| s.strip_prefix('/'))
    else {
        return false;
    };
    let Some(game) = Game::ALL.into_iter().find(|&g| record_base(g) == path) else {
        return false;
    };
    use Query::*;
    [
        Overview,
        Notes,
        Abyss { schedule: 1 },
        Theater,
        Onslaught,
        Universe,
        Hall { schedule: 1 },
        Fiction { schedule: 1 },
        Shadow { schedule: 1 },
        Peak,
        Shiyu { schedule: 1 },
        Assault { schedule: 1 },
    ]
    .iter()
    .any(|q| q.api(game) == Ok(name))
}

fn record_url(game: Game, uid: &str, region: &str, key: Query) -> Result<String, Error> {
    validate_role(uid, region)?;
    let api = key.api(game)?;
    let base = record_base(game);
    let params = format!("server={region}&role_id={uid}");
    let query = match key {
        Query::MonthInfo { month } | Query::MonthDetail { month, .. } => {
            if month > 12 {
                return Err(Error::InvalidQuery);
            }
            let args = format!(
                "bind_uid={uid}&bind_region={region}&bbs_presentation_style=fullscreen&bbs_auth_required=true&utm_source=bbs&utm_medium=mys&utm_campaign=icon"
            );
            if let Query::MonthDetail { currency, page, .. } = key {
                if !(1..=2).contains(&currency) || !(1..=1000).contains(&page) {
                    return Err(Error::InvalidQuery);
                }
                return Ok(format!(
                    "{LEDGER}/{api}?page={page}&month={month}&limit=100&type={currency}&{args}"
                ));
            }
            return Ok(format!("{LEDGER}/{api}?month={month}&{args}"));
        }
        Query::Calendar { month }
        | Query::Monthly { month }
        | Query::CalendarDetail { month, .. }
        | Query::MonthlyDetail { month, .. } => {
            if month != 0 && !valid_year_month(month) {
                return Err(Error::InvalidQuery);
            }
            let ledger = if game == Game::StarRail {
                SR_LEDGER
            } else {
                ZZZ_LEDGER
            };
            let mut url = format!("{ledger}/{api}?uid={uid}&region={region}&month=");
            if month != 0 {
                url.push_str(&month.to_string());
            }
            if let Query::CalendarDetail { currency, page, .. }
            | Query::MonthlyDetail { currency, page, .. } = key
            {
                if month == 0 || !(1..=1000).contains(&page) {
                    return Err(Error::InvalidQuery);
                }
                let (kind, extra) = match (game, currency) {
                    (Game::StarRail, 1) => ("1", "&total=0"),
                    (Game::StarRail, 2) => ("2", "&total=0"),
                    (Game::Zenless, 1..=3) => (MONTHLY_TYPES[usize::from(currency - 1)], ""),
                    _ => return Err(Error::InvalidQuery),
                };
                url.push_str(&format!(
                    "&type={kind}&current_page={page}&page_size=100{extra}"
                ));
            }
            return Ok(url);
        }
        Query::Overview if game == Game::Genshin => format!("avatar_list_type=1&{params}"),
        Query::Overview | Query::Notes => params,
        Query::Theater => format!("{params}&active=1&need_detail=true"),
        Query::Onslaught => format!("{params}&need_detail=true"),
        Query::Universe => {
            format!("role_id={uid}&server={region}&schedule_type=3&need_detail=true")
        }
        Query::Peak => format!("{params}&schedule_type=3"),
        Query::Assault {
            schedule: schedule @ 1..=2,
        } => format!("schedule_type={schedule}&region={region}&uid={uid}"),
        Query::Assault { .. } => return Err(Error::InvalidQuery),
        Query::Abyss { schedule }
        | Query::Hall { schedule }
        | Query::Shiyu { schedule }
        | Query::Fiction { schedule }
        | Query::Shadow { schedule } => {
            if !(1..=2).contains(&schedule) {
                return Err(Error::InvalidQuery);
            }
            let extra = match key {
                Query::Abyss { .. } => "",
                Query::Fiction { .. } | Query::Shadow { .. } => "&isPrev=1&need_all=true",
                _ => "&need_all=true",
            };
            format!("schedule_type={schedule}&{params}{extra}")
        }
    };
    Ok(format!("{RECORD}/{base}/{api}?{query}"))
}

/// 校验开拓月历与绳网月报的六位年月。0 仅可作为汇总查询的默认参数。
pub fn valid_year_month(month: u32) -> bool {
    (1000..=9999).contains(&(month / 100)) && (1..=12).contains(&(month % 100))
}

fn signing_options(url: &str) -> ds::DsSigningOptions {
    ds::DsSigningOptions::new(RECORD_SALT, ds::DsGeneration::V2)
        .with_query(url.split_once('?').map_or("", |(_, query)| query))
}

/// 官网战绩页发起和提交人工验证的地址，依次为 GET 和 POST。
pub const GENSHIN_WEB_VERIFICATION: [&str; 2] = [
    "https://api-takumi-record.mihoyo.com/game_record/app/card/wapi/createVerification",
    "https://api-takumi-record.mihoyo.com/game_record/app/card/wapi/verifyVerification",
];
pub const TOOL_WEB_VERIFICATION: [&str; 2] = [
    "https://api-takumi.mihoyo.com/event/toolcomsrv/risk/createGeetest",
    "https://api-takumi.mihoyo.com/event/toolcomsrv/risk/verifyGeetest",
];

/// 供官方战绩页的 getDS、getDS2 回调使用。按网页提供的原始键值和请求体生成，
/// URL 里追加的查询参数与页面提交给回调的参数可能不同。
pub fn web_bridge_ds(method: &str, payload: &Value) -> Option<String> {
    if method == "getDS" {
        let mut bytes = [0; 6];
        getrandom::fill(&mut bytes).ok()?;
        let nonce: String = bytes
            .iter()
            .map(|b| b"0123456789abcdefghijklmnop"[usize::from(b % 26)] as char)
            .collect();
        return ds::create_header(
            &ds::DsSigningOptions::new("8fb73233f73e200aa1f818b5705d4442", ds::DsGeneration::V1)
                .with_nonce(nonce),
        )
        .ok();
    }
    if method != "getDS2" {
        return None;
    }
    let mut pairs = Vec::new();
    if !payload["query"].is_null() {
        for (key, value) in payload["query"].as_object()? {
            let text = match value {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                value => value.to_string(),
            };
            pairs.push((key, text));
        }
    }
    pairs.sort_by_key(|(key, _)| *key);
    let query = pairs
        .into_iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("&")
        .replace("True", "true")
        .replace("False", "false");
    let body = match &payload["body"] {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        value => value.to_string(),
    };
    if query.len() > 8192 || body.len() > 16384 {
        return None;
    }
    let options = ds::DsSigningOptions::new(RECORD_SALT, ds::DsGeneration::V2).with_body(body);
    ds::create_with_canonical_query(&options, &query)
        .ok()
        .map(|v| v.value)
}

/// 仅为国服战绩页的角色、名片、战绩、活动日历和官网人工验证生成请求头。
/// 宿主在发送前设置此字段，不向页面提供签名函数或返回值。
pub fn web_record_ds(url: &url::Url, body: Option<&str>) -> Option<String> {
    let base = &url[..url::Position::AfterPath];
    if url.as_str().len() > 8192 || url.fragment().is_some() {
        return None;
    }
    let mut options = ds::DsSigningOptions::new(RECORD_SALT, ds::DsGeneration::V2);
    if let Some(body) = body {
        if ![
            "https://api-takumi-record.mihoyo.com/game_record/app/genshin/api/act_calendar",
            GENSHIN_WEB_VERIFICATION[1],
            TOOL_WEB_VERIFICATION[1],
        ]
        .contains(&base)
            || body.len() > 16384
            || !serde_json::from_str::<Value>(body).ok()?.is_object()
        {
            return None;
        }
        options = options.with_body(body);
    } else if !(base == "https://api-takumi.mihoyo.com/binding/api/getUserGameRolesByCookie"
        || base == GENSHIN_WEB_VERIFICATION[0]
        || base == TOOL_WEB_VERIFICATION[0]
        || base
            == "https://api-takumi-record.mihoyo.com/game_record/app/card/wapi/getGameRecordCard"
        || base.starts_with("https://api-takumi-record.mihoyo.com/game_record/app/genshin/api/")
        || base.starts_with("https://api-takumi-record.mihoyo.com/game_record/app/hkrpg/api/"))
    {
        return None;
    }
    // 网页桥按原始 query 对象的键排序，与原生客户端按 URL 片段排序的规则分开。
    let mut pairs: Vec<_> = url.query_pairs().collect();
    pairs.sort_by(|a, b| a.0.cmp(&b.0));
    let query = pairs
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&")
        .replace("True", "true")
        .replace("False", "false");
    ds::create_with_canonical_query(&options, &query)
        .ok()
        .map(|signature| signature.value)
}

// 官网在同一次登录中提供这两个值。仅配对作为请求头发送，不作为 Cookie 转发。
#[derive(Default)]
struct RecordSession<'a> {
    cookie: String,
    device_id: Option<&'a str>,
    device_fp: Option<&'a str>,
}

impl<'a> RecordSession<'a> {
    fn parse(cookie: &'a str) -> Result<Self, Error> {
        validate_cookie(cookie)?;
        let mut session = Self::default();
        let mut fields = Vec::new();
        for part in cookie.split(';').map(str::trim) {
            let Some((name, value)) = part.split_once('=') else {
                continue;
            };
            let slot = match name.trim() {
                "_MHYUUID" => &mut session.device_id,
                "DEVICEFP" | "device_fp" => &mut session.device_fp,
                "stoken" | "mid" | "stmid" => continue,
                _ => {
                    fields.push(part);
                    continue;
                }
            };
            if value.is_empty()
                || !value.bytes().all(|b| b.is_ascii_graphic())
                || slot.replace(value).is_some_and(|old| old != value)
            {
                return Err(Error::InvalidCookie);
            }
        }
        if fields.is_empty() {
            return Err(Error::InvalidCookie);
        }
        session.cookie = fields.join("; ");
        Ok(session)
    }
}

/// 战绩网页与原生查询共用的国服客户端信息。仅使用同一次设备注册的完整结果。
#[derive(Clone)]
pub struct Device {
    pub id: String,
    pub fp: String,
    pub name: String,
    pub model: String,
    pub manufacturer: String,
    pub os: String,
    pub build: String,
}

impl Device {
    fn native_name(&self) -> String {
        let mut name = if self.model.starts_with(&self.manufacturer) {
            self.model.clone()
        } else {
            format!("{} {}", self.manufacturer, self.model)
        };
        if let Some(first) = name.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        url::form_urlencoded::byte_serialize(name.as_bytes())
            .collect::<String>()
            .replace('+', "%20")
    }

    fn agent(&self) -> String {
        user_agent().replace(
            "Android 17",
            &format!("Android {}; {} Build/{}", self.os, self.model, self.build),
        )
    }
}

// 此处只接受经过校验的参数，不能让备份或服务端提供携带会话的目标地址。
fn request(
    transport: &dyn Transport,
    cookie: &str,
    game: Game,
    target: Option<(&str, &str, Query)>,
    registered: Option<&Device>,
) -> Result<Value, Error> {
    let session = RecordSession::parse(cookie)?;
    let url = match target {
        Some((uid, region, key)) => record_url(game, uid, region, key)?,
        None => format!("{BINDING}?game_biz={}", game.biz()),
    };
    let mut headers = Vec::with_capacity(16);
    let agent = registered.map(Device::agent);
    headers.extend([
        ("Accept", "application/json"),
        (
            "User-Agent",
            agent.as_deref().unwrap_or_else(|| user_agent()),
        ),
    ]);
    headers.extend([
        ("x-rpc-channel", CHANNEL),
        ("Cookie", session.cookie.as_str()),
        (
            "Referer",
            if target.is_none_or(|(_, _, key)| {
                game == Game::Zenless && (key.ledger() || key == Query::Notes)
            }) {
                "https://act.mihoyo.com/"
            } else {
                "https://webstatic.mihoyo.com/"
            },
        ),
    ]);
    if game == Game::Zenless {
        headers.extend([("x-rpc-lang", "zh-cn"), ("x-rpc-language", "zh-cn")]);
    }
    let uses_device = target.is_some_and(|(_, _, key)| !key.ledger() || game == Game::Zenless);
    let device = registered
        .map(|d| (d.id.as_str(), d.fp.as_str()))
        .or_else(|| session.device_id.zip(session.device_fp));
    let name;
    if let Some(d) = registered {
        name = d.native_name();
        headers.extend([
            ("x-rpc-device_name", name.as_str()),
            ("x-rpc-device_model", d.model.as_str()),
            ("x-rpc-sys_version", d.os.as_str()),
        ]);
    }
    if uses_device {
        headers.push(("x-rpc-app_version", VERSION));
    }
    if (uses_device || registered.is_some())
        && let Some((id, fp)) = device
    {
        headers.extend([("x-rpc-device_id", id), ("x-rpc-device_fp", fp)]);
    }
    let signature;
    if let Some((_, _, key)) = target {
        // 原神和星铁的原生查询使用类型 5。绝区零战绩与月报都只带应用版本。
        if !key.ledger() && game != Game::Zenless {
            headers.push(("x-rpc-client_type", "5"));
            signature = ds::create_header(&signing_options(&url)).map_err(|_| Error::Signing)?;
            headers.push(("DS", signature.as_str()));
        }
        if !matches!(
            key,
            Query::Overview
                | Query::Notes
                | Query::Peak
                | Query::Monthly { .. }
                | Query::MonthlyDetail { .. }
        ) {
            headers.push(("X-Requested-With", "com.mihoyo.hyperion"));
        }
    }
    let bytes = transport.get(&url, &headers).map_err(|_| Error::Network)?;
    match decode_response(&bytes) {
        Err(Error::Restricted) if uses_device && device.is_none() => Err(Error::MissingDevice),
        result => result,
    }
}

/// 查询指定游戏的国服绑定角色。未绑定时返回空列表。
pub fn roles(transport: &dyn Transport, cookie: &str, game: Game) -> Result<Vec<Role>, Error> {
    let data = request(transport, cookie, game, None, None)?;
    if data["list"].is_null() {
        return Ok(Vec::new());
    }
    parse_roles(
        data["list"].as_array().ok_or(Error::MissingRoles)?,
        Some(game),
    )
}

/// 查询战绩或月度收入，返回响应中的 `data` 对象，供各游戏的展示层解析。
pub fn record(
    transport: &dyn Transport,
    cookie: &str,
    game: Game,
    uid: &str,
    region: &str,
    query: Query,
) -> Result<Value, Error> {
    record_with_device(transport, cookie, game, uid, region, query, None)
}

/// 使用本地战绩客户端注册的设备。网页登录的设备信息仅在没有注册资料时使用。
pub fn record_with_device(
    transport: &dyn Transport,
    cookie: &str,
    game: Game,
    uid: &str,
    region: &str,
    query: Query,
    device: Option<&Device>,
) -> Result<Value, Error> {
    request(transport, cookie, game, Some((uid, region, query)), device)
}
