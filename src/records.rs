//! 米游社国服公开资料、绑定角色、游戏战绩和旅行者札记。
//! 传输由宿主提供。携带会话的请求只接受游戏、角色和预定义的查询类型。

use crate::{Game, Transport, ds};
use serde_json::Value;
use std::collections::HashSet;

#[cfg(test)]
mod tests;

pub const BINDING: &str =
    "https://passport-api.mihoyo.com/binding/api/getUserGameRolesByCookieToken";
pub(crate) const PROFILE: &str = "https://bbs-api.miyoushe.com/user/wapi/getUserFullInfo";
const RECORD: &str = "https://api-takumi-record.mihoyo.com";
const LEDGER: &str = "https://hk4e-api.mihoyo.com/event/ys_ledger";
const VERSION: &str = "2.119.2";
const RECORD_SALT: &str = "xV8v4Qu54lUKrEYFZkJhB8cuOh9Asafs";

/// 仅明确的会话错误会返回 [`Error::Expired`]。错误不包含请求、响应原文或传输错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("请提供本人有效的米游社会话，不要包含换行或其他请求头")]
    InvalidCookie,
    #[error("缺少通行证 ID，请在官网重新登录")]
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
    #[error("需要安全验证，请在米游社完成验证后重新登录")]
    Verification,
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
            | "DEVICEFP"
            | "device_fp"
    )
}

/// 战绩和启动授权分开保存。不得将启动凭据发送至战绩接口。未授予启动权限时，`passport` 为空。
pub struct Session {
    pub id: String,
    pub records: String,
    pub passport: String,
}

impl Session {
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
        let mut passport = Vec::new();
        let can_login = values.contains_key("stoken")
            && ["mid", "stmid", "account_mid_v2"]
                .iter()
                .any(|k| values.contains_key(k));
        for (k, v) in values {
            if !matches!(k, "stoken" | "mid" | "stmid" | "DEVICEFP" | "device_fp") {
                records.push(format!("{k}={v}"));
            }
            if can_login
                && matches!(
                    k,
                    "stoken" | "mid" | "stmid" | "account_mid_v2" | "DEVICEFP" | "device_fp"
                )
            {
                passport.push(format!("{k}={v}"));
            }
        }
        Ok(Self {
            id: id.into(),
            records: records.join("; "),
            passport: passport.join("; "),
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
        1034 | 10035 | 10041 => Err(Error::Verification),
        10101 | -110 => Err(Error::RateLimited),
        code => Err(Error::Api(code)),
    }
}

fn decode_response(bytes: &[u8]) -> Result<Value, Error> {
    let mut response: Value = serde_json::from_slice(bytes).map_err(|_| Error::InvalidResponse)?;
    check_response(&response)?;
    Ok(response["data"].take())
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
    if !crate::official::avatar_host(url.host_str()?) {
        return None;
    }
    url.set_query(None);
    Some(url.into())
}

/// 公开资料使用独立域名，只发送数字账号 ID 和公开来源页。
pub fn public_profile(transport: &dyn Transport, id: &str) -> Result<PublicProfile, Error> {
    let uid = id.parse::<u64>().map_err(|_| Error::InvalidProfile)?;
    let url = format!("{PROFILE}?uid={uid}");
    let bytes = transport
        .get(&url, &[("Referer", "https://www.miyoushe.com/")])
        .map_err(|_| Error::Network)?;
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

fn validate_role(uid: &str, region: &str) -> Result<(), Error> {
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

/// 分期玩法的 `schedule` 可取 1 或 2。幻想真境剧诗和幽境危战一次返回两期。札记月份为 0 时查询当月。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Query {
    Overview,
    Notes,
    MonthInfo { month: u8 },
    MonthDetail { month: u8, currency: u8, page: u16 },
    Abyss { schedule: u8 },
    Theater,
    Onslaught,
    Hall { schedule: u8 },
    Fiction { schedule: u8 },
    Shadow { schedule: u8 },
    Shiyu { schedule: u8 },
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
            (StarRail, Self::Hall { .. }) => Ok("challenge"),
            (StarRail, Self::Fiction { .. }) => Ok("challenge_story"),
            (StarRail, Self::Shadow { .. }) => Ok("challenge_boss"),
            (Zenless, Self::Shiyu { .. }) => Ok("hadal_info_v2"),
            _ => Err(Error::UnsupportedQuery),
        }
    }

    fn ledger(self) -> bool {
        matches!(self, Self::MonthInfo { .. } | Self::MonthDetail { .. })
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
        Hall { schedule: 1 },
        Fiction { schedule: 1 },
        Shadow { schedule: 1 },
        Shiyu { schedule: 1 },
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
        Query::Overview if game == Game::Genshin => format!("avatar_list_type=1&{params}"),
        Query::Overview | Query::Notes => params,
        Query::Theater => format!("{params}&active=1&need_detail=true"),
        Query::Onslaught => format!("{params}&need_detail=true"),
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

fn signing_options(url: &str) -> ds::DsSigningOptions {
    ds::DsSigningOptions::new(RECORD_SALT, ds::DsGeneration::V2)
        .with_query(url.split_once('?').map_or("", |(_, query)| query))
}

// 此处只接受经过校验的参数，不能让备份或服务端提供携带会话的目标地址。
fn request(
    transport: &dyn Transport,
    cookie: &str,
    game: Game,
    target: Option<(&str, &str, Query)>,
) -> Result<Value, Error> {
    validate_cookie(cookie)?;
    let url = match target {
        Some((uid, region, key)) => record_url(game, uid, region, key)?,
        None => format!("{BINDING}?game_biz={}", game.biz()),
    };
    let user_agent = format!(
        "Mozilla/5.0 (Linux; Android 17) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/157.0.0.0 Mobile Safari/537.36 miHoYoBBS/{VERSION}"
    );
    let mut headers = vec![
        ("Cookie", cookie),
        ("Accept", "application/json"),
        ("User-Agent", user_agent.as_str()),
        ("x-rpc-channel", "miyousheluodi"),
        (
            "Referer",
            if target.is_none() {
                "https://act.mihoyo.com/"
            } else {
                "https://webstatic.mihoyo.com/"
            },
        ),
    ];
    if game == Game::Zenless {
        headers.extend([("x-rpc-lang", "zh-cn"), ("x-rpc-language", "zh-cn")]);
    }
    let signature;
    if let Some((_, _, key)) = target {
        if !key.ledger() {
            headers.push(("x-rpc-app_version", VERSION));
            if game != Game::Zenless {
                signature =
                    ds::create_header(&signing_options(&url)).map_err(|_| Error::Signing)?;
                headers.extend([("DS", signature.as_str()), ("x-rpc-client_type", "5")]);
            }
        }
        if !matches!(key, Query::Overview | Query::Notes) {
            headers.push(("X-Requested-With", "com.mihoyo.hyperion"));
        }
    }
    let bytes = transport.get(&url, &headers).map_err(|_| Error::Network)?;
    decode_response(&bytes)
}

/// 查询指定游戏的国服绑定角色。未绑定时返回空列表。
pub fn roles(transport: &dyn Transport, cookie: &str, game: Game) -> Result<Vec<Role>, Error> {
    let data = request(transport, cookie, game, None)?;
    if data["list"].is_null() {
        return Ok(Vec::new());
    }
    parse_roles(
        data["list"].as_array().ok_or(Error::MissingRoles)?,
        Some(game),
    )
}

/// 查询战绩或札记，返回响应中的 `data` 对象，供各游戏的展示层解析。
pub fn record(
    transport: &dyn Transport,
    cookie: &str,
    game: Game,
    uid: &str,
    region: &str,
    query: Query,
) -> Result<Value, Error> {
    request(transport, cookie, game, Some((uid, region, query)))
}
