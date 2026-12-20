//! 国服启动器首页和公开角色、装备图鉴。请求均不附带账号或授权信息。
//! 调用方提供同步传输，负责下载资源和决定本地缓存策略。

use crate::{Game, Transport};
use serde_json::Value;
use std::{collections::HashMap, io};

pub const API_HOST: &str = "hyp-api.mihoyo.com";
pub const CDN_HOST: &str = "launcher-webstatic.mihoyo.com";
pub const GLOBAL_CDN_HOST: &str = "launcher-webstatic.hoyoverse.com";
pub const LAUNCHER_JSON_LIMIT: u64 = 2 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("请求米哈游启动器 {method} 失败")]
    Request {
        method: &'static str,
        #[source]
        source: io::Error,
    },
    #[error("米哈游启动器 {0} 返回异常")]
    InvalidReply(&'static str),
    #[error("启动器返回的游戏不匹配")]
    GameMismatch,
    #[error("启动器未返回首页内容")]
    EmptyContent,
}

/// 启动器的产品目录独立于支持抽卡记录和社区接口的游戏。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LauncherGame {
    Genshin,
    StarRail,
    Zenless,
    Honkai3,
    PetitPlanet,
    NexusAnima,
}

impl From<Game> for LauncherGame {
    fn from(game: Game) -> Self {
        match game {
            Game::Genshin => Self::Genshin,
            Game::StarRail => Self::StarRail,
            Game::Zenless => Self::Zenless,
        }
    }
}

impl LauncherGame {
    pub const ALL: [Self; 6] = [
        Self::Genshin,
        Self::StarRail,
        Self::Zenless,
        Self::Honkai3,
        Self::PetitPlanet,
        Self::NexusAnima,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Genshin => "1Z8W5NHUQb",
            Self::StarRail => "64kMb5iAWu",
            Self::Zenless => concat!("x6zn", "KlJ0xK"),
            Self::Honkai3 => "osvnlOc0S8",
            Self::PetitPlanet => "ERYDdvf0w8",
            Self::NexusAnima => "m8TGERqknS",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Genshin => "原神",
            Self::StarRail => "崩坏：星穹铁道",
            Self::Zenless => "绝区零",
            Self::Honkai3 => "崩坏3",
            Self::PetitPlanet => "星布谷地",
            Self::NexusAnima => "崩坏：因缘精灵",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Genshin => "genshin",
            Self::StarRail => "star_rail",
            Self::Zenless => "zenless",
            Self::Honkai3 => "honkai3",
            Self::PetitPlanet => "petit_planet",
            Self::NexusAnima => "nexus_anima",
        }
    }

    pub fn biz(self, global: bool) -> &'static str {
        let (cn, overseas) = match self {
            Self::Genshin => ("hk4e_cn", "hk4e_global"),
            Self::StarRail => ("hkrpg_cn", "hkrpg_global"),
            Self::Zenless => ("nap_cn", "nap_global"),
            Self::Honkai3 => ("bh3_cn", "bh3_global"),
            Self::PetitPlanet => ("hyg_cn", "hyg_global"),
            Self::NexusAnima => ("abc_cn", "abc_global"),
        };
        if global { overseas } else { cn }
    }
}

/// 国服启动器使用的游戏标识。
pub fn game_id(game: Game) -> &'static str {
    LauncherGame::from(game).id()
}

/// 启动器首页所需的三种公开请求。只有查询首页内容时才指定游戏。
#[derive(Clone, Copy, Debug)]
pub enum LauncherRequest {
    Content(Game),
    BasicInfo,
    Games,
}

impl LauncherRequest {
    fn method(self) -> &'static str {
        match self {
            Self::Content(_) => "getGameContent",
            Self::BasicInfo => "getAllGameBasicInfo",
            Self::Games => "getGames",
        }
    }

    pub fn url(self) -> String {
        let game = match self {
            Self::Content(game) => Some(game.into()),
            _ => None,
        };
        launcher_url(self.method(), game)
    }
}

fn launcher_url(method: &str, game: Option<LauncherGame>) -> String {
    let mut url = format!(
        "https://{API_HOST}/hyp/hyp-connect/api/{method}?launcher_id=jGHBHlcOq1&language=zh-cn"
    );
    if let Some(game) = game {
        url.push_str("&game_id=");
        url.push_str(game.id());
    }
    url
}

fn api(
    transport: &impl Transport,
    method: &'static str,
    game: Option<LauncherGame>,
) -> Result<Value, Error> {
    let bytes = transport
        .get(&launcher_url(method, game), &[])
        .map_err(|source| Error::Request { method, source })?;
    if bytes.len() as u64 > LAUNCHER_JSON_LIMIT {
        return Err(Error::InvalidReply(method));
    }
    let mut reply: Value =
        serde_json::from_slice(&bytes).map_err(|_| Error::InvalidReply(method))?;
    if reply["retcode"] != 0 || !reply["data"].is_object() {
        return Err(Error::InvalidReply(method));
    }
    Ok(reply["data"].take())
}

/// 拆分启动器 HTTPS 链接。下载前仍需核对允许的主机和路径。
pub fn split_https(url: &str) -> Option<(&str, &str)> {
    if url.len() > 8192
        || url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return None;
    }
    let url = url.strip_prefix("https://")?;
    let (host, path) = url.split_at(url.find('/')?);
    if !host.contains('.')
        || !host
            .split('.')
            .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    {
        return None;
    }
    Some((host, path))
}

/// 仅当媒体来自启动器的公开 CDN 且符合预期类型时，才返回文件扩展名。
pub fn media_ext(url: &str, video: bool) -> Option<&str> {
    let (host, path) = split_https(url)?;
    if !matches!(host, CDN_HOST | GLOBAL_CDN_HOST) || !path.starts_with("/launcher-public/") {
        return None;
    }
    let (_, ext) = path.split(['?', '#']).next()?.rsplit_once('.')?;
    match (video, ext) {
        (true, "webm" | "mp4") | (false, "jpg" | "jpeg" | "png" | "webp") => Some(ext),
        _ => None,
    }
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default().trim()
}

fn items(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostKind {
    Activity,
    Announcement,
    News,
}

#[derive(Debug)]
pub struct Post<'a> {
    pub title: &'a str,
    pub link: &'a str,
    pub date: &'a str,
    pub kind: PostKind,
}

#[derive(Debug)]
pub struct Banner<'a> {
    pub image: &'a str,
    pub link: &'a str,
    pub title: &'a str,
}

#[derive(Debug)]
pub struct Background<'a> {
    pub image: &'a str,
    pub video: Option<&'a str>,
    pub theme: &'a str,
    pub icon: &'a str,
    pub link: &'a str,
}

#[derive(Debug)]
pub struct Display<'a> {
    pub icon: &'a str,
    pub top_left_logo: &'a str,
    pub logo: &'a str,
    pub background: &'a str,
}

/// 单款游戏的首页和共用的游戏切换列表。仅持有元数据，不下载图片或视频。
#[derive(Debug)]
pub struct Launcher {
    content: Value,
    backgrounds: Vec<Value>,
    games: Value,
}

fn backgrounds(data: &Value, game: LauncherGame) -> Vec<Value> {
    items(&data["game_info_list"])
        .iter()
        .find(|v| v["game"]["id"] == game.id())
        .into_iter()
        .flat_map(|entry| items(&entry["backgrounds"]))
        .filter(|v| media_ext(text(&v["background"]["url"]), false).is_some())
        .cloned()
        .collect()
}

/// 依次请求首页、背景和游戏列表。首页请求失败时，若当前游戏有可用背景，仍会返回结果。
pub fn launcher(
    transport: &impl Transport,
    game: impl Into<LauncherGame>,
) -> Result<Launcher, Error> {
    let game = game.into();
    let content = api(transport, "getGameContent", Some(game)).and_then(|mut reply| {
        let content = reply["content"].take();
        if content["game"]["id"] != game.id() {
            return Err(Error::GameMismatch);
        }
        if items(&content["posts"]).is_empty() && items(&content["banners"]).is_empty() {
            return Err(Error::EmptyContent);
        }
        Ok(content)
    });
    let basic = api(transport, LauncherRequest::BasicInfo.method(), None).unwrap_or_default();
    let backgrounds = backgrounds(&basic, game);
    let content = if !backgrounds.is_empty() {
        content.unwrap_or_default()
    } else {
        content?
    };
    let games = api(transport, LauncherRequest::Games.method(), None).unwrap_or_default();
    Ok(Launcher {
        content,
        backgrounds,
        games,
    })
}

impl Launcher {
    /// 下载管理页仅获取游戏列表，不请求每款游戏的公告和背景。
    pub fn directory(transport: &impl Transport) -> Result<Self, Error> {
        Ok(Self {
            games: api(transport, LauncherRequest::Games.method(), None)?,
            content: Value::Null,
            backgrounds: Vec::new(),
        })
    }

    /// 区分正式开放和预约。目录缺失时由调用方决定是否沿用缓存。
    pub fn available(&self, game: LauncherGame) -> Option<bool> {
        let item = items(&self.games["games"])
            .iter()
            .find(|v| v["id"] == game.id())?;
        Some(item["display_status"].as_str()? == "LAUNCHER_GAME_DISPLAY_STATUS_AVAILABLE")
    }

    pub fn display(&self, game: impl Into<LauncherGame>) -> Display<'_> {
        let game = game.into();
        let display = items(&self.games["games"])
            .iter()
            .find(|v| v["id"] == game.id())
            .map(|v| &v["display"])
            .unwrap_or(&Value::Null);
        Display {
            icon: text(&display["icon"]["url"]),
            top_left_logo: text(&display["top_left_logo"]["url"]),
            logo: text(&display["logo"]["url"]),
            background: text(&display["background"]["url"]),
        }
    }

    /// 按官方顺序保留各版本的海报、视频和图层。游戏目录封面另见 display。
    pub fn backgrounds(&self) -> impl Iterator<Item = Background<'_>> {
        self.backgrounds.iter().map(|bg| {
            let video = text(&bg["video"]["url"]);
            Background {
                image: text(&bg["background"]["url"]),
                video: media_ext(video, true).map(|_| video),
                theme: text(&bg["theme"]["url"]),
                icon: text(&bg["icon"]["url"]),
                link: text(&bg["icon"]["link"]),
            }
        })
    }

    /// 默认优先使用带视频的版本。
    pub fn background(&self) -> Option<Background<'_>> {
        self.backgrounds()
            .find(|bg| bg.video.is_some())
            .or_else(|| self.backgrounds().next())
    }

    pub fn posts(&self) -> impl Iterator<Item = Post<'_>> {
        items(&self.content["posts"]).iter().map(|post| Post {
            title: text(&post["title"]),
            link: text(&post["link"]),
            date: text(&post["date"]),
            kind: match text(&post["type"]) {
                "POST_TYPE_ACTIVITY" => PostKind::Activity,
                "POST_TYPE_ANNOUNCE" => PostKind::Announcement,
                _ => PostKind::News,
            },
        })
    }

    pub fn banners(&self) -> impl Iterator<Item = Banner<'_>> {
        items(&self.content["banners"]).iter().map(|banner| Banner {
            image: text(&banner["image"]["url"]),
            link: text(&banner["image"]["link"]),
            title: text(&banner["title"]),
        })
    }

    /// 米游社入口的图标和链接，按服务返回的顺序排列。
    pub fn community_links(&self) -> impl Iterator<Item = (&str, &str)> {
        items(&self.content["social_media_list"])
            .iter()
            .filter_map(|entry| {
                let icon = &entry["icon"];
                let link = std::iter::once(text(&icon["link"]))
                    .chain(items(&entry["links"]).iter().map(|l| text(&l["link"])))
                    .find(|url| {
                        matches!(
                            split_https(url),
                            Some(("www.miyoushe.com" | "miyoushe.com", _))
                        )
                    })?;
                Some((text(&icon["url"]), link))
            })
    }
}

pub(crate) const GENSHIN_ICONS: &str =
    "https://api-takumi.mihoyo.com/event/platsimulator/config?gids=2&game=hk4e";
pub(crate) const RAIL_ICONS: &str =
    "https://api-takumi.mihoyo.com/event/rpgsimulator/config?game=hkrpg";

/// 按名称索引的角色与装备图标。未支持的游戏不会发起网络请求。
pub fn icons(transport: &impl Transport, game: Game) -> Option<HashMap<String, String>> {
    let (endpoint, groups, name_key, image_key) = match game {
        Game::Genshin => (GENSHIN_ICONS, ["all_avatar", "all_weapon"], "name", "icon"),
        Game::StarRail => (RAIL_ICONS, ["avatar", "equipment"], "item_name", "icon_url"),
        Game::Zenless => return None,
    };
    let bytes = transport.get(endpoint, &[]).ok()?;
    if bytes.len() > 8 * 1024 * 1024 {
        return None;
    }
    let root: Value = serde_json::from_slice(&bytes).ok()?;
    if root["retcode"].as_i64() != Some(0) {
        return None;
    }
    let mut catalog = HashMap::new();
    for group in groups {
        for item in items(&root["data"][group]).iter().take(2048) {
            let name = text(&item[name_key]);
            let Some(url) = item[image_key].as_str() else {
                continue;
            };
            if !name.is_empty()
                && (url.starts_with("https://act-webstatic.mihoyo.com/")
                    || url.starts_with("https://uploadstatic.mihoyo.com/hk4e/e20200928calculate/")
                    || url.starts_with("https://fastcdn.mihoyo.com/static-resource-v2/"))
            {
                catalog.insert(name.to_owned(), url.to_owned());
            }
        }
    }
    (!catalog.is_empty()).then_some(catalog)
}

#[cfg(test)]
mod tests;
