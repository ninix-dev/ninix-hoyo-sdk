// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`CnLauncherMetadataApiClient::get_all_game_basic_info()`](crate::launcher::cn::generated::clients::CnLauncherMetadataApiClient::get_all_game_basic_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnLauncherMetadataApiClientGetAllGameBasicInfoOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnLauncherMetadataApiClient::get_deprecated_file_configs()`](crate::launcher::cn::generated::clients::CnLauncherMetadataApiClient::get_deprecated_file_configs()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnLauncherMetadataApiClientGetDeprecatedFileConfigsOptions<'a> {
    pub channel: Option<i32>,

    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub sub_channel: Option<i32>,
}

/// 调用 [`CnLauncherMetadataApiClient::get_dx_configs()`](crate::launcher::cn::generated::clients::CnLauncherMetadataApiClient::get_dx_configs()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnLauncherMetadataApiClientGetDxConfigsOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnLauncherMetadataApiClient::get_game_branches()`](crate::launcher::cn::generated::clients::CnLauncherMetadataApiClient::get_game_branches()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnLauncherMetadataApiClientGetGameBranchesOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnLauncherMetadataApiClient::get_game_channel_sdks()`](crate::launcher::cn::generated::clients::CnLauncherMetadataApiClient::get_game_channel_sdks()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnLauncherMetadataApiClientGetGameChannelSdksOptions<'a> {
    pub channel: Option<i32>,

    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub sub_channel: Option<i32>,
}

/// 调用 [`CnLauncherMetadataApiClient::get_game_configs()`](crate::launcher::cn::generated::clients::CnLauncherMetadataApiClient::get_game_configs()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnLauncherMetadataApiClientGetGameConfigsOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnLauncherMetadataApiClient::get_game_packages()`](crate::launcher::cn::generated::clients::CnLauncherMetadataApiClient::get_game_packages()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnLauncherMetadataApiClientGetGamePackagesOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnLauncherMetadataApiClient::get_game_scan_info()`](crate::launcher::cn::generated::clients::CnLauncherMetadataApiClient::get_game_scan_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnLauncherMetadataApiClientGetGameScanInfoOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CnLauncherMetadataApiClient::get_wpf_packages()`](crate::launcher::cn::generated::clients::CnLauncherMetadataApiClient::get_wpf_packages()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnLauncherMetadataApiClientGetWpfPackagesOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
