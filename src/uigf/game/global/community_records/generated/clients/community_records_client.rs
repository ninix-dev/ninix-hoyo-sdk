// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::game::global::community_records::generated::clients::{
    CommunityRecordsGenshinChallengeApiClient, CommunityRecordsHonkaiImpactApiClient,
    CommunityRecordsStarRailChallengeApiClient, CommunityRecordsUserApiClient,
};
use azure_core::{
    Result,
    fmt::SafeDebug,
    http::{ClientOptions, Pipeline, Url},
    tracing,
};

/// bbs-api-os 上的国际服社区用户、其他游戏战绩和原神挑战接口。
#[tracing::client]
pub struct CommunityRecordsClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

/// 创建 [`CommunityRecordsClient`](CommunityRecordsClient) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CommunityRecordsClientOptions {
    /// 设置客户端的可选参数。
    pub client_options: ClientOptions,
}

impl CommunityRecordsClient {
    /// 创建无需身份验证的 `CommunityRecordsClient`。
    ///
    /// # 参数
    ///
    /// * `endpoint` 为服务地址。
    /// * `options` 为客户端的可选配置。
    #[tracing::new("UIGF.Mihoyo.Game.Global.CommunityRecords")]
    pub fn with_no_credential(
        endpoint: &str,
        options: Option<CommunityRecordsClientOptions>,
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

    /// 返回新的 `CommunityRecordsGenshinChallengeApiClient` 实例。
    #[tracing::subclient]
    pub fn get_community_records_genshin_challenge_api_client(
        &self,
    ) -> CommunityRecordsGenshinChallengeApiClient {
        CommunityRecordsGenshinChallengeApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CommunityRecordsHonkaiImpactApiClient` 实例。
    #[tracing::subclient]
    pub fn get_community_records_honkai_impact_api_client(
        &self,
    ) -> CommunityRecordsHonkaiImpactApiClient {
        CommunityRecordsHonkaiImpactApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CommunityRecordsStarRailChallengeApiClient` 实例。
    #[tracing::subclient]
    pub fn get_community_records_star_rail_challenge_api_client(
        &self,
    ) -> CommunityRecordsStarRailChallengeApiClient {
        CommunityRecordsStarRailChallengeApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CommunityRecordsUserApiClient` 实例。
    #[tracing::subclient]
    pub fn get_community_records_user_api_client(&self) -> CommunityRecordsUserApiClient {
        CommunityRecordsUserApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }
}
