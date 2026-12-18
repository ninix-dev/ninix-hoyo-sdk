// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`CnGameRecordsHonkaiImpactApiClient::get_index()`](crate::game::cn::records::generated::clients::CnGameRecordsHonkaiImpactApiClient::get_index()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsHonkaiImpactApiClientGetIndexOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsStarRailApiClient::get_apocalyptic_shadow()`](crate::game::cn::records::generated::clients::CnGameRecordsStarRailApiClient::get_apocalyptic_shadow()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsStarRailApiClientGetApocalypticShadowOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CnGameRecordsStarRailApiClient::get_challenge_peak()`](crate::game::cn::records::generated::clients::CnGameRecordsStarRailApiClient::get_challenge_peak()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsStarRailApiClientGetChallengePeakOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CnGameRecordsStarRailApiClient::get_daily_note()`](crate::game::cn::records::generated::clients::CnGameRecordsStarRailApiClient::get_daily_note()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsStarRailApiClientGetDailyNoteOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsStarRailApiClient::get_forgotten_hall()`](crate::game::cn::records::generated::clients::CnGameRecordsStarRailApiClient::get_forgotten_hall()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsStarRailApiClientGetForgottenHallOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CnGameRecordsStarRailApiClient::get_index()`](crate::game::cn::records::generated::clients::CnGameRecordsStarRailApiClient::get_index()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsStarRailApiClientGetIndexOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsStarRailApiClient::get_pure_fiction()`](crate::game::cn::records::generated::clients::CnGameRecordsStarRailApiClient::get_pure_fiction()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsStarRailApiClientGetPureFictionOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CnGameRecordsStarRailApiClient::get_simulated_universe()`](crate::game::cn::records::generated::clients::CnGameRecordsStarRailApiClient::get_simulated_universe()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsStarRailApiClientGetSimulatedUniverseOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`CnGameRecordsZenlessApiClient::get_daily_note()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessApiClient::get_daily_note()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessApiClientGetDailyNoteOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessApiClient::get_deadly_assault()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessApiClient::get_deadly_assault()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessApiClientGetDeadlyAssaultOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessApiClient::get_gacha_record()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessApiClient::get_gacha_record()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessApiClientGetGachaRecordOptions<'a> {
    pub end_id: Option<i64>,

    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessApiClient::get_index()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessApiClient::get_index()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessApiClientGetIndexOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessApiClient::get_shiyu_defense()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessApiClient::get_shiyu_defense()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessApiClientGetShiyuDefenseOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,

    pub without_v2_detail: Option<bool>,
}

/// 调用 [`CnGameRecordsZenlessApiClient::get_threshold_simulation_detail()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessApiClient::get_threshold_simulation_detail()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessApiClientGetThresholdSimulationDetailOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessApiClient::get_threshold_simulation_summary()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessApiClient::get_threshold_simulation_summary()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessApiClientGetThresholdSimulationSummaryOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessMobileApiClient::get_abyss_season_two_summary()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessMobileApiClient::get_abyss_season_two_summary()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessMobileApiClientGetAbyssSeasonTwoSummaryOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessMobileApiClient::get_abyss_summary()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessMobileApiClient::get_abyss_summary()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessMobileApiClientGetAbyssSummaryOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessMobileApiClient::get_activity_calendar()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessMobileApiClient::get_activity_calendar()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessMobileApiClientGetActivityCalendarOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessMobileApiClient::get_climbing_tower_detail()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessMobileApiClient::get_climbing_tower_detail()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessMobileApiClientGetClimbingTowerDetailOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessMobileApiClient::get_deadly_assault_summary()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessMobileApiClient::get_deadly_assault_summary()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessMobileApiClientGetDeadlyAssaultSummaryOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessMobileApiClient::get_exploration_detail()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessMobileApiClient::get_exploration_detail()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessMobileApiClientGetExplorationDetailOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessMobileApiClient::get_gacha_calendar()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessMobileApiClient::get_gacha_calendar()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessMobileApiClientGetGachaCalendarOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnGameRecordsZenlessMobileApiClient::get_threshold_simulation_period_summary()`](crate::game::cn::records::generated::clients::CnGameRecordsZenlessMobileApiClient::get_threshold_simulation_period_summary()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsZenlessMobileApiClientGetThresholdSimulationPeriodSummaryOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
