// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`GameAccountActionTicketApiClient::get_by_s_token()`](crate::game::account::generated::clients::GameAccountActionTicketApiClient::get_by_s_token()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameAccountActionTicketApiClientGetBySTokenOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameAccountBindingApiClient::generate_auth_key()`](crate::game::account::generated::clients::GameAccountBindingApiClient::generate_auth_key()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameAccountBindingApiClientGenerateAuthKeyOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameAccountBindingApiClient::get_roles()`](crate::game::account::generated::clients::GameAccountBindingApiClient::get_roles()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameAccountBindingApiClientGetRolesOptions<'a> {
    pub ds: Option<String>,

    pub game_biz: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameAccountCultivationApiClient::batch_compute()`](crate::game::account::generated::clients::GameAccountCultivationApiClient::batch_compute()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameAccountCultivationApiClientBatchComputeOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameAccountCultivationApiClient::list_avatars()`](crate::game::account::generated::clients::GameAccountCultivationApiClient::list_avatars()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameAccountCultivationApiClientListAvatarsOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameAccountCultivationApiClient::list_weapons()`](crate::game::account::generated::clients::GameAccountCultivationApiClient::list_weapons()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameAccountCultivationApiClientListWeaponsOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameAccountCultivationApiClient::sync_avatar_list()`](crate::game::account::generated::clients::GameAccountCultivationApiClient::sync_avatar_list()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameAccountCultivationApiClientSyncAvatarListOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameAccountGameTokenApiClient::exchange_game_token()`](crate::game::account::generated::clients::GameAccountGameTokenApiClient::exchange_game_token()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameAccountGameTokenApiClientExchangeGameTokenOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameAccountGenshinObcApiClient::get_gacha_pool()`](crate::game::account::generated::clients::GameAccountGenshinObcApiClient::get_gacha_pool()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameAccountGenshinObcApiClientGetGachaPoolOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameAccountGenshinObcApiClient::get_home_positions()`](crate::game::account::generated::clients::GameAccountGenshinObcApiClient::get_home_positions()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameAccountGenshinObcApiClientGetHomePositionsOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
