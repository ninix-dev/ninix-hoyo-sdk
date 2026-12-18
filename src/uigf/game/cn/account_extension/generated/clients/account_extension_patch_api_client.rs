// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::cn::account_extension::generated::models::AccountExtensionPatchApiClientGetPatchOptions,
    models::ApiResponsePatchData,
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct AccountExtensionPatchApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl AccountExtensionPatchApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.CN.AccountExtension.PatchApi.getPatch")]
    pub async fn get_patch(
        &self,
        app_id: i32,
        app_version: &str,
        channel: &str,
        game_version: &str,
        options: Option<AccountExtensionPatchApiClientGetPatchOptions<'_>>,
    ) -> Result<Response<ApiResponsePatchData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/ptolemaios_api/api/getPatch");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("app_id", app_id.to_string());
        query_builder.set_pair("app_version", app_version);
        query_builder.set_pair("channel", channel);
        query_builder.set_pair("game_version", game_version);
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
}
