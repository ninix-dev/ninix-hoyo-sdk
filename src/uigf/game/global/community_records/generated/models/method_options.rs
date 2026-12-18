// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`CommunityRecordsGenshinChallengeApiClient::get_imaginarium_theater()`](crate::game::global::community_records::generated::clients::CommunityRecordsGenshinChallengeApiClient::get_imaginarium_theater()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityRecordsGenshinChallengeApiClientGetImaginariumTheaterOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CommunityRecordsGenshinChallengeApiClient::get_spiral_abyss()`](crate::game::global::community_records::generated::clients::CommunityRecordsGenshinChallengeApiClient::get_spiral_abyss()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityRecordsGenshinChallengeApiClientGetSpiralAbyssOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CommunityRecordsGenshinChallengeApiClient::get_stygian_onslaught()`](crate::game::global::community_records::generated::clients::CommunityRecordsGenshinChallengeApiClient::get_stygian_onslaught()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityRecordsGenshinChallengeApiClientGetStygianOnslaughtOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CommunityRecordsHonkaiImpactApiClient::get_daily_note()`](crate::game::global::community_records::generated::clients::CommunityRecordsHonkaiImpactApiClient::get_daily_note()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityRecordsHonkaiImpactApiClientGetDailyNoteOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityRecordsHonkaiImpactApiClient::get_index()`](crate::game::global::community_records::generated::clients::CommunityRecordsHonkaiImpactApiClient::get_index()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityRecordsHonkaiImpactApiClientGetIndexOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityRecordsStarRailChallengeApiClient::get_apocalyptic_shadow()`](crate::game::global::community_records::generated::clients::CommunityRecordsStarRailChallengeApiClient::get_apocalyptic_shadow()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityRecordsStarRailChallengeApiClientGetApocalypticShadowOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CommunityRecordsStarRailChallengeApiClient::get_forgotten_hall()`](crate::game::global::community_records::generated::clients::CommunityRecordsStarRailChallengeApiClient::get_forgotten_hall()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityRecordsStarRailChallengeApiClientGetForgottenHallOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CommunityRecordsStarRailChallengeApiClient::get_pure_fiction()`](crate::game::global::community_records::generated::clients::CommunityRecordsStarRailChallengeApiClient::get_pure_fiction()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityRecordsStarRailChallengeApiClientGetPureFictionOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CommunityRecordsStarRailChallengeApiClient::get_simulated_universe()`](crate::game::global::community_records::generated::clients::CommunityRecordsStarRailChallengeApiClient::get_simulated_universe()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityRecordsStarRailChallengeApiClientGetSimulatedUniverseOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CommunityRecordsUserApiClient::get_full_info()`](crate::game::global::community_records::generated::clients::CommunityRecordsUserApiClient::get_full_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityRecordsUserApiClientGetFullInfoOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
