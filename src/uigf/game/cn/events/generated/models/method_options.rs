// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`EventsStarRailLedgerApiClient::get_month_detail()`](crate::game::cn::events::generated::clients::EventsStarRailLedgerApiClient::get_month_detail()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct EventsStarRailLedgerApiClientGetMonthDetailOptions<'a> {
    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub month: Option<String>,

    pub page_size: Option<i32>,
}

/// 调用 [`EventsStarRailLedgerApiClient::get_month_info()`](crate::game::cn::events::generated::clients::EventsStarRailLedgerApiClient::get_month_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct EventsStarRailLedgerApiClientGetMonthInfoOptions<'a> {
    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub month: Option<String>,
}

/// 调用 [`EventsZenlessCultivationApiClient::get_icon_info()`](crate::game::cn::events::generated::clients::EventsZenlessCultivationApiClient::get_icon_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct EventsZenlessCultivationApiClientGetIconInfoOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`EventsZenlessCultivationApiClient::get_items()`](crate::game::cn::events::generated::clients::EventsZenlessCultivationApiClient::get_items()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct EventsZenlessCultivationApiClientGetItemsOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`EventsZenlessLedgerApiClient::get_month_detail()`](crate::game::cn::events::generated::clients::EventsZenlessLedgerApiClient::get_month_detail()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct EventsZenlessLedgerApiClientGetMonthDetailOptions<'a> {
    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub month: Option<String>,

    pub page_size: Option<i32>,

    pub region: Option<String>,

    pub role_id: Option<String>,

    pub server: Option<String>,

    pub uid: Option<String>,
}

/// 调用 [`EventsZenlessLedgerApiClient::get_month_info()`](crate::game::cn::events::generated::clients::EventsZenlessLedgerApiClient::get_month_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct EventsZenlessLedgerApiClientGetMonthInfoOptions<'a> {
    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub month: Option<String>,

    pub region: Option<String>,

    pub role_id: Option<String>,

    pub server: Option<String>,

    pub uid: Option<String>,
}
