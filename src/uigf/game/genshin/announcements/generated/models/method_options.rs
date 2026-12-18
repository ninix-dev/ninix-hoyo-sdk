// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`AnnouncementsAnnouncementApiClient::get_alert()`](crate::game::genshin::announcements::generated::clients::AnnouncementsAnnouncementApiClient::get_alert()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct AnnouncementsAnnouncementApiClientGetAlertOptions<'a> {
    pub channel_id: Option<i32>,

    pub level: Option<i32>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub uid: Option<String>,
}

/// 调用 [`AnnouncementsAnnouncementApiClient::get_alert_picture()`](crate::game::genshin::announcements::generated::clients::AnnouncementsAnnouncementApiClient::get_alert_picture()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct AnnouncementsAnnouncementApiClientGetAlertPictureOptions<'a> {
    pub channel_id: Option<i32>,

    pub level: Option<i32>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub uid: Option<String>,
}

/// 调用 [`AnnouncementsAnnouncementApiClient::list()`](crate::game::genshin::announcements::generated::clients::AnnouncementsAnnouncementApiClient::list()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct AnnouncementsAnnouncementApiClientListOptions<'a> {
    pub channel_id: Option<i32>,

    pub level: Option<i32>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub uid: Option<String>,
}
