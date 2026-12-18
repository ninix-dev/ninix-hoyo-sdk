// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::genshin::sdk::{
        models::{ProtocolVersionRequest, RedDotRequest},
        secure::generated::models::{
            SecureSecureApiClientCompareProtocolVersionOptions,
            SecureSecureApiClientGetRedDotsOptions,
        },
    },
    models::{ApiResponseSdkProtocolVersionComparisonData, ApiResponseSdkRedDotData},
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, RequestContent, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct SecureSecureApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl SecureSecureApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.SDK.Secure.SecureApi.compareProtocolVersion")]
    pub async fn compare_protocol_version(
        &self,
        body: RequestContent<ProtocolVersionRequest>,
        options: Option<SecureSecureApiClientCompareProtocolVersionOptions<'_>>,
    ) -> Result<Response<ApiResponseSdkProtocolVersionComparisonData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/hk4e_cn/combo/granter/api/compareProtocolVersion");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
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
        request.set_body(body);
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.SDK.Secure.SecureApi.getRedDots")]
    pub async fn get_red_dots(
        &self,
        body: RequestContent<RedDotRequest>,
        options: Option<SecureSecureApiClientGetRedDotsOptions<'_>>,
    ) -> Result<Response<ApiResponseSdkRedDotData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/hk4e_cn/combo/red_dot/list");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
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
        request.set_body(body);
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
