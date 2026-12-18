// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use super::CharacterDetailRequestCharacterId;
use azure_core::{Value, fmt::SafeDebug};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct AuthKeyRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_appid: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_biz: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_uid: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct CalculateRequest {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct Character {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actived_constellation_num: Option<i32>,

    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub element: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetter: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub rarity: Option<i32>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct CharacterDetailRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub character_ids: Option<Vec<CharacterDetailRequestCharacterId>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_type: Option<i32>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct CharacterList {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<Vec<Character>>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct CharacterListRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_type: Option<i32>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct DeviceFingerprint {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_fp: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub msg: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct DeviceFingerprintRequest {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbs_device_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_fp: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext_fields: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed_time: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct PandaQrRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct PandaQrResponse {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub stat: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}
