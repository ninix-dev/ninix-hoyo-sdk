// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`GlobalSophonBuildApiClient::get_build()`](crate::launcher::sophon::global::generated::clients::GlobalSophonBuildApiClient::get_build()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalSophonBuildApiClientGetBuildOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub tag: Option<String>,
}

/// 调用 [`GlobalSophonBuildApiClient::get_patch_build()`](crate::launcher::sophon::global::generated::clients::GlobalSophonBuildApiClient::get_patch_build()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GlobalSophonBuildApiClientGetPatchBuildOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub tag: Option<String>,
}
