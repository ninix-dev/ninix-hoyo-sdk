// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    models::ApiResponseUgcTokenInfo,
    uncategorized::ugc::generated::models::UGCTokenApiClientGetOptions,
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct UGCTokenApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl UGCTokenApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Uncategorized.UGC.TokenApi.get")]
    pub async fn get(
        &self,
        authkey: &str,
        auth_appid: &str,
        lang: &str,
        options: Option<UGCTokenApiClientGetOptions<'_>>,
    ) -> Result<Response<ApiResponseUgcTokenInfo>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/ugc_login/v1/client/ugc_token");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("auth_appid", auth_appid);
        query_builder.set_pair("authkey", authkey);
        query_builder.set_pair("authkey_ver", "1");
        query_builder.set_pair("lang", lang);
        query_builder.set_pair("sign_type", "2");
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
