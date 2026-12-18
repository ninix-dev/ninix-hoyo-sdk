// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::generated::clients::{
    PassportAccountTokenApiClient, PassportAuthTicketApiClient, PassportCaptchaApiClient,
    PassportQrLoginApiClient, PassportSessionApiClient, PassportWebSessionApiClient,
};
use azure_core::{
    Result,
    fmt::SafeDebug,
    http::{ClientOptions, Pipeline, Url},
    tracing,
};

/// 国服通行证、登录票据、扫码登录和账号令牌接口。
#[tracing::client]
pub struct PassportClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

/// 创建 [`PassportClient`](PassportClient) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportClientOptions {
    /// 设置客户端的可选参数。
    pub client_options: ClientOptions,
}

impl PassportClient {
    /// 创建无需身份验证的 `PassportClient`。
    ///
    /// # 参数
    ///
    /// * `endpoint` 为服务地址。
    /// * `options` 为客户端的可选配置。
    #[tracing::new("UIGF.Mihoyo.Passport")]
    pub fn with_no_credential(
        endpoint: &str,
        options: Option<PassportClientOptions>,
    ) -> Result<Self> {
        let options = options.unwrap_or_default();
        let endpoint = Url::parse(endpoint)?;
        if !endpoint.scheme().starts_with("http") {
            return Err(azure_core::Error::with_message(
                azure_core::error::ErrorKind::Other,
                format!("{endpoint} must use http(s)"),
            ));
        }
        Ok(Self {
            endpoint,
            pipeline: Pipeline::new(
                option_env!("CARGO_PKG_NAME"),
                option_env!("CARGO_PKG_VERSION"),
                options.client_options,
                Vec::default(),
                Vec::default(),
                None,
            ),
        })
    }

    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// 返回新的 `PassportAccountTokenApiClient` 实例。
    #[tracing::subclient]
    pub fn get_passport_account_token_api_client(&self) -> PassportAccountTokenApiClient {
        PassportAccountTokenApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `PassportAuthTicketApiClient` 实例。
    #[tracing::subclient]
    pub fn get_passport_auth_ticket_api_client(&self) -> PassportAuthTicketApiClient {
        PassportAuthTicketApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `PassportCaptchaApiClient` 实例。
    #[tracing::subclient]
    pub fn get_passport_captcha_api_client(&self) -> PassportCaptchaApiClient {
        PassportCaptchaApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `PassportQrLoginApiClient` 实例。
    #[tracing::subclient]
    pub fn get_passport_qr_login_api_client(&self) -> PassportQrLoginApiClient {
        PassportQrLoginApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `PassportSessionApiClient` 实例。
    #[tracing::subclient]
    pub fn get_passport_session_api_client(&self) -> PassportSessionApiClient {
        PassportSessionApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `PassportWebSessionApiClient` 实例。
    #[tracing::subclient]
    pub fn get_passport_web_session_api_client(&self) -> PassportWebSessionApiClient {
        PassportWebSessionApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }
}
