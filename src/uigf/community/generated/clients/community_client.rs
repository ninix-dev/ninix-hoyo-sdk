// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::community::generated::clients::{
    CommunityApiHubClient, CommunityCoinRecordApiClient, CommunityCollectionApiClient,
    CommunityFeedApiClient, CommunityMiscApiClient, CommunityPostApiClient,
    CommunityTopicApiClient, CommunityUserApiClient,
};
use azure_core::{
    Result,
    fmt::SafeDebug,
    http::{ClientOptions, Pipeline, Url},
    tracing,
};

/// 米游社论坛、帖子、任务和签到接口。
#[tracing::client]
pub struct CommunityClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

/// 创建 [`CommunityClient`](CommunityClient) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityClientOptions {
    /// 设置客户端的可选参数。
    pub client_options: ClientOptions,
}

impl CommunityClient {
    /// 创建无需身份验证的 `CommunityClient`。
    ///
    /// # 参数
    ///
    /// * `endpoint` 为服务地址。
    /// * `options` 为客户端的可选配置。
    #[tracing::new("UIGF.Mihoyo.Community")]
    pub fn with_no_credential(
        endpoint: &str,
        options: Option<CommunityClientOptions>,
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

    /// 返回新的 `CommunityApiHubClient` 实例。
    #[tracing::subclient]
    pub fn get_community_api_hub_client(&self) -> CommunityApiHubClient {
        CommunityApiHubClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CommunityCoinRecordApiClient` 实例。
    #[tracing::subclient]
    pub fn get_community_coin_record_api_client(&self) -> CommunityCoinRecordApiClient {
        CommunityCoinRecordApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CommunityCollectionApiClient` 实例。
    #[tracing::subclient]
    pub fn get_community_collection_api_client(&self) -> CommunityCollectionApiClient {
        CommunityCollectionApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CommunityFeedApiClient` 实例。
    #[tracing::subclient]
    pub fn get_community_feed_api_client(&self) -> CommunityFeedApiClient {
        CommunityFeedApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CommunityMiscApiClient` 实例。
    #[tracing::subclient]
    pub fn get_community_misc_api_client(&self) -> CommunityMiscApiClient {
        CommunityMiscApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CommunityPostApiClient` 实例。
    #[tracing::subclient]
    pub fn get_community_post_api_client(&self) -> CommunityPostApiClient {
        CommunityPostApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CommunityTopicApiClient` 实例。
    #[tracing::subclient]
    pub fn get_community_topic_api_client(&self) -> CommunityTopicApiClient {
        CommunityTopicApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CommunityUserApiClient` 实例。
    #[tracing::subclient]
    pub fn get_community_user_api_client(&self) -> CommunityUserApiClient {
        CommunityUserApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }
}
