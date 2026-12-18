// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`GlobalGameRecordsGameRecordApiClient::get_genshin_daily_note()`](crate::game::global::records::generated::clients::GlobalGameRecordsGameRecordApiClient::get_genshin_daily_note()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsGameRecordApiClientGetGenshinDailyNoteOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsGameRecordApiClient::get_genshin_index()`](crate::game::global::records::generated::clients::GlobalGameRecordsGameRecordApiClient::get_genshin_index()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsGameRecordApiClientGetGenshinIndexOptions<'a> {
    pub avatar_list_type: Option<i32>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsGameRecordApiClient::get_star_rail_challenge_peak()`](crate::game::global::records::generated::clients::GlobalGameRecordsGameRecordApiClient::get_star_rail_challenge_peak()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsGameRecordApiClientGetStarRailChallengePeakOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`GlobalGameRecordsGameRecordApiClient::get_star_rail_daily_note()`](crate::game::global::records::generated::clients::GlobalGameRecordsGameRecordApiClient::get_star_rail_daily_note()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsGameRecordApiClientGetStarRailDailyNoteOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsGameRecordApiClient::get_star_rail_index()`](crate::game::global::records::generated::clients::GlobalGameRecordsGameRecordApiClient::get_star_rail_index()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsGameRecordApiClientGetStarRailIndexOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsStarRailLedgerApiClient::get_month_detail()`](crate::game::global::records::generated::clients::GlobalGameRecordsStarRailLedgerApiClient::get_month_detail()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsStarRailLedgerApiClientGetMonthDetailOptions<'a> {
    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub month: Option<String>,

    pub page_size: Option<i32>,
}

/// 调用 [`GlobalGameRecordsStarRailLedgerApiClient::get_month_info()`](crate::game::global::records::generated::clients::GlobalGameRecordsStarRailLedgerApiClient::get_month_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsStarRailLedgerApiClientGetMonthInfoOptions<'a> {
    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub month: Option<String>,
}

/// 调用 [`GlobalGameRecordsZenlessCultivationApiClient::get_icon_info()`](crate::game::global::records::generated::clients::GlobalGameRecordsZenlessCultivationApiClient::get_icon_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsZenlessCultivationApiClientGetIconInfoOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsZenlessCultivationApiClient::get_items()`](crate::game::global::records::generated::clients::GlobalGameRecordsZenlessCultivationApiClient::get_items()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsZenlessCultivationApiClientGetItemsOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsZenlessGameRecordApiClient::get_daily_note()`](crate::game::global::records::generated::clients::GlobalGameRecordsZenlessGameRecordApiClient::get_daily_note()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsZenlessGameRecordApiClientGetDailyNoteOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsZenlessGameRecordApiClient::get_deadly_assault()`](crate::game::global::records::generated::clients::GlobalGameRecordsZenlessGameRecordApiClient::get_deadly_assault()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsZenlessGameRecordApiClientGetDeadlyAssaultOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsZenlessGameRecordApiClient::get_gacha_record()`](crate::game::global::records::generated::clients::GlobalGameRecordsZenlessGameRecordApiClient::get_gacha_record()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsZenlessGameRecordApiClientGetGachaRecordOptions<'a> {
    pub end_id: Option<i64>,

    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsZenlessGameRecordApiClient::get_index()`](crate::game::global::records::generated::clients::GlobalGameRecordsZenlessGameRecordApiClient::get_index()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsZenlessGameRecordApiClientGetIndexOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsZenlessGameRecordApiClient::get_shiyu_defense()`](crate::game::global::records::generated::clients::GlobalGameRecordsZenlessGameRecordApiClient::get_shiyu_defense()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsZenlessGameRecordApiClientGetShiyuDefenseOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`GlobalGameRecordsZenlessGameRecordApiClient::get_threshold_simulation_detail()`](crate::game::global::records::generated::clients::GlobalGameRecordsZenlessGameRecordApiClient::get_threshold_simulation_detail()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsZenlessGameRecordApiClientGetThresholdSimulationDetailOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsZenlessGameRecordApiClient::get_threshold_simulation_summary()`](crate::game::global::records::generated::clients::GlobalGameRecordsZenlessGameRecordApiClient::get_threshold_simulation_summary()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsZenlessGameRecordApiClientGetThresholdSimulationSummaryOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalGameRecordsZenlessLedgerApiClient::get_month_detail()`](crate::game::global::records::generated::clients::GlobalGameRecordsZenlessLedgerApiClient::get_month_detail()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsZenlessLedgerApiClientGetMonthDetailOptions<'a> {
    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub month: Option<String>,

    pub page_size: Option<i32>,
}

/// 调用 [`GlobalGameRecordsZenlessLedgerApiClient::get_month_info()`](crate::game::global::records::generated::clients::GlobalGameRecordsZenlessLedgerApiClient::get_month_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalGameRecordsZenlessLedgerApiClientGetMonthInfoOptions<'a> {
    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub month: Option<String>,
}
