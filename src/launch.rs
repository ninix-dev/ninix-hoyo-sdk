//! 国服游戏启动时的一次性授权。宿主负责确认玩家意愿、校验安装、锁定程序文件和加密存储。
//! 请求仅发送至通行证的两个固定接口。请求体和返回的启动参数均不可记录或持久化。
use crate::Game;
use serde_json::{Value, json};
use std::io;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    #[error("账号登录授权已取消，请重新启动游戏")]
    Cancelled,
    #[error("当前会话缺少游戏授权信息，请重新登录米哈游或关闭开关后普通启动")]
    MissingSession,
    #[error("当前会话包含冲突或无效的登录信息，请重新登录")]
    InvalidSession,
    #[error("米哈游验证结果与当前账号不符，请重新登录")]
    AccountMismatch,
    #[error("请先在米哈游官方页面完成本人验证，再重新登录")]
    Verification,
    #[error("无法更新当前登录会话，请重新登录")]
    Refresh,
    #[error("米哈游未返回有效的单次游戏授权票据，请重新登录")]
    InvalidTicket,
    #[error("米哈游登录服务请求失败，请检查网络后重试")]
    Network,
    #[error("无法识别米哈游登录服务的响应")]
    InvalidResponse,
    #[error("米哈游{0}失败（错误码 {1}），请在官方页面完成验证后重新登录")]
    Api(&'static str, i64),
}

/// 传输层必须通过 HTTPS 发送 POST 请求，只使用此处提供的请求头和 JSON 请求体，禁止跟随重定向。
pub struct Request<'a> {
    pub host: &'static str,
    pub path: &'static str,
    pub headers: &'a [(&'a str, &'a str)],
    pub body: &'a [u8],
}

#[derive(Clone, Copy)]
enum Api {
    Verify,
    Ticket,
}

impl Api {
    fn send(
        self,
        post: &mut impl FnMut(Request<'_>) -> io::Result<Vec<u8>>,
        fp: Option<&str>,
        body: Value,
    ) -> Result<Value, Error> {
        let (path, action) = match self {
            Self::Verify => ("/account/ma-cn-session/app/verify", "账号验证"),
            Self::Ticket => (
                "/account/ma-cn-verifier/app/createAuthTicketByGameBiz",
                "游戏登录授权",
            ),
        };
        let mut headers = vec![
            ("x-rpc-app_id", "ddxf5dufpuyo"),
            ("x-rpc-client_type", "3"),
            ("x-rpc-game_biz", "hyp_cn"),
        ];
        if let Some(fp) = fp {
            headers.push(("x-rpc-device_fp", fp));
        }
        let body = serde_json::to_vec(&body).map_err(|_| Error::InvalidSession)?;
        let response = post(Request {
            host: "passport-api.mihoyo.com",
            path,
            headers: &headers,
            body: &body,
        })
        .map_err(|_| Error::Network)?;
        if response.len() > 1024 * 1024 {
            return Err(Error::InvalidResponse);
        }
        let mut root: Value =
            serde_json::from_slice(&response).map_err(|_| Error::InvalidResponse)?;
        match root["retcode"].as_i64().ok_or(Error::InvalidResponse)? {
            0 => Ok(root["data"].take()),
            code => Err(Error::Api(action, code)),
        }
    }
}

/// 玩家已授权的通行证会话。验证和签发票据时使用同一账号。若无法保存续期结果，立即停止授权。
pub struct Session<'a> {
    cookie: &'a str,
    aid: u64,
    stoken: &'a str,
    mid: &'a str,
    fp: Option<&'a str>,
}

impl<'a> Session<'a> {
    pub fn parse(cookie: &'a str, userid: &str) -> Result<Self, Error> {
        if cookie.len() > 16 * 1024 || cookie.bytes().any(|b| b.is_ascii_control()) {
            return Err(Error::InvalidSession);
        }
        let aid = userid
            .parse()
            .ok()
            .filter(|v: &u64| *v > 0)
            .ok_or(Error::InvalidSession)?;
        let (mut stoken, mut mid, mut fp) = (None, None, None);
        for part in cookie.split(';') {
            let Some((key, value)) = part.trim().split_once('=') else {
                continue;
            };
            let slot = match key.trim() {
                "stoken" => &mut stoken,
                "mid" | "stmid" | "account_mid_v2" => &mut mid,
                "DEVICEFP" | "device_fp" => &mut fp,
                _ => continue,
            };
            if !opaque(value) || slot.is_some_and(|old| old != value) {
                return Err(Error::InvalidSession);
            }
            *slot = Some(value);
        }
        Ok(Self {
            cookie,
            aid,
            stoken: stoken.ok_or(Error::MissingSession)?,
            mid: mid.ok_or(Error::MissingSession)?,
            fp,
        })
    }

    /// 仅在用户选择的游戏程序已经验证且仍被锁定时调用。每次网络往返均检查取消状态。
    pub fn authorize(
        self,
        game: Game,
        mut post: impl FnMut(Request<'_>) -> io::Result<Vec<u8>>,
        refresh: impl FnOnce(String) -> bool,
        active: impl Fn() -> bool,
    ) -> Result<String, Error> {
        let check = || active().then_some(()).ok_or(Error::Cancelled);
        check()?;
        let verified = Api::Verify.send(
            &mut post,
            self.fp,
            json!({"token":{"token_type":1,"token":self.stoken},"refresh":true,"mid":self.mid}),
        )?;
        check()?;
        if verified
            .get("need_realperson")
            .is_some_and(|v| v.as_bool() != Some(false))
        {
            return Err(Error::Verification);
        }
        let user = &verified["user_info"];
        let returned = user["aid"]
            .as_u64()
            .or_else(|| user["aid"].as_str()?.parse().ok());
        if returned != Some(self.aid) || user.get("mid").is_some_and(|mid| mid != self.mid) {
            return Err(Error::AccountMismatch);
        }
        let mut stoken = self.stoken;
        if !verified["new_token"].is_null() {
            let token = &verified["new_token"];
            if token["token_type"] != 1 {
                return Err(Error::InvalidResponse);
            }
            stoken = token["token"]
                .as_str()
                .filter(|s| opaque(s))
                .ok_or(Error::InvalidResponse)?;
            if stoken != self.stoken && !refresh(replace_stoken(self.cookie, stoken)) {
                return Err(Error::Refresh);
            }
        }
        check()?;
        let data = Api::Ticket.send(
            &mut post,
            self.fp,
            json!({"game_biz":game.biz(),"uid":self.aid,"stoken":stoken,"mid":self.mid}),
        )?;
        check()?;
        let ticket = data["ticket"]
            .as_str()
            .filter(|s| {
                opaque(s)
                    && !s.contains('%')
                    && !s.contains(stoken)
                    && !s.contains(self.stoken)
                    && *s != self.mid
            })
            .ok_or(Error::InvalidTicket)?;
        Ok(format!("login_auth_ticket={ticket}"))
    }
}

fn opaque(s: &str) -> bool {
    (1..=4096).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._~-/+=%".contains(&b))
}

fn replace_stoken(cookie: &str, token: &str) -> String {
    cookie
        .split(';')
        .map(|field| match field.split_once('=') {
            Some((key, _)) if key.trim() == "stoken" => format!("{key}={token}"),
            _ => field.to_owned(),
        })
        .collect::<Vec<_>>()
        .join(";")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aborts_before_issuing_a_ticket_when_verification_or_renewal_fails() {
        for (reply, expected) in [
            (json!({"user_info":{"aid":41}}), Error::AccountMismatch),
            (
                json!({"user_info":{"aid":42},"need_realperson":true}),
                Error::Verification,
            ),
            (
                json!({"user_info":{"aid":42},"new_token":{"token_type":1,"token":"renewed"}}),
                Error::Refresh,
            ),
        ] {
            let mut count = 0;
            let session = Session::parse("stoken=example; mid=fixture", "42").unwrap();
            let result = session.authorize(
                Game::Genshin,
                |request| {
                    count += 1;
                    assert!(request.path.ends_with("/verify"));
                    Ok(json!({"retcode":0,"data":reply}).to_string().into_bytes())
                },
                |_| false,
                || true,
            );
            assert_eq!(count, 1);
            assert_eq!(result.unwrap_err(), expected);
        }
    }
}
