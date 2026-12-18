// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::game::cn::account_extension::generated::clients::{
    AccountExtensionPatchApiClient, AccountExtensionRedDotApiClient,
};
use azure_core::{
    Result,
    fmt::SafeDebug,
    http::{ClientOptions, Pipeline, Url},
    tracing,
};

/// Takumi 域名下的其他国服游戏账号接口。
#[tracing::client]
pub struct AccountExtensionClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

/// 创建 [`AccountExtensionClient`](AccountExtensionClient) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct AccountExtensionClientOptions {
    /// 设置客户端的可选参数。
    pub client_options: ClientOptions,
}

impl AccountExtensionClient {
    /// 创建无需身份验证的 `AccountExtensionClient`。
    ///
    /// # 参数
    ///
    /// * `endpoint` 为服务地址。
    /// * `options` 为客户端的可选配置。
    #[tracing::new("UIGF.Mihoyo.Game.CN.AccountExtension")]
    pub fn with_no_credential(
        endpoint: &str,
        options: Option<AccountExtensionClientOptions>,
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

    /// 返回新的 `AccountExtensionPatchApiClient` 实例。
    #[tracing::subclient]
    pub fn get_account_extension_patch_api_client(&self) -> AccountExtensionPatchApiClient {
        AccountExtensionPatchApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }

    /// 返回新的 `AccountExtensionRedDotApiClient` 实例。
    #[tracing::subclient]
    pub fn get_account_extension_red_dot_api_client(&self) -> AccountExtensionRedDotApiClient {
        AccountExtensionRedDotApiClient {
            endpoint: self.endpoint.clone(),
            pipeline: self.pipeline.clone(),
        }
    }
}
