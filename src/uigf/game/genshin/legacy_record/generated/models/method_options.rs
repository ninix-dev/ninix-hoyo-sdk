// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`LegacyRecordLegacyCardApiClient::get_game_record_card()`](crate::game::genshin::legacy_record::generated::clients::LegacyRecordLegacyCardApiClient::get_game_record_card()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct LegacyRecordLegacyCardApiClientGetGameRecordCardOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`LegacyRecordWebCardApiClient::get_game_record_card()`](crate::game::genshin::legacy_record::generated::clients::LegacyRecordWebCardApiClient::get_game_record_card()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct LegacyRecordWebCardApiClientGetGameRecordCardOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
