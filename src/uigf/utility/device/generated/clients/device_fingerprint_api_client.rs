// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::models::DeviceFingerprintRequest,
    models::{ApiResponseDeviceExtensionList, ApiResponseDeviceFingerprint},
    utility::device::generated::models::{
        DeviceFingerprintApiClientGetExtensionListOptions,
        DeviceFingerprintApiClientGetFingerprintOptions,
    },
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, RequestContent, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct DeviceFingerprintApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl DeviceFingerprintApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// 返回设备指纹注册接口要求的客户端扩展字段。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Utility.Device.FingerprintApi.getExtensionList")]
    pub async fn get_extension_list(
        &self,
        platform: &str,
        options: Option<DeviceFingerprintApiClientGetExtensionListOptions<'_>>,
    ) -> Result<Response<ApiResponseDeviceExtensionList>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/device-fp/api/getExtList");
        let mut query_builder = url.query_builder();
        if let Some(app_name) = options.app_name.as_ref() {
            query_builder.set_pair("app_name", app_name);
        }
        query_builder.set_pair("platform", platform);
        query_builder.build();
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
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

    /// 注册有效的客户端设备指纹，返回对应的 `device_fp`。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Utility.Device.FingerprintApi.getFingerprint")]
    pub async fn get_fingerprint(
        &self,
        app_version: String,
        client_type: String,
        requested_with: String,
        body: RequestContent<DeviceFingerprintRequest>,
        options: Option<DeviceFingerprintApiClientGetFingerprintOptions<'_>>,
    ) -> Result<Response<ApiResponseDeviceFingerprint>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/device-fp/api/getFp");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
        request.insert_header("x-requested-with", requested_with);
        request.insert_header("x-rpc-app_version", app_version);
        request.insert_header("x-rpc-client_type", client_type);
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
