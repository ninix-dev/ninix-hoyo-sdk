// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use super::{
    AuthKeyRequest, CalculateRequest, CharacterDetailRequest, CharacterListRequest,
    DeviceFingerprintRequest, PandaQrRequest,
};
use azure_core::{Result, http::RequestContent, json::to_json};

impl TryFrom<AuthKeyRequest> for RequestContent<AuthKeyRequest> {
    type Error = azure_core::Error;
    fn try_from(value: AuthKeyRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<CalculateRequest> for RequestContent<CalculateRequest> {
    type Error = azure_core::Error;
    fn try_from(value: CalculateRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<CharacterDetailRequest> for RequestContent<CharacterDetailRequest> {
    type Error = azure_core::Error;
    fn try_from(value: CharacterDetailRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<CharacterListRequest> for RequestContent<CharacterListRequest> {
    type Error = azure_core::Error;
    fn try_from(value: CharacterListRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<DeviceFingerprintRequest> for RequestContent<DeviceFingerprintRequest> {
    type Error = azure_core::Error;
    fn try_from(value: DeviceFingerprintRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<PandaQrRequest> for RequestContent<PandaQrRequest> {
    type Error = azure_core::Error;
    fn try_from(value: PandaQrRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}
