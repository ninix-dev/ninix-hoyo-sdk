// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::game::cn::records::generated::clients::{
    CnGameRecordsHonkaiImpactApiClient, CnGameRecordsStarRailApiClient,
    CnGameRecordsZenlessApiClient, CnGameRecordsZenlessMobileApiClient,
};
use azure_core::{
    Result,
    fmt::SafeDebug,
    http::{ClientOptions, Pipeline, Url},
    tracing,
};

/// 崩坏 3、星穹铁道和绝区零的国服战绩接口。
#[tracing::client]
pub struct CnGameRecordsClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

/// 创建 [`CnGameRecordsClient`](CnGameRecordsClient) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct CnGameRecordsClientOptions {
    /// 设置客户端的可选参数。
    pub client_options: ClientOptions,
}

impl CnGameRecordsClient {
    /// 创建无需身份验证的 `CnGameRecordsClient`。
    ///
    /// # 参数
    ///
    /// * `endpoint` 为服务地址。
    /// * `options` 为客户端的可选配置。
    #[tracing::new("UIGF.Mihoyo.Game.CN.Records")]
    pub fn with_no_credential(
        endpoint: &str,
        options: Option<CnGameRecordsClientOptions>,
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

    /// 返回新的 `CnGameRecordsHonkaiImpactApiClient` 实例。
    #[tracing::subclient]
    pub fn get_cn_game_records_honkai_impact_api_client(
        &self,
    ) -> CnGameRecordsHonkaiImpactApiClient {
        CnGameRecordsHonkaiImpactApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CnGameRecordsStarRailApiClient` 实例。
    #[tracing::subclient]
    pub fn get_cn_game_records_star_rail_api_client(&self) -> CnGameRecordsStarRailApiClient {
        CnGameRecordsStarRailApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CnGameRecordsZenlessApiClient` 实例。
    #[tracing::subclient]
    pub fn get_cn_game_records_zenless_api_client(&self) -> CnGameRecordsZenlessApiClient {
        CnGameRecordsZenlessApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `CnGameRecordsZenlessMobileApiClient` 实例。
    #[tracing::subclient]
    pub fn get_cn_game_records_zenless_mobile_api_client(
        &self,
    ) -> CnGameRecordsZenlessMobileApiClient {
        CnGameRecordsZenlessMobileApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }
}
