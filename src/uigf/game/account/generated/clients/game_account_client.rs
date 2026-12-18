// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::game::account::generated::clients::{
    GameAccountActionTicketApiClient, GameAccountBindingApiClient, GameAccountCultivationApiClient,
    GameAccountGameTokenApiClient, GameAccountGenshinObcApiClient,
};
use azure_core::{
    Result,
    fmt::SafeDebug,
    http::{ClientOptions, Pipeline, Url},
    tracing,
};

/// 国服游戏账号绑定、抽卡授权、观测枢和养成计算器接口。
#[tracing::client]
pub struct GameAccountClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

/// 创建 [`GameAccountClient`](GameAccountClient) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct GameAccountClientOptions {
    /// 设置客户端的可选参数。
    pub client_options: ClientOptions,
}

impl GameAccountClient {
    /// 创建无需身份验证的 `GameAccountClient`。
    ///
    /// # 参数
    ///
    /// * `endpoint` 为服务地址。
    /// * `options` 为客户端的可选配置。
    #[tracing::new("UIGF.Mihoyo.Game.Account")]
    pub fn with_no_credential(
        endpoint: &str,
        options: Option<GameAccountClientOptions>,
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

    /// 返回新的 `GameAccountActionTicketApiClient` 实例。
    #[tracing::subclient]
    pub fn get_game_account_action_ticket_api_client(&self) -> GameAccountActionTicketApiClient {
        GameAccountActionTicketApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `GameAccountBindingApiClient` 实例。
    #[tracing::subclient]
    pub fn get_game_account_binding_api_client(&self) -> GameAccountBindingApiClient {
        GameAccountBindingApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `GameAccountCultivationApiClient` 实例。
    #[tracing::subclient]
    pub fn get_game_account_cultivation_api_client(&self) -> GameAccountCultivationApiClient {
        GameAccountCultivationApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `GameAccountGameTokenApiClient` 实例。
    #[tracing::subclient]
    pub fn get_game_account_game_token_api_client(&self) -> GameAccountGameTokenApiClient {
        GameAccountGameTokenApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `GameAccountGenshinObcApiClient` 实例。
    #[tracing::subclient]
    pub fn get_game_account_genshin_obc_api_client(&self) -> GameAccountGenshinObcApiClient {
        GameAccountGenshinObcApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }
}
