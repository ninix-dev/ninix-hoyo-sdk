// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`StaticConfigurationApiClient::get_cn_porte()`](crate::sdk::static_api::generated::clients::StaticConfigurationApiClient::get_cn_porte()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct StaticConfigurationApiClientGetCnPorteOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`StaticConfigurationApiClient::get_fe_cn_config()`](crate::sdk::static_api::generated::clients::StaticConfigurationApiClient::get_fe_cn_config()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct StaticConfigurationApiClientGetFeCnConfigOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
