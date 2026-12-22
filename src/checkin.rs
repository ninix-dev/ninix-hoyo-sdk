//! 米游社国服「签到福利」。公开日历不带会话，查询与手动签到只面向指定角色。
//! 使用独立传输，避免扩大只读战绩接口的凭据范围。
use crate::{Game, records};
use chrono::NaiveDate;
use serde_json::{Value, json};
use std::io;

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Award {
    pub name: String,
    pub count: u32,
    pub icon: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Calendar {
    pub month: u8,
    /// 按本月累计签到天数排列，不代表自然日。
    pub awards: Vec<Award>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub signed: bool,
    pub days: u8,
    pub today: Option<NaiveDate>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("签到登录状态无效，请重新登录米游社")]
    Login,
    #[error("请到官方签到页完成验证或签到，再返回刷新")]
    Verification,
    #[error("签到请求过于频繁，请稍后刷新")]
    Limited,
    #[error("请重新选择有效的国服角色")]
    Role,
    #[error("签到服务暂时无法连接，请稍后刷新")]
    Network,
    #[error("签到数据不完整，请刷新或查看官方签到页")]
    Invalid,
    #[error("签到日期已变化，请刷新后再签到")]
    DateChanged,
    #[error("未能确认签到结果，请先刷新或查看官方签到页")]
    Unconfirmed,
    #[error("签到服务返回错误（{0}），请查看官方签到页")]
    Service(i64),
}

/// 由宿主通过 HTTPS 发送。禁止重定向、记录请求内容或自动重试写操作。
pub struct Request<'a> {
    pub host: &'static str,
    pub path: &'a str,
    pub headers: &'a [(&'a str, &'a str)],
    /// 无请求体时为 GET，有请求体时为 JSON POST。
    pub body: Option<&'a [u8]>,
}

struct Activity {
    host: &'static str,
    base: &'static str,
    biz: &'static str,
    id: &'static str,
    page: &'static str,
}

impl Activity {
    fn new(game: Game) -> Self {
        let (biz, id, page) = match game {
            Game::Genshin => ("hk4e", "e202311201442471", "hk4e/index.html"),
            Game::StarRail => ("hkrpg", "e202304121516551", "hkrpg/index.html"),
            Game::Zenless => ("zzz", "e202406242138391", "zzz/e202406242138391.html"),
        };
        let (host, base) = if game == Game::Zenless {
            ("act-nap-api.mihoyo.com", "/event/luna/zzz")
        } else {
            ("api-takumi.mihoyo.com", "/event/luna")
        };
        Self {
            host,
            base,
            biz,
            id,
            page,
        }
    }

    fn request(
        &self,
        send: &mut impl FnMut(Request<'_>) -> io::Result<Vec<u8>>,
        path: &str,
        cookie: Option<&str>,
        body: Option<&[u8]>,
    ) -> Result<Value, Error> {
        let mut headers = vec![
            ("Accept", "application/json"),
            ("Origin", "https://act.mihoyo.com"),
            ("Referer", "https://act.mihoyo.com/"),
            ("x-rpc-signgame", self.biz),
        ];
        if let Some(cookie) = cookie {
            headers.push(("Cookie", cookie));
        }
        let bytes = send(Request {
            host: self.host,
            path,
            headers: &headers,
            body,
        })
        .map_err(|_| Error::Network)?;
        let mut response: Value = serde_json::from_slice(&bytes).map_err(|_| Error::Invalid)?;
        match response["retcode"].as_i64().ok_or(Error::Invalid)? {
            0 => (),
            -100 | -101 | 10001 | 10002 => return Err(Error::Login),
            1034 | 10035 | 10041 | 10053 | 5003 => return Err(Error::Verification),
            -110 | 10101 | 429 => return Err(Error::Limited),
            code => return Err(Error::Service(code)),
        }
        let data = response["data"].take();
        if !data.is_object() {
            return Err(Error::Invalid);
        }
        // 验证页面可能包在成功响应内，不能把它当成已经签到。
        if data["is_risk"] == true
            || data["is_risk"] == 1
            || data["success"] == 1
            || data["challenge"].as_str().is_some_and(|s| !s.is_empty())
        {
            return Err(Error::Verification);
        }
        if data.get("biz").is_some_and(|v| v != self.biz) {
            return Err(Error::Invalid);
        }
        Ok(data)
    }
}

/// 只包含公开活动参数。外部浏览器独立登录，不传递凭据、角色或设备信息。
pub fn official_page(game: Game) -> String {
    let activity = Activity::new(game);
    format!(
        "https://act.mihoyo.com/bbs/event/signin/{}?bbs_auth_required=true&act_id={}",
        activity.page, activity.id
    )
}

fn award_icon(raw: &str) -> Option<String> {
    let url = url::Url::parse(raw).ok()?;
    if url.query().is_some()
        || url.fragment().is_some()
        || raw.len() > 1024
        || !(raw.starts_with("https://webstatic.mihoyo.com/upload/event/")
            || raw.starts_with("https://act-webstatic.mihoyo.com/event-static/"))
        || url.as_str() != raw
        || !url.path().ends_with(".png")
    {
        return None;
    }
    Some(raw.into())
}

pub fn calendar(
    game: Game,
    mut send: impl FnMut(Request<'_>) -> io::Result<Vec<u8>>,
) -> Result<Calendar, Error> {
    let a = Activity::new(game);
    let path = format!("{}/home?lang=zh-cn&act_id={}", a.base, a.id);
    let data = a.request(&mut send, &path, None, None)?;
    let month = data["month"]
        .as_u64()
        .filter(|v| (1..=12).contains(v))
        .ok_or(Error::Invalid)? as u8;
    let items = data["awards"]
        .as_array()
        .filter(|v| (1..=31).contains(&v.len()))
        .ok_or(Error::Invalid)?;
    let mut awards = Vec::with_capacity(items.len());
    for item in items {
        let name = item["name"]
            .as_str()
            .map(str::trim)
            .filter(|v| !v.is_empty() && v.len() <= 192 && !v.contains(char::is_control))
            .ok_or(Error::Invalid)?;
        let count = item["cnt"]
            .as_u64()
            .filter(|v| (1..=u32::MAX as u64).contains(v))
            .ok_or(Error::Invalid)?;
        awards.push(Award {
            name: name.into(),
            count: count as u32,
            icon: item["icon"].as_str().and_then(award_icon),
        });
    }
    Ok(Calendar { month, awards })
}

/// 本次查询或提交的角色与会话。构造后不再读取桌面端的当前选择。
pub struct CheckIn<'a> {
    activity: Activity,
    uid: &'a str,
    region: &'a str,
    cookie: String,
}

impl<'a> CheckIn<'a> {
    pub fn new(game: Game, uid: &'a str, region: &'a str, cookie: &str) -> Result<Self, Error> {
        records::validate_role(uid, region).map_err(|_| Error::Role)?;
        if !region.split('_').any(|s| s == "cn") {
            return Err(Error::Role);
        }
        let session = records::Session::parse(cookie).map_err(|_| Error::Login)?;
        Ok(Self {
            activity: Activity::new(game),
            uid,
            region,
            cookie: session.web_cookie().map_err(|_| Error::Login)?,
        })
    }

    pub fn status(
        &self,
        mut send: impl FnMut(Request<'_>) -> io::Result<Vec<u8>>,
    ) -> Result<Status, Error> {
        let a = &self.activity;
        let path = format!(
            "{}/info?lang=zh-cn&act_id={}&region={}&uid={}",
            a.base, a.id, self.region, self.uid
        );
        let data = a.request(&mut send, &path, Some(&self.cookie), None)?;
        // 签到状态可能用空字符串或 null 表示未回传角色字段。
        // 只核对实际回传的值，提交仍使用构造时校验过的 UID 和区服。
        let reported = |key: &str| data.get(key).filter(|v| !v.is_null() && *v != "");
        if reported("uid")
            .is_some_and(|v| v != self.uid && v.as_u64().is_none_or(|n| n.to_string() != self.uid))
            || reported("region").is_some_and(|v| v != self.region)
        {
            return Err(Error::Role);
        }
        let signed = data["is_sign"].as_bool().ok_or(Error::Invalid)?;
        let days = data["total_sign_day"]
            .as_u64()
            .filter(|v| *v <= 31)
            .ok_or(Error::Invalid)? as u8;
        let today = data
            .get("today")
            .map(|value| {
                NaiveDate::parse_from_str(value.as_str().ok_or(Error::Invalid)?, "%Y-%m-%d")
                    .map_err(|_| Error::Invalid)
            })
            .transpose()?;
        if signed && days == 0 {
            return Err(Error::Invalid);
        }
        Ok(Status {
            signed,
            days,
            today,
        })
    }

    /// 仅在用户主动点击后调用。先核对当日状态，最多提交一次，再以只读查询确认。
    pub fn sign(
        &self,
        day: NaiveDate,
        mut send: impl FnMut(Request<'_>) -> io::Result<Vec<u8>>,
    ) -> Result<Status, Error> {
        let before = self.status(&mut send)?;
        if before.today.is_some_and(|d| d != day) {
            return Err(Error::DateChanged);
        }
        if before.signed {
            return Ok(before);
        }
        let a = &self.activity;
        let body = json!({"act_id":a.id, "uid":self.uid, "region":self.region}).to_string();
        match a.request(
            &mut send,
            &format!("{}/sign", a.base),
            Some(&self.cookie),
            Some(body.as_bytes()),
        ) {
            Ok(_) | Err(Error::Service(-5003) | Error::Network | Error::Invalid) => (),
            Err(e) => return Err(e),
        }
        match self.status(send) {
            Ok(s) if s.today.is_some_and(|d| d != day) => Err(Error::DateChanged),
            Ok(s) if s.signed => Ok(s),
            Err(e @ (Error::Login | Error::Verification | Error::Limited)) => Err(e),
            _ => Err(Error::Unconfirmed),
        }
    }
}
