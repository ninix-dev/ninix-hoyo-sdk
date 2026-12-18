// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`RegionListRegionListApiClient::query()`](crate::game::genshin::dispatch::region_list::generated::clients::RegionListRegionListApiClient::query()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RegionListRegionListApiClientQueryOptions<'a> {
    pub binary: Option<String>,

    pub channel_id: Option<String>,

    pub lang: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub platform: Option<String>,

    pub sub_channel_id: Option<String>,

    pub time: Option<String>,

    pub version: Option<String>,
}
