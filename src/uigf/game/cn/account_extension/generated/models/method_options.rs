// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`AccountExtensionPatchApiClient::get_patch()`](crate::game::cn::account_extension::generated::clients::AccountExtensionPatchApiClient::get_patch()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct AccountExtensionPatchApiClientGetPatchOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`AccountExtensionRedDotApiClient::get_batch()`](crate::game::cn::account_extension::generated::clients::AccountExtensionRedDotApiClient::get_batch()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct AccountExtensionRedDotApiClientGetBatchOptions<'a> {
    pub cookie: Option<String>,

    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
