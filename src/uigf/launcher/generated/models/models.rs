// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::models::JsonObject;
use azure_core::{Value, fmt::SafeDebug};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct DxConfigRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_ids: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_info: Option<Vec<GpuInfo>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub launcher_id: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct GameBasicInfo {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_info_list: Option<Vec<JsonObject>>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct GpuInfo {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_id: Option<i32>,
}
