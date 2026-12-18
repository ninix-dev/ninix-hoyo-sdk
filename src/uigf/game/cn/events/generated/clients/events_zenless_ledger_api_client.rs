// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::cn::events::generated::models::{
        EventsZenlessLedgerApiClientGetMonthDetailOptions,
        EventsZenlessLedgerApiClientGetMonthInfoOptions,
    },
    models::{ApiResponseJsonObject, ApiResponseZenlessLedgerMonthInfoData},
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct EventsZenlessLedgerApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl EventsZenlessLedgerApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.CN.Events.ZenlessLedgerApi.getMonthDetail")]
    pub async fn get_month_detail(
        &self,
        cookie: String,
        type_param: &str,
        current_page: i32,
        options: Option<EventsZenlessLedgerApiClientGetMonthDetailOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/event/nap_ledger/month_detail");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("current_page", current_page.to_string());
        if let Some(lang) = options.lang.as_ref() {
            query_builder.set_pair("lang", lang);
        }
        if let Some(month) = options.month.as_ref() {
            query_builder.set_pair("month", month);
        }
        if let Some(page_size) = options.page_size {
            query_builder.set_pair("page_size", page_size.to_string());
        }
        if let Some(region) = options.region.as_ref() {
            query_builder.set_pair("region", region);
        }
        if let Some(role_id) = options.role_id.as_ref() {
            query_builder.set_pair("role_id", role_id);
        }
        if let Some(server) = options.server.as_ref() {
            query_builder.set_pair("server", server);
        }
        query_builder.set_pair("type", type_param);
        if let Some(uid) = options.uid.as_ref() {
            query_builder.set_pair("uid", uid);
        }
        query_builder.build();
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
        request.insert_header("cookie", cookie);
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
    #[tracing::function("UIGF.Mihoyo.Game.CN.Events.ZenlessLedgerApi.getMonthInfo")]
    pub async fn get_month_info(
        &self,
        cookie: String,
        options: Option<EventsZenlessLedgerApiClientGetMonthInfoOptions<'_>>,
    ) -> Result<Response<ApiResponseZenlessLedgerMonthInfoData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/event/nap_ledger/month_info");
        let mut query_builder = url.query_builder();
        if let Some(lang) = options.lang.as_ref() {
            query_builder.set_pair("lang", lang);
        }
        if let Some(month) = options.month.as_ref() {
            query_builder.set_pair("month", month);
        }
        if let Some(region) = options.region.as_ref() {
            query_builder.set_pair("region", region);
        }
        if let Some(role_id) = options.role_id.as_ref() {
            query_builder.set_pair("role_id", role_id);
        }
        if let Some(server) = options.server.as_ref() {
            query_builder.set_pair("server", server);
        }
        if let Some(uid) = options.uid.as_ref() {
            query_builder.set_pair("uid", uid);
        }
        query_builder.build();
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
        request.insert_header("cookie", cookie);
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
