// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`ActivityStrategyApiClient::get_home_info()`](crate::game::cn::activity::generated::clients::ActivityStrategyApiClient::get_home_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct ActivityStrategyApiClientGetHomeInfoOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`ActivityStrategyApiClient::get_home_navbar()`](crate::game::cn::activity::generated::clients::ActivityStrategyApiClient::get_home_navbar()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct ActivityStrategyApiClientGetHomeNavbarOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`ActivityStrategyApiClient::get_latest_content()`](crate::game::cn::activity::generated::clients::ActivityStrategyApiClient::get_latest_content()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct ActivityStrategyApiClientGetLatestContentOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`ActivityZenlessFeedbackApiClient::collect()`](crate::game::cn::activity::generated::clients::ActivityZenlessFeedbackApiClient::collect()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct ActivityZenlessFeedbackApiClientCollectOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`ActivityZenlessFeedbackApiClient::get_current_schedule()`](crate::game::cn::activity::generated::clients::ActivityZenlessFeedbackApiClient::get_current_schedule()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct ActivityZenlessFeedbackApiClientGetCurrentScheduleOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
