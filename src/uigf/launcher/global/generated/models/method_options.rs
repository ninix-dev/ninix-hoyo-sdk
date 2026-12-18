// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`GlobalLauncherMetadataApiClient::get_all_game_basic_info()`](crate::launcher::global::generated::clients::GlobalLauncherMetadataApiClient::get_all_game_basic_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalLauncherMetadataApiClientGetAllGameBasicInfoOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalLauncherMetadataApiClient::get_deprecated_file_configs()`](crate::launcher::global::generated::clients::GlobalLauncherMetadataApiClient::get_deprecated_file_configs()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalLauncherMetadataApiClientGetDeprecatedFileConfigsOptions<'a> {
    pub channel: Option<i32>,

    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub sub_channel: Option<i32>,
}

/// 调用 [`GlobalLauncherMetadataApiClient::get_dx_configs()`](crate::launcher::global::generated::clients::GlobalLauncherMetadataApiClient::get_dx_configs()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalLauncherMetadataApiClientGetDxConfigsOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalLauncherMetadataApiClient::get_game_branches()`](crate::launcher::global::generated::clients::GlobalLauncherMetadataApiClient::get_game_branches()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalLauncherMetadataApiClientGetGameBranchesOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalLauncherMetadataApiClient::get_game_channel_sdks()`](crate::launcher::global::generated::clients::GlobalLauncherMetadataApiClient::get_game_channel_sdks()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalLauncherMetadataApiClientGetGameChannelSdksOptions<'a> {
    pub channel: Option<i32>,

    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub sub_channel: Option<i32>,
}

/// 调用 [`GlobalLauncherMetadataApiClient::get_game_configs()`](crate::launcher::global::generated::clients::GlobalLauncherMetadataApiClient::get_game_configs()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalLauncherMetadataApiClientGetGameConfigsOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalLauncherMetadataApiClient::get_game_packages()`](crate::launcher::global::generated::clients::GlobalLauncherMetadataApiClient::get_game_packages()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalLauncherMetadataApiClientGetGamePackagesOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalLauncherMetadataApiClient::get_game_scan_info()`](crate::launcher::global::generated::clients::GlobalLauncherMetadataApiClient::get_game_scan_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalLauncherMetadataApiClientGetGameScanInfoOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GlobalLauncherMetadataApiClient::get_wpf_packages()`](crate::launcher::global::generated::clients::GlobalLauncherMetadataApiClient::get_wpf_packages()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalLauncherMetadataApiClientGetWpfPackagesOptions<'a> {
    pub game_ids: Option<Vec<String>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
