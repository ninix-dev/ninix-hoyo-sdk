// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    community::generated::models::{CommunityCoinRecordApiClientListOptions, ListRequestAction},
    models::ApiResponseJsonObject,
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct CommunityCoinRecordApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl CommunityCoinRecordApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// 返回米游币的获取或消费记录。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[allow(clippy::too_many_arguments)]
    #[tracing::function("UIGF.Mihoyo.Community.CoinRecordApi.list")]
    pub async fn list(
        &self,
        cookie: String,
        app_id: &str,
        point_sn: &str,
        time: &str,
        action: ListRequestAction,
        size: i32,
        options: Option<CommunityCoinRecordApiClientListOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/common/homutreasure/v1/web/user/record");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("action", action.as_ref());
        query_builder.set_pair("app_id", app_id);
        query_builder.set_pair("point_sn", point_sn);
        query_builder.set_pair("size", size.to_string());
        query_builder.set_pair("time", time);
        query_builder.build();
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
        request.insert_header("cookie", cookie);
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
