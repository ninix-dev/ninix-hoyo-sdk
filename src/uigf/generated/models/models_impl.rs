// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use super::{
    AuthTicketLoginRequest, AuthTicketRequest, GameTokenRequest, JsonObject, LoginCaptchaRequest,
    MobileCaptchaLoginRequest, QrLoginCreateRequest, QrLoginStatusRequest, TokenExchangeRequest,
};
use azure_core::{Result, http::RequestContent, json::to_json};

impl TryFrom<AuthTicketLoginRequest> for RequestContent<AuthTicketLoginRequest> {
    type Error = azure_core::Error;
    fn try_from(value: AuthTicketLoginRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<AuthTicketRequest> for RequestContent<AuthTicketRequest> {
    type Error = azure_core::Error;
    fn try_from(value: AuthTicketRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<GameTokenRequest> for RequestContent<GameTokenRequest> {
    type Error = azure_core::Error;
    fn try_from(value: GameTokenRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<JsonObject> for RequestContent<JsonObject> {
    type Error = azure_core::Error;
    fn try_from(value: JsonObject) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<LoginCaptchaRequest> for RequestContent<LoginCaptchaRequest> {
    type Error = azure_core::Error;
    fn try_from(value: LoginCaptchaRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<MobileCaptchaLoginRequest> for RequestContent<MobileCaptchaLoginRequest> {
    type Error = azure_core::Error;
    fn try_from(value: MobileCaptchaLoginRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<QrLoginCreateRequest> for RequestContent<QrLoginCreateRequest> {
    type Error = azure_core::Error;
    fn try_from(value: QrLoginCreateRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<QrLoginStatusRequest> for RequestContent<QrLoginStatusRequest> {
    type Error = azure_core::Error;
    fn try_from(value: QrLoginStatusRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<TokenExchangeRequest> for RequestContent<TokenExchangeRequest> {
    type Error = azure_core::Error;
    fn try_from(value: TokenExchangeRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}
