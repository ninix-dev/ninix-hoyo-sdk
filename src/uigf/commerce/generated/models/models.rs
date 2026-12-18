// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::models::JsonObject;
use azure_core::{Value, fmt::SafeDebug};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct BonusDescription {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub bonus_desc: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub bonus_goods_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub bonus_icon: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub bonus_unit: Option<i32>,
}

/// 由官方签名的下单数据。`sign` 必须由获授权的
/// 官方客户端或支付集成提供。本 SDK 不
/// 实现支付签名，也不保存支付密钥。
#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct CreateOrderRequest {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<JsonObject>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_info: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct CurrencyAndCountry {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_tier_version: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct OrderStatus {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_num: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_title: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_no: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_plat: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i32>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ShopGood {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub bonus_desc: Option<BonusDescription>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_icon: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_type: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_unit: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub once_bonus_desc: Option<BonusDescription>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier_id: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ShopGoods {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub goods_list: Option<Vec<ShopGood>>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct ShopGoodsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub game: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub released_flag: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
}
