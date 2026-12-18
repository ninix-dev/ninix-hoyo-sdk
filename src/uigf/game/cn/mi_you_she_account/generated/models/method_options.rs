// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`MiYouSheAccountAuthKeyApiClient::generate()`](crate::game::cn::mi_you_she_account::generated::clients::MiYouSheAccountAuthKeyApiClient::generate()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MiYouSheAccountAuthKeyApiClientGenerateOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MiYouSheAccountBindingApiClient::get_roles()`](crate::game::cn::mi_you_she_account::generated::clients::MiYouSheAccountBindingApiClient::get_roles()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MiYouSheAccountBindingApiClientGetRolesOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`MiYouSheAccountReleaseApiClient::get_latest_release()`](crate::game::cn::mi_you_she_account::generated::clients::MiYouSheAccountReleaseApiClient::get_latest_release()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MiYouSheAccountReleaseApiClientGetLatestReleaseOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
