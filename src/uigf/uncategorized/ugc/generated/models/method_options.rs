// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`UGCLevelApiClient::get_collection_tiny_info()`](crate::uncategorized::ugc::generated::clients::UGCLevelApiClient::get_collection_tiny_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct UGCLevelApiClientGetCollectionTinyInfoOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`UGCLevelApiClient::get_index_redpoint()`](crate::uncategorized::ugc::generated::clients::UGCLevelApiClient::get_index_redpoint()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct UGCLevelApiClientGetIndexRedpointOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`UGCTokenApiClient::get()`](crate::uncategorized::ugc::generated::clients::UGCTokenApiClient::get()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct UGCTokenApiClientGetOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
