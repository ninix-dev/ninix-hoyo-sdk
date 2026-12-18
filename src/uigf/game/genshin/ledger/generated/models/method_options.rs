// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`LedgerLedgerApiClient::get_month_detail()`](crate::game::genshin::ledger::generated::clients::LedgerLedgerApiClient::get_month_detail()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct LedgerLedgerApiClientGetMonthDetailOptions<'a> {
    pub ds: Option<String>,

    pub limit: Option<i32>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`LedgerLedgerApiClient::get_month_info()`](crate::game::genshin::ledger::generated::clients::LedgerLedgerApiClient::get_month_info()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct LedgerLedgerApiClientGetMonthInfoOptions<'a> {
    pub ds: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub month: Option<i32>,
}
