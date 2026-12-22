//! 米哈游与 HoYoverse 的游戏历史、战绩、账号流水、启动授权和公开资讯接口。
//! 默认开启 UIGF 服务和异步 HTTP。桌面应用可实现 [`Transport`] 并在工作线程调度请求。
#![cfg_attr(all(feature = "http", feature = "uigf"), doc = include_str!("../README.md"))]

pub mod catalog;
#[cfg(feature = "uigf")]
pub mod checkin;
pub mod gacha;
pub mod launch;
pub mod ledger;
mod official;
pub use official::checked_get;
#[cfg(feature = "uigf")]
pub mod records;

/// 游戏标识，与发行区、角色和卡池独立。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Game {
    Genshin,
    StarRail,
    Zenless,
}

impl Game {
    const ALL: [Self; 3] = [Self::Genshin, Self::StarRail, Self::Zenless];

    /// 米游社国服官方渠道的业务标识。
    pub const fn biz(self) -> &'static str {
        match self {
            Self::Genshin => "hk4e_cn",
            Self::StarRail => "hkrpg_cn",
            Self::Zenless => "nap_cn",
        }
    }
}

/// 由宿主实现的同步只读网络接口，请在工作线程调用。
/// 实现方应关闭重定向，设置响应大小上限和超时时间，避免记录包含临时授权的 URL 或请求头。
pub trait Transport {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> std::io::Result<Vec<u8>>;
}

/// 由 UIGF TypeSpec 生成的底层接口与 DS 辅助工具。
#[cfg(feature = "uigf")]
#[allow(non_camel_case_types, clippy::collapsible_if)]
#[rustfmt::skip]
#[path = "uigf/lib.rs"]
pub mod uigf;
#[cfg(feature = "uigf")]
pub use uigf::*;

/// 构建客户端选项时可以直接引用与底层接口相同版本的依赖。
#[cfg(feature = "uigf")]
pub use azure_core;

#[cfg(feature = "uigf")]
/// 当前版本的 UIGF 服务清单，采用 JSON 格式。
pub const SERVICES_JSON: &str = include_str!("../services.json");
