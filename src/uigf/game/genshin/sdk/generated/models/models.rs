// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::fmt::SafeDebug;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct GranterLoginRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct ProtocolVersionRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub major: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct RedDotRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_biz: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_level: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
}
