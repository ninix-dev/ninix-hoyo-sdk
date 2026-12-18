// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`GachaGachaLogApiClient::get_beyond_history()`](crate::game::genshin::gacha::generated::clients::GachaGachaLogApiClient::get_beyond_history()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GachaGachaLogApiClientGetBeyondHistoryOptions<'a> {
    pub device_type: Option<String>,

    pub end_id: Option<String>,

    pub gacha_id: Option<String>,

    pub game_biz: Option<String>,

    pub game_version: Option<String>,

    pub init_type: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub no_joypad_close: Option<String>,

    pub page: Option<i32>,

    pub region: Option<String>,

    pub size: Option<i32>,

    pub timestamp: Option<String>,

    pub win_mode: Option<String>,
}

/// 调用 [`GachaGachaLogApiClient::get_history()`](crate::game::genshin::gacha::generated::clients::GachaGachaLogApiClient::get_history()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GachaGachaLogApiClientGetHistoryOptions<'a> {
    pub device_type: Option<String>,

    pub end_id: Option<String>,

    pub gacha_id: Option<String>,

    pub game_biz: Option<String>,

    pub game_version: Option<String>,

    pub init_type: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub no_joypad_close: Option<String>,

    pub page: Option<i32>,

    pub region: Option<String>,

    pub size: Option<i32>,

    pub timestamp: Option<String>,

    pub win_mode: Option<String>,
}
