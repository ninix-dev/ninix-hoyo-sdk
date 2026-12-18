// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use super::{
    FavoritePostRequest, LikePostRequest, LunaCheckInRequest, SignInRequest,
    VerificationCreateRequest, VerificationSubmitRequest,
};
use azure_core::{Result, http::RequestContent, json::to_json};

impl TryFrom<FavoritePostRequest> for RequestContent<FavoritePostRequest> {
    type Error = azure_core::Error;
    fn try_from(value: FavoritePostRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<LikePostRequest> for RequestContent<LikePostRequest> {
    type Error = azure_core::Error;
    fn try_from(value: LikePostRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<LunaCheckInRequest> for RequestContent<LunaCheckInRequest> {
    type Error = azure_core::Error;
    fn try_from(value: LunaCheckInRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<SignInRequest> for RequestContent<SignInRequest> {
    type Error = azure_core::Error;
    fn try_from(value: SignInRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<VerificationCreateRequest> for RequestContent<VerificationCreateRequest> {
    type Error = azure_core::Error;
    fn try_from(value: VerificationCreateRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<VerificationSubmitRequest> for RequestContent<VerificationSubmitRequest> {
    type Error = azure_core::Error;
    fn try_from(value: VerificationSubmitRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}
