// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`GamePerformanceApiClient::verify()`](crate::uncategorized::telemetry::game::generated::clients::GamePerformanceApiClient::verify()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GamePerformanceApiClientVerifyOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameUploadApiClient::upload_crash()`](crate::uncategorized::telemetry::game::generated::clients::GameUploadApiClient::upload_crash()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameUploadApiClientUploadCrashOptions<'a> {
    pub authorization: Option<String>,

    pub cms_signature: Option<String>,

    pub content_md5: Option<String>,

    pub date: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameUploadApiClient::upload_custom()`](crate::uncategorized::telemetry::game::generated::clients::GameUploadApiClient::upload_custom()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameUploadApiClientUploadCustomOptions<'a> {
    pub authorization: Option<String>,

    pub cms_signature: Option<String>,

    pub content_md5: Option<String>,

    pub date: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`GameUploadApiClient::upload_sdk()`](crate::uncategorized::telemetry::game::generated::clients::GameUploadApiClient::upload_sdk()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameUploadApiClientUploadSdkOptions<'a> {
    pub authorization: Option<String>,

    pub cms_signature: Option<String>,

    pub content_md5: Option<String>,

    pub date: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
