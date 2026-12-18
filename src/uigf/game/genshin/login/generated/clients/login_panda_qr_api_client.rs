// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::{
        genshin::login::generated::models::{
            LoginPandaQrApiClientCreateOptions, LoginPandaQrApiClientGetStatusOptions,
        },
        models::PandaQrRequest,
    },
    models::ApiResponsePandaQrResponse,
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, RequestContent, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct LoginPandaQrApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl LoginPandaQrApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// 上游已弃用此接口，仅在官方仍支持的场景使用。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Login.PandaQrApi.create")]
    pub async fn create(
        &self,
        body: RequestContent<PandaQrRequest>,
        options: Option<LoginPandaQrApiClientCreateOptions<'_>>,
    ) -> Result<Response<ApiResponsePandaQrResponse>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/hk4e_cn/combo/panda/qrcode/fetch");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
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

    /// 上游已弃用此接口，仅在官方仍支持的场景使用。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Login.PandaQrApi.getStatus")]
    pub async fn get_status(
        &self,
        body: RequestContent<PandaQrRequest>,
        options: Option<LoginPandaQrApiClientGetStatusOptions<'_>>,
    ) -> Result<Response<ApiResponsePandaQrResponse>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/hk4e_cn/combo/panda/qrcode/query");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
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
