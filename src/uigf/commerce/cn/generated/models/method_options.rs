// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::models::JsonObject;
use azure_core::{
    fmt::SafeDebug,
    http::{ClientMethodOptions, RequestContent},
};

/// 调用 [`CommerceShopApiClient::check_order()`](crate::commerce::cn::generated::clients::CommerceShopApiClient::check_order()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommerceShopApiClientCheckOrderOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommerceShopApiClient::create_order()`](crate::commerce::cn::generated::clients::CommerceShopApiClient::create_order()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommerceShopApiClientCreateOrderOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommerceShopApiClient::fetch_goods()`](crate::commerce::cn::generated::clients::CommerceShopApiClient::fetch_goods()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommerceShopApiClientFetchGoodsOptions<'a> {
    pub cookie: Option<String>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`CommerceShopApiClient::get_currency_and_country_by_ip()`](crate::commerce::cn::generated::clients::CommerceShopApiClient::get_currency_and_country_by_ip()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommerceShopApiClientGetCurrencyAndCountryByIPOptions<'a> {
    pub body: Option<RequestContent<JsonObject>>,

    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
