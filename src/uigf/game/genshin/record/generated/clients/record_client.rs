// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::game::genshin::record::generated::clients::{
    RecordCardApiClient, RecordGameRecordApiClient, RecordGcgApiClient,
};
use azure_core::{
    Result,
    fmt::SafeDebug,
    http::{ClientOptions, Pipeline, Url},
    tracing,
};

/// TeyvatGuide、胡桃工具箱和 Starward 使用的原神国服战绩接口。
#[tracing::client]
pub struct RecordClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

/// 创建 [`RecordClient`](RecordClient) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct RecordClientOptions {
    /// 设置客户端的可选参数。
    pub client_options: ClientOptions,
}

impl RecordClient {
    /// 创建无需身份验证的 `RecordClient`。
    ///
    /// # 参数
    ///
    /// * `endpoint` 为服务地址。
    /// * `options` 为客户端的可选配置。
    #[tracing::new("UIGF.Mihoyo.Game.Genshin.Record")]
    pub fn with_no_credential(
        endpoint: &str,
        options: Option<RecordClientOptions>,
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

    /// 返回新的 `RecordCardApiClient` 实例。
    #[tracing::subclient]
    pub fn get_record_card_api_client(&self) -> RecordCardApiClient {
        RecordCardApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `RecordGameRecordApiClient` 实例。
    #[tracing::subclient]
    pub fn get_record_game_record_api_client(&self) -> RecordGameRecordApiClient {
        RecordGameRecordApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `RecordGcgApiClient` 实例。
    #[tracing::subclient]
    pub fn get_record_gcg_api_client(&self) -> RecordGcgApiClient {
        RecordGcgApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }
}
