// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::mi_you_she::static_api::generated::clients::{
    StaticStaticApiHubClient, StaticStaticMiscApiClient, StaticStaticPreloadApiClient,
    StaticStaticSearchApiClient,
};
use azure_core::{
    Result,
    fmt::SafeDebug,
    http::{ClientOptions, Pipeline, Url},
    tracing,
};

/// 需要 DS 签名的社区元数据由独立的静态接口域名提供。
#[tracing::client]
pub struct StaticClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

/// 创建 [`StaticClient`](StaticClient) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct StaticClientOptions {
    /// 设置客户端的可选参数。
    pub client_options: ClientOptions,
}

impl StaticClient {
    /// 创建无需身份验证的 `StaticClient`。
    ///
    /// # 参数
    ///
    /// * `endpoint` 为服务地址。
    /// * `options` 为客户端的可选配置。
    #[tracing::new("UIGF.Mihoyo.MiYouShe.Static")]
    pub fn with_no_credential(
        endpoint: &str,
        options: Option<StaticClientOptions>,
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

    /// 返回新的 `StaticStaticApiHubClient` 实例。
    #[tracing::subclient]
    pub fn get_static_static_api_hub_client(&self) -> StaticStaticApiHubClient {
        StaticStaticApiHubClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `StaticStaticMiscApiClient` 实例。
    #[tracing::subclient]
    pub fn get_static_static_misc_api_client(&self) -> StaticStaticMiscApiClient {
        StaticStaticMiscApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `StaticStaticPreloadApiClient` 实例。
    #[tracing::subclient]
    pub fn get_static_static_preload_api_client(&self) -> StaticStaticPreloadApiClient {
        StaticStaticPreloadApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `StaticStaticSearchApiClient` 实例。
    #[tracing::subclient]
    pub fn get_static_static_search_api_client(&self) -> StaticStaticSearchApiClient {
        StaticStaticSearchApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }
}
