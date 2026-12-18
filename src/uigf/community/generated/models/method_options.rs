// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`CommunityApiHubClient::get_all_games_forums()`](crate::community::generated::clients::CommunityApiHubClient::get_all_games_forums()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityApiHubClientGetAllGamesForumsOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityApiHubClient::get_app_config()`](crate::community::generated::clients::CommunityApiHubClient::get_app_config()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityApiHubClientGetAppConfigOptions<'a> {
    pub gid: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityApiHubClient::get_game_list()`](crate::community::generated::clients::CommunityApiHubClient::get_game_list()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityApiHubClientGetGameListOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityApiHubClient::get_home()`](crate::community::generated::clients::CommunityApiHubClient::get_home()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityApiHubClientGetHomeOptions<'a> {
    pub cpu: Option<String>,

    pub device: Option<String>,

    pub exposed_resource_tickets: Option<String>,

    pub is_triggered_by_resource: Option<bool>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub parts: Option<String>,

    pub version: Option<String>,
}

/// 调用 [`CommunityApiHubClient::get_mission_state()`](crate::community::generated::clients::CommunityApiHubClient::get_mission_state()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityApiHubClientGetMissionStateOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityApiHubClient::get_missions()`](crate::community::generated::clients::CommunityApiHubClient::get_missions()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityApiHubClientGetMissionsOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityApiHubClient::get_share_config()`](crate::community::generated::clients::CommunityApiHubClient::get_share_config()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityApiHubClientGetShareConfigOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityApiHubClient::get_vote_results()`](crate::community::generated::clients::CommunityApiHubClient::get_vote_results()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityApiHubClientGetVoteResultsOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityApiHubClient::get_votes()`](crate::community::generated::clients::CommunityApiHubClient::get_votes()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityApiHubClientGetVotesOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityApiHubClient::set_post_vote()`](crate::community::generated::clients::CommunityApiHubClient::set_post_vote()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityApiHubClientSetPostVoteOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityApiHubClient::sign_in()`](crate::community::generated::clients::CommunityApiHubClient::sign_in()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityApiHubClientSignInOptions<'a> {
    pub challenge: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityCoinRecordApiClient::list()`](crate::community::generated::clients::CommunityCoinRecordApiClient::list()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityCoinRecordApiClientListOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityCollectionApiClient::get_detail()`](crate::community::generated::clients::CommunityCollectionApiClient::get_detail()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityCollectionApiClientGetDetailOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityFeedApiClient::get_hot_forum_posts()`](crate::community::generated::clients::CommunityFeedApiClient::get_hot_forum_posts()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityFeedApiClientGetHotForumPostsOptions<'a> {
    pub last_id: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub offset: Option<i32>,

    pub size: Option<i32>,
}

/// 调用 [`CommunityFeedApiClient::get_lottery_user_show()`](crate::community::generated::clients::CommunityFeedApiClient::get_lottery_user_show()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityFeedApiClientGetLotteryUserShowOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityFeedApiClient::get_news()`](crate::community::generated::clients::CommunityFeedApiClient::get_news()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityFeedApiClientGetNewsOptions<'a> {
    pub last_id: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub offset: Option<i32>,

    pub size: Option<i32>,
}

/// 调用 [`CommunityFeedApiClient::get_recent_forum_posts()`](crate::community::generated::clients::CommunityFeedApiClient::get_recent_forum_posts()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityFeedApiClientGetRecentForumPostsOptions<'a> {
    pub last_id: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub offset: Option<i32>,

    pub size: Option<i32>,
}

/// 调用 [`CommunityFeedApiClient::get_timeline()`](crate::community::generated::clients::CommunityFeedApiClient::get_timeline()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityFeedApiClientGetTimelineOptions<'a> {
    pub last_id: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub offset: Option<i32>,

    pub size: Option<i32>,
}

/// 调用 [`CommunityMiscApiClient::create_verification()`](crate::community::generated::clients::CommunityMiscApiClient::create_verification()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityMiscApiClientCreateVerificationOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityMiscApiClient::get_emoticon_set()`](crate::community::generated::clients::CommunityMiscApiClient::get_emoticon_set()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityMiscApiClientGetEmoticonSetOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityMiscApiClient::get_geetest_challenge()`](crate::community::generated::clients::CommunityMiscApiClient::get_geetest_challenge()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityMiscApiClientGetGeetestChallengeOptions<'a> {
    pub action_type: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityMiscApiClient::verify_verification()`](crate::community::generated::clients::CommunityMiscApiClient::verify_verification()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityMiscApiClientVerifyVerificationOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityPostApiClient::get_full_in_collection()`](crate::community::generated::clients::CommunityPostApiClient::get_full_in_collection()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityPostApiClientGetFullInCollectionOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityPostApiClient::get_full()`](crate::community::generated::clients::CommunityPostApiClient::get_full()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityPostApiClientGetFullOptions<'a> {
    pub cookie: Option<String>,

    pub gids: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub read: Option<i32>,
}

/// 调用 [`CommunityPostApiClient::get_replies()`](crate::community::generated::clients::CommunityPostApiClient::get_replies()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityPostApiClientGetRepliesOptions<'a> {
    pub gids: Option<String>,

    pub last_id: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub read: Option<i32>,

    pub size: Option<i32>,
}

/// 调用 [`CommunityPostApiClient::get_sub_replies()`](crate::community::generated::clients::CommunityPostApiClient::get_sub_replies()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityPostApiClientGetSubRepliesOptions<'a> {
    pub last_id: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub size: Option<i32>,
}

/// 调用 [`CommunityPostApiClient::get_topic_posts()`](crate::community::generated::clients::CommunityPostApiClient::get_topic_posts()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityPostApiClientGetTopicPostsOptions<'a> {
    pub last_id: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub offset: Option<i32>,

    pub size: Option<i32>,
}

/// 调用 [`CommunityPostApiClient::get_user_posts()`](crate::community::generated::clients::CommunityPostApiClient::get_user_posts()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityPostApiClientGetUserPostsOptions<'a> {
    pub last_id: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub offset: Option<i32>,

    pub size: Option<i32>,
}

/// 调用 [`CommunityPostApiClient::search()`](crate::community::generated::clients::CommunityPostApiClient::search()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityPostApiClientSearchOptions<'a> {
    pub last_id: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub offset: Option<i32>,

    pub size: Option<i32>,
}

/// 调用 [`CommunityPostApiClient::set_favorite()`](crate::community::generated::clients::CommunityPostApiClient::set_favorite()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityPostApiClientSetFavoriteOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityTopicApiClient::get_full_info()`](crate::community::generated::clients::CommunityTopicApiClient::get_full_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityTopicApiClientGetFullInfoOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommunityUserApiClient::get_full_info()`](crate::community::generated::clients::CommunityUserApiClient::get_full_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityUserApiClientGetFullInfoOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub uid: Option<String>,
}
