// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    api::request::models::ZenlessFeedbackCollectionRequest,
    game::cn::activity::generated::models::{
        ActivityZenlessFeedbackApiClientCollectOptions,
        ActivityZenlessFeedbackApiClientGetCurrentScheduleOptions,
    },
    models::{ApiResponseEmptyData, ApiResponseZenlessFeedbackScheduleData},
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, RequestContent, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct ActivityZenlessFeedbackApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl ActivityZenlessFeedbackApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.CN.Activity.ZenlessFeedbackApi.collect")]
    pub async fn collect(
        &self,
        body: RequestContent<ZenlessFeedbackCollectionRequest>,
        options: Option<ActivityZenlessFeedbackApiClientCollectOptions<'_>>,
    ) -> Result<Response<ApiResponseEmptyData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/event/nap_feedback/user/collect_feedback");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
        if let Some(cookie) = options.cookie.as_ref() {
            request.insert_header("cookie", cookie);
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
    #[tracing::function("UIGF.Mihoyo.Game.CN.Activity.ZenlessFeedbackApi.getCurrentSchedule")]
    pub async fn get_current_schedule(
        &self,
        region: &str,
        source: i32,
        tool_type: i32,
        uid: i64,
        options: Option<ActivityZenlessFeedbackApiClientGetCurrentScheduleOptions<'_>>,
    ) -> Result<Response<ApiResponseZenlessFeedbackScheduleData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/event/nap_feedback/user/get_cur_schedule");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("region", region);
        query_builder.set_pair("source", source.to_string());
        query_builder.set_pair("tool_type", tool_type.to_string());
        query_builder.set_pair("uid", uid.to_string());
        query_builder.build();
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
        if let Some(cookie) = options.cookie.as_ref() {
            request.insert_header("cookie", cookie);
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
