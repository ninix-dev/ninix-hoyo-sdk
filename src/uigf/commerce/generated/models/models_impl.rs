// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use super::{CreateOrderRequest, ShopGoodsRequest};
use azure_core::{Result, http::RequestContent, json::to_json};

impl TryFrom<CreateOrderRequest> for RequestContent<CreateOrderRequest> {
    type Error = azure_core::Error;
    fn try_from(value: CreateOrderRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<ShopGoodsRequest> for RequestContent<ShopGoodsRequest> {
    type Error = azure_core::Error;
    fn try_from(value: ShopGoodsRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}
