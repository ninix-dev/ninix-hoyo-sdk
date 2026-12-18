// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::cn::account_extension::generated::models::AccountExtensionRedDotApiClientGetBatchOptions,
    models::ApiResponseRedDotBatchData,
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct AccountExtensionRedDotApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl AccountExtensionRedDotApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.CN.AccountExtension.RedDotApi.getBatch")]
    pub async fn get_batch(
        &self,
        authkey: &str,
        authkey_ver: i32,
        game_biz: &str,
        sign_type: i32,
        users: &str,
        options: Option<AccountExtensionRedDotApiClientGetBatchOptions<'_>>,
    ) -> Result<Response<ApiResponseRedDotBatchData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/common/csc_qna/public/batchGetRedDot");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("authkey", authkey);
        query_builder.set_pair("authkey_ver", authkey_ver.to_string());
        query_builder.set_pair("game_biz", game_biz);
        query_builder.set_pair("sign_type", sign_type.to_string());
        query_builder.set_pair("users", users);
        query_builder.build();
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
        if let Some(cookie) = options.cookie.as_ref() {
            request.insert_header("cookie", cookie);
        }
        if let Some(ds) = options.ds.as_ref() {
            request.insert_header("ds", ds);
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
