// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`H5BatchApiClient::upload()`](crate::uncategorized::telemetry::h5::generated::clients::H5BatchApiClient::upload()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct H5BatchApiClientUploadOptions<'a> {
    pub date: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
