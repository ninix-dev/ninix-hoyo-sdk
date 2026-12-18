//! 根据玩家指定的游戏主程序路径、官方历史页或已取得的临时授权查询抽卡记录。
//! [`Pager`] 负责分页并校验各页 UID 是否一致。丢弃未完成的分页器即可取消同步。

pub mod cache;
mod grant;
mod pager;
pub(crate) use grant::is_endpoint;
pub use grant::{Grant, Request};
pub use pager::{Account, Draw, Log, Pager};
#[cfg(feature = "http")]
mod http;
#[cfg(feature = "http")]
pub use http::Client;

use serde::{Deserialize, Serialize};

/// 颂愿与祈愿的授权、卡池和统计相互独立。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum History {
    Genshin,
    Beyond,
    StarRail,
    Zenless,
}

/// 客户端所属的发行区。`China` 包括国服的官方服和渠道服。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    China,
    Global,
}

impl History {
    pub const fn game(self) -> crate::Game {
        match self {
            Self::Genshin | Self::Beyond => crate::Game::Genshin,
            Self::StarRail => crate::Game::StarRail,
            Self::Zenless => crate::Game::Zenless,
        }
    }

    pub const fn regular(game: crate::Game) -> Self {
        match game {
            crate::Game::Genshin => Self::Genshin,
            crate::Game::StarRail => Self::StarRail,
            crate::Game::Zenless => Self::Zenless,
        }
    }

    /// 按官方查询类型列出卡池。原神 400 与 301 合并查询。
    pub fn pools(self) -> &'static [u32] {
        match self {
            Self::Genshin => &[100, 200, 301, 302, 500],
            Self::Beyond => &[1000, 2000],
            Self::StarRail => &[1, 2, 11, 12, 21, 22],
            Self::Zenless => &[1, 2, 3, 5, 102, 103],
        }
    }

    pub fn page_size(self) -> usize {
        if self == Self::Beyond { 5 } else { 20 }
    }
}

/// 抽卡接口返回的错误。错误信息不包含请求参数、服务端原文或本机路径。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("请指定与游戏和区域匹配的本机游戏主程序")]
    InvalidInstall,
    #[error("该安装尚未生成游戏历史缓存")]
    CacheNotFound,
    #[error("暂时无法读取该游戏的历史缓存")]
    CacheIo,
    #[error("游戏历史缓存超过读取限制")]
    CacheTooLarge,
    #[error("缓存中尚无对应的完整历史页")]
    PageNotFound,
    #[error("等待游戏内历史页刷新超时")]
    Timeout,
    #[error("官方历史页或授权参数格式无效")]
    InvalidPage,
    #[error("游戏或区服与授权来源不符")]
    RegionMismatch,
    #[error("返回的角色与本次同步的账号不一致")]
    AccountMismatch,
    #[error("临时授权已失效，请在游戏内重新打开历史页")]
    Expired,
    #[error("请求频率过高，请稍后重试")]
    RateLimited,
    #[error("请求未完成，请检查网络")]
    Network,
    #[error("HTTP 状态码 {0}")]
    Http(u16),
    #[error("服务返回错误码 {0}")]
    Api(i64),
    #[error("历史记录响应不完整或格式错误")]
    InvalidResponse,
    #[error("已收到重复或逆序错误的分页游标")]
    InvalidCursor,
    #[error("同步尚未完成")]
    Incomplete,
    #[error("同步已完成")]
    Complete,
    #[error("没有可确认角色的记录")]
    Empty,
    #[error("已达到单次同步大小限制")]
    Limit,
}
