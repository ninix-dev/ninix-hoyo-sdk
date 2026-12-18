// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`MobileMobileApiHubClient::device_login()`](crate::mi_you_she::mobile::generated::clients::MobileMobileApiHubClient::device_login()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileApiHubClientDeviceLoginOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileApiHubClient::device_logout()`](crate::mi_you_she::mobile::generated::clients::MobileMobileApiHubClient::device_logout()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileApiHubClientDeviceLogoutOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileApiHubClient::get_app_splash()`](crate::mi_you_she::mobile::generated::clients::MobileMobileApiHubClient::get_app_splash()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileApiHubClientGetAppSplashOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileApiHubClient::get_app_startup_data()`](crate::mi_you_she::mobile::generated::clients::MobileMobileApiHubClient::get_app_startup_data()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileApiHubClientGetAppStartupDataOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileApiHubClient::get_game_list()`](crate::mi_you_she::mobile::generated::clients::MobileMobileApiHubClient::get_game_list()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileApiHubClientGetGameListOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileApiHubClient::get_myself_page_config()`](crate::mi_you_she::mobile::generated::clients::MobileMobileApiHubClient::get_myself_page_config()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileApiHubClientGetMyselfPageConfigOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileApiHubClient::get_unread_message_count()`](crate::mi_you_she::mobile::generated::clients::MobileMobileApiHubClient::get_unread_message_count()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileApiHubClientGetUnreadMessageCountOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileApiHubClient::get_user_missions_state()`](crate::mi_you_she::mobile::generated::clients::MobileMobileApiHubClient::get_user_missions_state()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileApiHubClientGetUserMissionsStateOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileApiHubClient::prepare_window()`](crate::mi_you_she::mobile::generated::clients::MobileMobileApiHubClient::prepare_window()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileApiHubClientPrepareWindowOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileApiHubClient::show_window()`](crate::mi_you_she::mobile::generated::clients::MobileMobileApiHubClient::show_window()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileApiHubClientShowWindowOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileChatApiClient::get_user_settings()`](crate::mi_you_she::mobile::generated::clients::MobileMobileChatApiClient::get_user_settings()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileChatApiClientGetUserSettingsOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileForumApiClient::get_discussion_by_game()`](crate::mi_you_she::mobile::generated::clients::MobileMobileForumApiClient::get_discussion_by_game()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileForumApiClientGetDiscussionByGameOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileMiscApiClient::get_recent_emoticons()`](crate::mi_you_she::mobile::generated::clients::MobileMobileMiscApiClient::get_recent_emoticons()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileMiscApiClientGetRecentEmoticonsOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobilePainterApiClient::get_feed_posts()`](crate::mi_you_she::mobile::generated::clients::MobileMobilePainterApiClient::get_feed_posts()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobilePainterApiClientGetFeedPostsOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobilePainterApiClient::get_user_instant_list()`](crate::mi_you_she::mobile::generated::clients::MobileMobilePainterApiClient::get_user_instant_list()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobilePainterApiClientGetUserInstantListOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobilePainterApiClient::get_villa_site_push()`](crate::mi_you_she::mobile::generated::clients::MobileMobilePainterApiClient::get_villa_site_push()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobilePainterApiClientGetVillaSitePushOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobilePostApiClient::get_publish_video_permission()`](crate::mi_you_she::mobile::generated::clients::MobileMobilePostApiClient::get_publish_video_permission()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobilePostApiClientGetPublishVideoPermissionOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobilePreloadApiClient::get_latest_config()`](crate::mi_you_she::mobile::generated::clients::MobileMobilePreloadApiClient::get_latest_config()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobilePreloadApiClientGetLatestConfigOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileReceptionApiClient::get_game_center()`](crate::mi_you_she::mobile::generated::clients::MobileMobileReceptionApiClient::get_game_center()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileReceptionApiClientGetGameCenterOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileTeenagerApiClient::get_info()`](crate::mi_you_she::mobile::generated::clients::MobileMobileTeenagerApiClient::get_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileTeenagerApiClientGetInfoOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileTimelineApiClient::get_unread_info()`](crate::mi_you_she::mobile::generated::clients::MobileMobileTimelineApiClient::get_unread_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileTimelineApiClientGetUnreadInfoOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileUserApiClient::get_notification_settings()`](crate::mi_you_she::mobile::generated::clients::MobileMobileUserApiClient::get_notification_settings()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileUserApiClientGetNotificationSettingsOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileUserApiClient::get_reply_permission()`](crate::mi_you_she::mobile::generated::clients::MobileMobileUserApiClient::get_reply_permission()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileUserApiClientGetReplyPermissionOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileUserApiClient::get_user_businesses()`](crate::mi_you_she::mobile::generated::clients::MobileMobileUserApiClient::get_user_businesses()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileUserApiClientGetUserBusinessesOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileUserApiClient::get_user_full_info()`](crate::mi_you_she::mobile::generated::clients::MobileMobileUserApiClient::get_user_full_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileUserApiClientGetUserFullInfoOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileUserApiClient::login()`](crate::mi_you_she::mobile::generated::clients::MobileMobileUserApiClient::login()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileUserApiClientLoginOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MobileMobileUserInstantApiClient::get_entity_review()`](crate::mi_you_she::mobile::generated::clients::MobileMobileUserInstantApiClient::get_entity_review()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileMobileUserInstantApiClientGetEntityReviewOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
