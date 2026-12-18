// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`RecordCardApiClient::get_game_record_card()`](crate::game::genshin::record::generated::clients::RecordCardApiClient::get_game_record_card()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordCardApiClientGetGameRecordCardOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGameRecordApiClient::get_activity_calendar()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_activity_calendar()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetActivityCalendarOptions<'a> {
    pub challenge: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGameRecordApiClient::get_character_details()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_character_details()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetCharacterDetailsOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGameRecordApiClient::get_character_master()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_character_master()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetCharacterMasterOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGameRecordApiClient::get_character_tps()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_character_tps()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetCharacterTpsOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGameRecordApiClient::get_daily_note()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_daily_note()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetDailyNoteOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGameRecordApiClient::get_external_content()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_external_content()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetExternalContentOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGameRecordApiClient::get_imaginarium_theater()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_imaginarium_theater()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetImaginariumTheaterOptions<'a> {
    pub active: Option<i32>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`RecordGameRecordApiClient::get_index()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_index()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetIndexOptions<'a> {
    pub avatar_list_type: Option<i32>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGameRecordApiClient::get_role_basic_info()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_role_basic_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetRoleBasicInfoOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGameRecordApiClient::get_spiral_abyss()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_spiral_abyss()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetSpiralAbyssOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`RecordGameRecordApiClient::get_stygian_onslaught()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_stygian_onslaught()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetStygianOnslaughtOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub need_all: Option<bool>,

    pub need_detail: Option<bool>,

    pub schedule_type: Option<i32>,
}

/// 调用 [`RecordGameRecordApiClient::get_stygian_popularity()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_stygian_popularity()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetStygianPopularityOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGameRecordApiClient::get_tool()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::get_tool()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientGetToolOptions<'a> {
    pub challenge: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGameRecordApiClient::list_characters()`](crate::game::genshin::record::generated::clients::RecordGameRecordApiClient::list_characters()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGameRecordApiClientListCharactersOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGcgApiClient::get_basic_info()`](crate::game::genshin::record::generated::clients::RecordGcgApiClient::get_basic_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGcgApiClientGetBasicInfoOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGcgApiClient::get_card_back_list()`](crate::game::genshin::record::generated::clients::RecordGcgApiClient::get_card_back_list()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGcgApiClientGetCardBackListOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGcgApiClient::get_card_list()`](crate::game::genshin::record::generated::clients::RecordGcgApiClient::get_card_list()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGcgApiClientGetCardListOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGcgApiClient::get_challenge_record()`](crate::game::genshin::record::generated::clients::RecordGcgApiClient::get_challenge_record()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGcgApiClientGetChallengeRecordOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGcgApiClient::get_challenge_schedule()`](crate::game::genshin::record::generated::clients::RecordGcgApiClient::get_challenge_schedule()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGcgApiClientGetChallengeScheduleOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGcgApiClient::get_covers()`](crate::game::genshin::record::generated::clients::RecordGcgApiClient::get_covers()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGcgApiClientGetCoversOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGcgApiClient::get_deck_list()`](crate::game::genshin::record::generated::clients::RecordGcgApiClient::get_deck_list()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGcgApiClientGetDeckListOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`RecordGcgApiClient::get_match_list()`](crate::game::genshin::record::generated::clients::RecordGcgApiClient::get_match_list()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordGcgApiClientGetMatchListOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
