// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`StaticStaticApiHubClient::get_static_resource()`](crate::mi_you_she::static_api::generated::clients::StaticStaticApiHubClient::get_static_resource()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct StaticStaticApiHubClientGetStaticResourceOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`StaticStaticMiscApiClient::get_all_resource_versions()`](crate::mi_you_she::static_api::generated::clients::StaticStaticMiscApiClient::get_all_resource_versions()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct StaticStaticMiscApiClientGetAllResourceVersionsOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`StaticStaticPreloadApiClient::get_latest_version()`](crate::mi_you_she::static_api::generated::clients::StaticStaticPreloadApiClient::get_latest_version()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct StaticStaticPreloadApiClientGetLatestVersionOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`StaticStaticSearchApiClient::get_pre_keyword()`](crate::mi_you_she::static_api::generated::clients::StaticStaticSearchApiClient::get_pre_keyword()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct StaticStaticSearchApiClientGetPreKeywordOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
