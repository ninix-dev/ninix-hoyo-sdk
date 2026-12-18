// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`CheckInCheckInApiClient::get_home()`](crate::check_in::generated::clients::CheckInCheckInApiClient::get_home()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CheckInCheckInApiClientGetHomeOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub sign_game: Option<String>,
}

/// 调用 [`CheckInCheckInApiClient::get_info()`](crate::check_in::generated::clients::CheckInCheckInApiClient::get_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CheckInCheckInApiClientGetInfoOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub sign_game: Option<String>,
}

/// 调用 [`CheckInCheckInApiClient::get_resign_info()`](crate::check_in::generated::clients::CheckInCheckInApiClient::get_resign_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CheckInCheckInApiClientGetResignInfoOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub sign_game: Option<String>,
}

/// 调用 [`CheckInCheckInApiClient::resign()`](crate::check_in::generated::clients::CheckInCheckInApiClient::resign()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CheckInCheckInApiClientResignOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub sign_game: Option<String>,
}

/// 调用 [`CheckInCheckInApiClient::sign()`](crate::check_in::generated::clients::CheckInCheckInApiClient::sign()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CheckInCheckInApiClientSignOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub sign_game: Option<String>,
}
