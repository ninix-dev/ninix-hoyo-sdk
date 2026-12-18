// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use super::ExperimentListRequestAppId;
use azure_core::{Value, fmt::SafeDebug};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct ComboTokenRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ComboTokenUploadCredentials {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_key_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_key_secret: Option<String>,

    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_str: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub oss_callback_url: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_token: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ExperimentAssignment {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub configs: Option<HashMap<String, Value>>,

    #[serde(
        rename = "experimentWhiteList",
        skip_serializing_if = "Option::is_none"
    )]
    pub experiment_white_list: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_id: Option<String>,

    #[serde(rename = "sceneWhiteList", skip_serializing_if = "Option::is_none")]
    pub scene_white_list: Option<bool>,

    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_prop: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct ExperimentListRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<ExperimentListRequestAppId>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_sign: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub experiment_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Vec<ExperimentParameter>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct ExperimentListResponse {
    /// 该接口返回的业务数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Vec<ExperimentAssignment>>,

    /// 服务端返回的诊断信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// 服务端返回的结果码，`0` 通常表示成功。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retcode: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct ExperimentParameter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub k: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub v: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
pub struct H5LogRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct UgcTokenInfo {
    /// 保留未显式声明的其他属性。
    #[serde(flatten)]
    pub additional_properties: Option<HashMap<String, Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ugc_token: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
}

#[derive(Clone, Default, Deserialize, SafeDebug, Serialize)]
#[non_exhaustive]
pub struct UploadResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}
