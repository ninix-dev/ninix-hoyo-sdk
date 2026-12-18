// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::mi_you_she::mobile::generated::clients::{
    MobileMobileApiHubClient, MobileMobileChatApiClient, MobileMobileForumApiClient,
    MobileMobileMiscApiClient, MobileMobilePainterApiClient, MobileMobilePostApiClient,
    MobileMobilePreloadApiClient, MobileMobileReceptionApiClient, MobileMobileTeenagerApiClient,
    MobileMobileTimelineApiClient, MobileMobileUserApiClient, MobileMobileUserInstantApiClient,
};
use azure_core::{
    Result,
    fmt::SafeDebug,
    http::{ClientOptions, Pipeline, Url},
    tracing,
};

/// 使用 V1 DS 签名的米游社移动端专用接口。
#[tracing::client]
pub struct MobileClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

/// 创建 [`MobileClient`](MobileClient) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct MobileClientOptions {
    /// 设置客户端的可选参数。
    pub client_options: ClientOptions,
}

impl MobileClient {
    /// 创建无需身份验证的 `MobileClient`。
    ///
    /// # 参数
    ///
    /// * `endpoint` 为服务地址。
    /// * `options` 为客户端的可选配置。
    #[tracing::new("UIGF.Mihoyo.MiYouShe.Mobile")]
    pub fn with_no_credential(
        endpoint: &str,
        options: Option<MobileClientOptions>,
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

    /// 返回新的 `MobileMobileApiHubClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_api_hub_client(&self) -> MobileMobileApiHubClient {
        MobileMobileApiHubClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `MobileMobileChatApiClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_chat_api_client(&self) -> MobileMobileChatApiClient {
        MobileMobileChatApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `MobileMobileForumApiClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_forum_api_client(&self) -> MobileMobileForumApiClient {
        MobileMobileForumApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `MobileMobileMiscApiClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_misc_api_client(&self) -> MobileMobileMiscApiClient {
        MobileMobileMiscApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `MobileMobilePainterApiClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_painter_api_client(&self) -> MobileMobilePainterApiClient {
        MobileMobilePainterApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `MobileMobilePostApiClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_post_api_client(&self) -> MobileMobilePostApiClient {
        MobileMobilePostApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `MobileMobilePreloadApiClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_preload_api_client(&self) -> MobileMobilePreloadApiClient {
        MobileMobilePreloadApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `MobileMobileReceptionApiClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_reception_api_client(&self) -> MobileMobileReceptionApiClient {
        MobileMobileReceptionApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `MobileMobileTeenagerApiClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_teenager_api_client(&self) -> MobileMobileTeenagerApiClient {
        MobileMobileTeenagerApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `MobileMobileTimelineApiClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_timeline_api_client(&self) -> MobileMobileTimelineApiClient {
        MobileMobileTimelineApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `MobileMobileUserApiClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_user_api_client(&self) -> MobileMobileUserApiClient {
        MobileMobileUserApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `MobileMobileUserInstantApiClient` 实例。
    #[tracing::subclient]
    pub fn get_mobile_mobile_user_instant_api_client(&self) -> MobileMobileUserInstantApiClient {
        MobileMobileUserInstantApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }
}
