// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    api::request::models::SdkTelemetryUploadEvent,
    uncategorized::{
        models::UploadResponse, telemetry::sdk::generated::models::SDKUploadApiClientUploadOptions,
    },
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, RequestContent, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct SDKUploadApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl SDKUploadApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Uncategorized.Telemetry.SDK.UploadApi.upload")]
    pub async fn upload(
        &self,
        body: RequestContent<Vec<SdkTelemetryUploadEvent>>,
        options: Option<SDKUploadApiClientUploadOptions<'_>>,
    ) -> Result<Response<UploadResponse>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/sdk/dataUpload");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        if let Some(authorization) = options.authorization.as_ref() {
            request.insert_header("authorization", authorization);
        }
        if let Some(content_md5) = options.content_md5.as_ref() {
            request.insert_header("content-md5", content_md5);
        }
        request.insert_header("content-type", "application/json");
        if let Some(date) = options.date.as_ref() {
            request.insert_header("date", date);
        }
        if let Some(cms_signature) = options.cms_signature.as_ref() {
            request.insert_header("cms-signature", cms_signature);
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
