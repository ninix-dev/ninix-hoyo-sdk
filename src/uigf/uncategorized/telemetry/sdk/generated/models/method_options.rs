// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`SDKUploadApiClient::upload()`](crate::uncategorized::telemetry::sdk::generated::clients::SDKUploadApiClient::upload()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct SDKUploadApiClientUploadOptions<'a> {
    pub authorization: Option<String>,

    pub cms_signature: Option<String>,

    pub content_md5: Option<String>,

    pub date: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
