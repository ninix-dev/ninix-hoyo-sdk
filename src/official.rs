//! 校验宿主发出的同步 GET 请求。访问媒体或公开资料时，禁止在请求头中携带账号信息。
use crate::{catalog, gacha, ledger};
use url::{Position, Url};

/// 战绩中的头像也可能使用公开角色图鉴的资源路径。
pub(crate) fn avatar_source(url: &Url) -> bool {
    match url.host_str() {
        Some("uploadstatic.mihoyo.com") => url.path().starts_with("/hk4e/e20200928calculate/"),
        Some("fastcdn.mihoyo.com") => url.path().starts_with("/static-resource-v2/"),
        Some(
            "act-webstatic.mihoyo.com"
            | "upload-bbs.miyoushe.com"
            | "upload-bbs.mihoyo.com"
            | "webstatic.mihoyo.com",
        ) => true,
        _ => false,
    }
}

fn endpoint(url: &Url) -> Option<bool> {
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    let base = &url[..Position::AfterPath];
    #[cfg(feature = "uigf")]
    {
        if crate::records::is_private_endpoint(base) {
            return Some(true);
        }
        if base == crate::records::PROFILE {
            return Some(false);
        }
    }
    let public = avatar_source(url)
        || matches!(url.as_str(), catalog::GENSHIN_ICONS | catalog::RAIL_ICONS)
        || gacha::is_endpoint(base)
        || ledger::is_endpoint(base);
    public.then_some(false)
}

/// 验证战绩、历史、流水、图鉴和头像请求。仅指定的战绩服务可携带会话。
/// 返回值可能包含临时授权，请勿记录。启动器首页和游戏登录使用独立传输。
pub fn checked_get(raw: &str, headers: &[(&str, &str)]) -> Option<Url> {
    if raw.len() > 32768 || raw.chars().any(|c| c.is_control() || c == '\\') {
        return None;
    }
    let url = Url::parse(raw).ok()?;
    let session_allowed = endpoint(&url)?;
    #[cfg(feature = "uigf")]
    let device_allowed = session_allowed && &url[..Position::AfterPath] != crate::records::BINDING;
    #[cfg(not(feature = "uigf"))]
    let device_allowed = false;
    for (k, v) in headers {
        let key = k.to_ascii_lowercase();
        let common = matches!(key.as_str(), "accept" | "user-agent" | "referer");
        let private = session_allowed
            && matches!(
                key.as_str(),
                "cookie"
                    | "ds"
                    | "x-rpc-app_version"
                    | "x-rpc-client_type"
                    | "x-requested-with"
                    | "x-rpc-lang"
                    | "x-rpc-language"
                    | "x-rpc-channel"
            );
        let device = device_allowed
            && matches!(
                key.as_str(),
                "x-rpc-device_id"
                    | "x-rpc-device_fp"
                    | "x-rpc-device_model"
                    | "x-rpc-device_name"
                    | "x-rpc-sys_version"
            );
        if !(common || private || device)
            || v.len() > 16384
            || !v.is_ascii()
            || v.bytes().any(|b| b.is_ascii_control())
        {
            return None;
        }
    }
    Some(url)
}
