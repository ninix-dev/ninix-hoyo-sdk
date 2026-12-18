// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`GenshinAnnouncementApiClient::get_alert()`](crate::game::global::genshin::generated::clients::GenshinAnnouncementApiClient::get_alert()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GenshinAnnouncementApiClientGetAlertOptions<'a> {
    pub channel_id: Option<i32>,

    pub level: Option<i32>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub uid: Option<String>,
}

/// 调用 [`GenshinAnnouncementApiClient::get_content()`](crate::game::global::genshin::generated::clients::GenshinAnnouncementApiClient::get_content()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GenshinAnnouncementApiClientGetContentOptions<'a> {
    pub channel_id: Option<i32>,

    pub level: Option<i32>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub uid: Option<String>,
}

/// 调用 [`GenshinAnnouncementApiClient::list()`](crate::game::global::genshin::generated::clients::GenshinAnnouncementApiClient::list()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GenshinAnnouncementApiClientListOptions<'a> {
    pub channel_id: Option<i32>,

    pub level: Option<i32>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub uid: Option<String>,
}

/// 调用 [`GenshinLedgerApiClient::get_month_detail()`](crate::game::global::genshin::generated::clients::GenshinLedgerApiClient::get_month_detail()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GenshinLedgerApiClientGetMonthDetailOptions<'a> {
    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub month: Option<String>,
}

/// 调用 [`GenshinLedgerApiClient::get_month_info()`](crate::game::global::genshin::generated::clients::GenshinLedgerApiClient::get_month_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GenshinLedgerApiClientGetMonthInfoOptions<'a> {
    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub month: Option<String>,
}
