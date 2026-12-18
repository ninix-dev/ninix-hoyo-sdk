// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    api::response::models::{
        AuthKeyData, CommunityAppConfigData, CommunityHomeData, EmptyData, LoginCaptchaData,
        MobileAppSplashData, MobileBusinessesData, MobileDiscussionData, MobileEmoticonData,
        MobileEntityReviewData, MobileFeedPostsData, MobileGameCenterData, MobileGameListData,
        MobileMissionsStateData, MobileMyselfPageConfigData, MobileNotificationSettingsData,
        MobilePreloadConfigData, MobileReplyPermissionData, MobileStartupData,
        MobileTeenagerInfoData, MobileUnreadInfoData, MobileUnreadMessageData,
        MobileUserInstantListData, MobileUserSettingsData, MobileVideoPermissionData,
        MobileVillaSitePushData, MobileWindowPrepareData, MobileWindowShowData,
        PassportSwitchStatusData, PatchData, RedDotBatchData, ReleaseData, SdkFeCnConfigData,
        SdkPorteData, StaticLatestVersionData, StaticPreKeywordData, StaticResourceData,
        StaticResourceVersionsData, StrategyHomeInfoData, StrategyHomeNavbarData,
        StrategyLatestContentData, ZenlessFeedbackScheduleData,
    },
    commerce::models::{CurrencyAndCountry, OrderStatus, ShopGoods},
    community::models::{ForumList, Post, PostList},
    game::{
        models::{CharacterList, DeviceFingerprint, PandaQrResponse},
        response::models::{
            AnnouncementAlertData, AnnouncementContentData, AnnouncementListData,
            AnnouncementPictureData, GateAddressData, GcgBasicInfoData, GcgCardBackListData,
            GcgCardListData, GcgChallengeRecordData, GcgChallengeScheduleData, GcgCoversData,
            GcgDeckListData, GcgMatchListData, GenshinActivityCalendarData,
            GenshinCharacterMasterData, GenshinDailyNoteData, GenshinExternalContentData,
            GenshinGameRecordCardData, GenshinRecordIndexData, GenshinRoleBasicInfoData,
            GenshinSpiralAbyssData, GenshinStygianData, GenshinStygianPopularityData,
            GenshinTheaterData, GenshinToolData, GranterLoginData, SdkComboConfigData,
            SdkGranterConfigData, SdkPrecacheConfigData, SdkProtocolVersionComparisonData,
            SdkRedDotData, SdkShieldConfigData, ZenlessAbyssSeasonTwoSummaryData,
            ZenlessAbyssSummaryData, ZenlessActivityCalendarData, ZenlessClimbingTowerDetailData,
            ZenlessDailyNoteData, ZenlessDeadlyAssaultSummaryData, ZenlessExplorationDetailData,
            ZenlessGachaCalendarData, ZenlessIndexData, ZenlessLedgerMonthInfoData,
            ZenlessShiyuDefenseData, ZenlessThresholdSimulationPeriodSummaryData,
        },
    },
    launcher::models::GameBasicInfo,
    uncategorized::models::{ComboTokenUploadCredentials, UgcTokenInfo},
    utility::device::models::DeviceExtensionList,
};
use azure_core::{Value, fmt::SafeDebug};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct Announcement {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ann_id: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_prop: Option<i32>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct AnnouncementList {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<Vec<Announcement>>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponse {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseAnnouncementAlertData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<AnnouncementAlertData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseAnnouncementContentData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<AnnouncementContentData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseAnnouncementList {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<AnnouncementList>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseAnnouncementListData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<AnnouncementListData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseAnnouncementPictureData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<AnnouncementPictureData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseAuthKeyData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<AuthKeyData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseAuthTicketLoginData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<AuthTicketLoginData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseCharacterList {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<CharacterList>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseComboTokenUploadCredentials {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ComboTokenUploadCredentials>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseCommunityAppConfigData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<CommunityAppConfigData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseCommunityHomeData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<CommunityHomeData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseCommunityUser {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<CommunityUser>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseCurrencyAndCountry {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<CurrencyAndCountry>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseDeviceExtensionList {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DeviceExtensionList>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseDeviceFingerprint {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DeviceFingerprint>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseEmptyData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<EmptyData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseForumList {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ForumList>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGachaLogPage {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GachaLogPage>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGameRoleList {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GameRoleList>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGateAddressData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GateAddressData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGcgBasicInfoData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GcgBasicInfoData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGcgCardBackListData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GcgCardBackListData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGcgCardListData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GcgCardListData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGcgChallengeRecordData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GcgChallengeRecordData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGcgChallengeScheduleData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GcgChallengeScheduleData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGcgCoversData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GcgCoversData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGcgDeckListData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GcgDeckListData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGcgMatchListData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GcgMatchListData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinActivityCalendarData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinActivityCalendarData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinCharacterMasterData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinCharacterMasterData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinDailyNoteData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinDailyNoteData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinExternalContentData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinExternalContentData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinGameRecordCardData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinGameRecordCardData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinRecordIndexData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinRecordIndexData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinRoleBasicInfoData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinRoleBasicInfoData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinSpiralAbyssData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinSpiralAbyssData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinStygianData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinStygianData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinStygianPopularityData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinStygianPopularityData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinTheaterData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinTheaterData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGenshinToolData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GenshinToolData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseGranterLoginData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GranterLoginData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseJsonObject {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<JsonObject>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseLoginCaptchaData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<LoginCaptchaData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileAppSplashData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileAppSplashData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileBusinessesData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileBusinessesData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileDiscussionData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileDiscussionData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileEmoticonData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileEmoticonData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileEntityReviewData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileEntityReviewData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileFeedPostsData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileFeedPostsData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileGameCenterData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileGameCenterData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileGameListData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileGameListData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileMissionsStateData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileMissionsStateData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileMyselfPageConfigData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileMyselfPageConfigData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileNotificationSettingsData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileNotificationSettingsData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobilePreloadConfigData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobilePreloadConfigData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileReplyPermissionData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileReplyPermissionData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileStartupData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileStartupData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileTeenagerInfoData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileTeenagerInfoData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileUnreadInfoData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileUnreadInfoData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileUnreadMessageData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileUnreadMessageData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileUserInstantListData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileUserInstantListData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileUserSettingsData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileUserSettingsData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileVideoPermissionData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileVideoPermissionData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileVillaSitePushData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileVillaSitePushData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileWindowPrepareData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileWindowPrepareData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseMobileWindowShowData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MobileWindowShowData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseOrderStatus {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<OrderStatus>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponsePandaQrResponse {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<PandaQrResponse>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponsePassportSwitchStatusData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<PassportSwitchStatusData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponsePatchData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<PatchData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponsePost {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Post>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponsePostList {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<PostList>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseQrLoginStatus {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<QrLoginStatus>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseQrLoginTicket {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<QrLoginTicket>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseRedDotBatchData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<RedDotBatchData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseReleaseData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ReleaseData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseSdkComboConfigData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SdkComboConfigData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseSdkFeCnConfigData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SdkFeCnConfigData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseSdkGranterConfigData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SdkGranterConfigData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseSdkPorteData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SdkPorteData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseSdkPrecacheConfigData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SdkPrecacheConfigData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseSdkProtocolVersionComparisonData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SdkProtocolVersionComparisonData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseSdkRedDotData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SdkRedDotData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseSdkShieldConfigData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SdkShieldConfigData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseShopGoods {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ShopGoods>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseStaticLatestVersionData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<StaticLatestVersionData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseStaticPreKeywordData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<StaticPreKeywordData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseStaticResourceData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<StaticResourceData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseStaticResourceVersionsData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<StaticResourceVersionsData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseStrategyHomeInfoData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<StrategyHomeInfoData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseStrategyHomeNavbarData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<StrategyHomeNavbarData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseStrategyLatestContentData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<StrategyLatestContentData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseTokenInfo {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<TokenInfo>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseUgcTokenInfo {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<UgcTokenInfo>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessAbyssSeasonTwoSummaryData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessAbyssSeasonTwoSummaryData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessAbyssSummaryData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessAbyssSummaryData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessActivityCalendarData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessActivityCalendarData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessClimbingTowerDetailData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessClimbingTowerDetailData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessDailyNoteData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessDailyNoteData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessDeadlyAssaultSummaryData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessDeadlyAssaultSummaryData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessExplorationDetailData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessExplorationDetailData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessFeedbackScheduleData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessFeedbackScheduleData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessGachaCalendarData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessGachaCalendarData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessIndexData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessIndexData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessLedgerMonthInfoData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessLedgerMonthInfoData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessShiyuDefenseData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessShiyuDefenseData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// 米哈游与 HoYoLAB 服务共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ApiResponseZenlessThresholdSimulationPeriodSummaryData {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ZenlessThresholdSimulationPeriodSummaryData>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct AuthTicketLoginData {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub login_ticket: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_realperson: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_hw_open_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub reactivate_info: Option<ReactivateInfo>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub realname_info: Option<RealnameInfo>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<LoginToken>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_info: Option<LoginUserInfo>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct AuthTicketLoginRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct AuthTicketRequest {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_fp: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_model: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_biz: Option<String>,
}

/// 社区账号接口返回的用户资料。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct CommunityUser {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub community_info: Option<JsonObject>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub introduce: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_exp: Option<JsonObject>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct GachaItem {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub gacha_type: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub op_gacha_type: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_type: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct GachaLogPage {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<Vec<GachaItem>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<String>,
}

/// 战绩接口共用的游戏账号标识。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct GameRole {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_biz: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_uid: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_chosen: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_name: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct GameRoleList {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<Vec<GameRole>>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct GameTokenRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_token: Option<String>,
}

/// 生成的客户端会保留此 JSON 对象中服务端定义的属性。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct JsonObject {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,
}

/// HoYoPlay 与 Sophon 接口共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct LauncherResponseGameBasicInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GameBasicInfo>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

/// HoYoPlay 与 Sophon 接口共用的响应结构。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct LauncherResponseJsonObject {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<JsonObject>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct LoginCaptchaRequest {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub area_code: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct LoginToken {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_type: Option<i32>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct LoginUserInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_name: Option<String>,

    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub aid: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub area_code: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity_code: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_adult: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_email_verify: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_time: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub realname: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub rebind_area_code: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub rebind_mobile: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub rebind_mobile_time: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub safe_area_code: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub safe_mobile: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub unmasked_email: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub unmasked_email_type: Option<i32>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct MobileCaptchaLoginRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<String>,

    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub area_code: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct QrLoginCreateRequest {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_fp: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_model: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_name: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct QrLoginStatus {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<JsonObject>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub stat: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct QrLoginStatusRequest {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_fp: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_model: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct QrLoginTicket {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ReactivateInfo {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_after_days: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleting_biz_account: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub reactivate_biz: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct RealnameInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_ticket: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<String>,

    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct TokenExchangeRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dst_token_type: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub src_token: Option<LoginToken>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct TokenInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<i64>,

    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub cookie_token: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_token: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ltoken: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub stoken: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
}
