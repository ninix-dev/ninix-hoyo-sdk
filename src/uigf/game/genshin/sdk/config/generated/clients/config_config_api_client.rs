// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::genshin::sdk::config::generated::models::{
        ConfigConfigApiClientGetComboOptions, ConfigConfigApiClientGetGranterConfigOptions,
        ConfigConfigApiClientGetPrecacheOptions, ConfigConfigApiClientGetShieldConfigOptions,
    },
    models::{
        ApiResponseSdkComboConfigData, ApiResponseSdkGranterConfigData,
        ApiResponseSdkPrecacheConfigData, ApiResponseSdkShieldConfigData,
    },
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct ConfigConfigApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl ConfigConfigApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.SDK.Config.ConfigApi.getCombo")]
    pub async fn get_combo(
        &self,
        biz_key: &str,
        client_type: &str,
        options: Option<ConfigConfigApiClientGetComboOptions<'_>>,
    ) -> Result<Response<ApiResponseSdkComboConfigData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/combo/box/api/config/sdk/combo");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("biz_key", biz_key);
        query_builder.set_pair("client_type", client_type);
        query_builder.build();
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
        if let Some(rpc_app_id) = options.rpc_app_id.as_ref() {
            request.insert_header("x-rpc-app_id", rpc_app_id);
        }
        if let Some(rpc_app_version) = options.rpc_app_version.as_ref() {
            request.insert_header("x-rpc-app_version", rpc_app_version);
        }
        if let Some(rpc_channel_id) = options.rpc_channel_id.as_ref() {
            request.insert_header("x-rpc-channel_id", rpc_channel_id);
        }
        if let Some(rpc_channel_version) = options.rpc_channel_version.as_ref() {
            request.insert_header("x-rpc-channel_version", rpc_channel_version);
        }
        if let Some(rpc_client_type) = options.rpc_client_type.as_ref() {
            request.insert_header("x-rpc-client_type", rpc_client_type);
        }
        if let Some(rpc_combo_version) = options.rpc_combo_version.as_ref() {
            request.insert_header("x-rpc-combo_version", rpc_combo_version);
        }
        if let Some(rpc_device_fingerprint) = options.rpc_device_fingerprint.as_ref() {
            request.insert_header("x-rpc-device_fp", rpc_device_fingerprint);
        }
        if let Some(rpc_device_id) = options.rpc_device_id.as_ref() {
            request.insert_header("x-rpc-device_id", rpc_device_id);
        }
        if let Some(rpc_device_model) = options.rpc_device_model.as_ref() {
            request.insert_header("x-rpc-device_model", rpc_device_model);
        }
        if let Some(rpc_device_name) = options.rpc_device_name.as_ref() {
            request.insert_header("x-rpc-device_name", rpc_device_name);
        }
        if let Some(rpc_game_biz) = options.rpc_game_biz.as_ref() {
            request.insert_header("x-rpc-game_biz", rpc_game_biz);
        }
        if let Some(rpc_goods_third_party) = options.rpc_goods_third_party.as_ref() {
            request.insert_header("x-rpc-goods_third_party", rpc_goods_third_party);
        }
        if let Some(rpc_language) = options.rpc_language.as_ref() {
            request.insert_header("x-rpc-language", rpc_language);
        }
        if let Some(rpc_mdk_version) = options.rpc_mdk_version.as_ref() {
            request.insert_header("x-rpc-mdk_version", rpc_mdk_version);
        }
        if let Some(rpc_payment_version) = options.rpc_payment_version.as_ref() {
            request.insert_header("x-rpc-payment_version", rpc_payment_version);
        }
        if let Some(rpc_sdk_version) = options.rpc_sdk_version.as_ref() {
            request.insert_header("x-rpc-sdk_version", rpc_sdk_version);
        }
        if let Some(rpc_sub_channel_id) = options.rpc_sub_channel_id.as_ref() {
            request.insert_header("x-rpc-sub_channel_id", rpc_sub_channel_id);
        }
        if let Some(rpc_system_version) = options.rpc_system_version.as_ref() {
            request.insert_header("x-rpc-sys_version", rpc_system_version);
        }
        let rsp = self
            .pipeline
            .send(
                &ctx,
                &mut request,
                Some(PipelineSendOptions {
                    check_success: CheckSuccessOptions {
                        success_codes: &[200],
                    },
                    ..Default::default()
                }),
            )
            .await?;
        Ok(rsp.into())
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.SDK.Config.ConfigApi.getGranterConfig")]
    pub async fn get_granter_config(
        &self,
        app_id: &str,
        channel_id: &str,
        client_type: &str,
        options: Option<ConfigConfigApiClientGetGranterConfigOptions<'_>>,
    ) -> Result<Response<ApiResponseSdkGranterConfigData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/hk4e_cn/combo/granter/api/getConfig");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("app_id", app_id);
        query_builder.set_pair("channel_id", channel_id);
        query_builder.set_pair("client_type", client_type);
        query_builder.build();
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
        if let Some(rpc_app_id) = options.rpc_app_id.as_ref() {
            request.insert_header("x-rpc-app_id", rpc_app_id);
        }
        if let Some(rpc_app_version) = options.rpc_app_version.as_ref() {
            request.insert_header("x-rpc-app_version", rpc_app_version);
        }
        if let Some(rpc_channel_id) = options.rpc_channel_id.as_ref() {
            request.insert_header("x-rpc-channel_id", rpc_channel_id);
        }
        if let Some(rpc_channel_version) = options.rpc_channel_version.as_ref() {
            request.insert_header("x-rpc-channel_version", rpc_channel_version);
        }
        if let Some(rpc_client_type) = options.rpc_client_type.as_ref() {
            request.insert_header("x-rpc-client_type", rpc_client_type);
        }
        if let Some(rpc_combo_version) = options.rpc_combo_version.as_ref() {
            request.insert_header("x-rpc-combo_version", rpc_combo_version);
        }
        if let Some(rpc_device_fingerprint) = options.rpc_device_fingerprint.as_ref() {
            request.insert_header("x-rpc-device_fp", rpc_device_fingerprint);
        }
        if let Some(rpc_device_id) = options.rpc_device_id.as_ref() {
            request.insert_header("x-rpc-device_id", rpc_device_id);
        }
        if let Some(rpc_device_model) = options.rpc_device_model.as_ref() {
            request.insert_header("x-rpc-device_model", rpc_device_model);
        }
        if let Some(rpc_device_name) = options.rpc_device_name.as_ref() {
            request.insert_header("x-rpc-device_name", rpc_device_name);
        }
        if let Some(rpc_game_biz) = options.rpc_game_biz.as_ref() {
            request.insert_header("x-rpc-game_biz", rpc_game_biz);
        }
        if let Some(rpc_goods_third_party) = options.rpc_goods_third_party.as_ref() {
            request.insert_header("x-rpc-goods_third_party", rpc_goods_third_party);
        }
        if let Some(rpc_language) = options.rpc_language.as_ref() {
            request.insert_header("x-rpc-language", rpc_language);
        }
        if let Some(rpc_mdk_version) = options.rpc_mdk_version.as_ref() {
            request.insert_header("x-rpc-mdk_version", rpc_mdk_version);
        }
        if let Some(rpc_payment_version) = options.rpc_payment_version.as_ref() {
            request.insert_header("x-rpc-payment_version", rpc_payment_version);
        }
        if let Some(rpc_sdk_version) = options.rpc_sdk_version.as_ref() {
            request.insert_header("x-rpc-sdk_version", rpc_sdk_version);
        }
        if let Some(rpc_sub_channel_id) = options.rpc_sub_channel_id.as_ref() {
            request.insert_header("x-rpc-sub_channel_id", rpc_sub_channel_id);
        }
        if let Some(rpc_system_version) = options.rpc_system_version.as_ref() {
            request.insert_header("x-rpc-sys_version", rpc_system_version);
        }
        let rsp = self
            .pipeline
            .send(
                &ctx,
                &mut request,
                Some(PipelineSendOptions {
                    check_success: CheckSuccessOptions {
                        success_codes: &[200],
                    },
                    ..Default::default()
                }),
            )
            .await?;
        Ok(rsp.into())
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.SDK.Config.ConfigApi.getPrecache")]
    pub async fn get_precache(
        &self,
        biz: &str,
        client: &str,
        options: Option<ConfigConfigApiClientGetPrecacheOptions<'_>>,
    ) -> Result<Response<ApiResponseSdkPrecacheConfigData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/combo/box/api/config/sw/precache");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("biz", biz);
        query_builder.set_pair("client", client);
        query_builder.build();
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
        if let Some(rpc_app_id) = options.rpc_app_id.as_ref() {
            request.insert_header("x-rpc-app_id", rpc_app_id);
        }
        if let Some(rpc_app_version) = options.rpc_app_version.as_ref() {
            request.insert_header("x-rpc-app_version", rpc_app_version);
        }
        if let Some(rpc_channel_id) = options.rpc_channel_id.as_ref() {
            request.insert_header("x-rpc-channel_id", rpc_channel_id);
        }
        if let Some(rpc_channel_version) = options.rpc_channel_version.as_ref() {
            request.insert_header("x-rpc-channel_version", rpc_channel_version);
        }
        if let Some(rpc_client_type) = options.rpc_client_type.as_ref() {
            request.insert_header("x-rpc-client_type", rpc_client_type);
        }
        if let Some(rpc_combo_version) = options.rpc_combo_version.as_ref() {
            request.insert_header("x-rpc-combo_version", rpc_combo_version);
        }
        if let Some(rpc_device_fingerprint) = options.rpc_device_fingerprint.as_ref() {
            request.insert_header("x-rpc-device_fp", rpc_device_fingerprint);
        }
        if let Some(rpc_device_id) = options.rpc_device_id.as_ref() {
            request.insert_header("x-rpc-device_id", rpc_device_id);
        }
        if let Some(rpc_device_model) = options.rpc_device_model.as_ref() {
            request.insert_header("x-rpc-device_model", rpc_device_model);
        }
        if let Some(rpc_device_name) = options.rpc_device_name.as_ref() {
            request.insert_header("x-rpc-device_name", rpc_device_name);
        }
        if let Some(rpc_game_biz) = options.rpc_game_biz.as_ref() {
            request.insert_header("x-rpc-game_biz", rpc_game_biz);
        }
        if let Some(rpc_goods_third_party) = options.rpc_goods_third_party.as_ref() {
            request.insert_header("x-rpc-goods_third_party", rpc_goods_third_party);
        }
        if let Some(rpc_language) = options.rpc_language.as_ref() {
            request.insert_header("x-rpc-language", rpc_language);
        }
        if let Some(rpc_mdk_version) = options.rpc_mdk_version.as_ref() {
            request.insert_header("x-rpc-mdk_version", rpc_mdk_version);
        }
        if let Some(rpc_payment_version) = options.rpc_payment_version.as_ref() {
            request.insert_header("x-rpc-payment_version", rpc_payment_version);
        }
        if let Some(rpc_sdk_version) = options.rpc_sdk_version.as_ref() {
            request.insert_header("x-rpc-sdk_version", rpc_sdk_version);
        }
        if let Some(rpc_sub_channel_id) = options.rpc_sub_channel_id.as_ref() {
            request.insert_header("x-rpc-sub_channel_id", rpc_sub_channel_id);
        }
        if let Some(rpc_system_version) = options.rpc_system_version.as_ref() {
            request.insert_header("x-rpc-sys_version", rpc_system_version);
        }
        let rsp = self
            .pipeline
            .send(
                &ctx,
                &mut request,
                Some(PipelineSendOptions {
                    check_success: CheckSuccessOptions {
                        success_codes: &[200],
                    },
                    ..Default::default()
                }),
            )
            .await?;
        Ok(rsp.into())
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.SDK.Config.ConfigApi.getShieldConfig")]
    pub async fn get_shield_config(
        &self,
        client: &str,
        game_key: &str,
        options: Option<ConfigConfigApiClientGetShieldConfigOptions<'_>>,
    ) -> Result<Response<ApiResponseSdkShieldConfigData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/hk4e_cn/mdk/shield/api/loadConfig");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("client", client);
        query_builder.set_pair("game_key", game_key);
        query_builder.build();
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
        if let Some(rpc_app_id) = options.rpc_app_id.as_ref() {
            request.insert_header("x-rpc-app_id", rpc_app_id);
        }
        if let Some(rpc_app_version) = options.rpc_app_version.as_ref() {
            request.insert_header("x-rpc-app_version", rpc_app_version);
        }
        if let Some(rpc_channel_id) = options.rpc_channel_id.as_ref() {
            request.insert_header("x-rpc-channel_id", rpc_channel_id);
        }
        if let Some(rpc_channel_version) = options.rpc_channel_version.as_ref() {
            request.insert_header("x-rpc-channel_version", rpc_channel_version);
        }
        if let Some(rpc_client_type) = options.rpc_client_type.as_ref() {
            request.insert_header("x-rpc-client_type", rpc_client_type);
        }
        if let Some(rpc_combo_version) = options.rpc_combo_version.as_ref() {
            request.insert_header("x-rpc-combo_version", rpc_combo_version);
        }
        if let Some(rpc_device_fingerprint) = options.rpc_device_fingerprint.as_ref() {
            request.insert_header("x-rpc-device_fp", rpc_device_fingerprint);
        }
        if let Some(rpc_device_id) = options.rpc_device_id.as_ref() {
            request.insert_header("x-rpc-device_id", rpc_device_id);
        }
        if let Some(rpc_device_model) = options.rpc_device_model.as_ref() {
            request.insert_header("x-rpc-device_model", rpc_device_model);
        }
        if let Some(rpc_device_name) = options.rpc_device_name.as_ref() {
            request.insert_header("x-rpc-device_name", rpc_device_name);
        }
        if let Some(rpc_game_biz) = options.rpc_game_biz.as_ref() {
            request.insert_header("x-rpc-game_biz", rpc_game_biz);
        }
        if let Some(rpc_goods_third_party) = options.rpc_goods_third_party.as_ref() {
            request.insert_header("x-rpc-goods_third_party", rpc_goods_third_party);
        }
        if let Some(rpc_language) = options.rpc_language.as_ref() {
            request.insert_header("x-rpc-language", rpc_language);
        }
        if let Some(rpc_mdk_version) = options.rpc_mdk_version.as_ref() {
            request.insert_header("x-rpc-mdk_version", rpc_mdk_version);
        }
        if let Some(rpc_payment_version) = options.rpc_payment_version.as_ref() {
            request.insert_header("x-rpc-payment_version", rpc_payment_version);
        }
        if let Some(rpc_sdk_version) = options.rpc_sdk_version.as_ref() {
            request.insert_header("x-rpc-sdk_version", rpc_sdk_version);
        }
        if let Some(rpc_sub_channel_id) = options.rpc_sub_channel_id.as_ref() {
            request.insert_header("x-rpc-sub_channel_id", rpc_sub_channel_id);
        }
        if let Some(rpc_system_version) = options.rpc_system_version.as_ref() {
            request.insert_header("x-rpc-sys_version", rpc_system_version);
        }
        let rsp = self
            .pipeline
            .send(
                &ctx,
                &mut request,
                Some(PipelineSendOptions {
                    check_success: CheckSuccessOptions {
                        success_codes: &[200],
                    },
                    ..Default::default()
                }),
            )
            .await?;
        Ok(rsp.into())
    }
}
