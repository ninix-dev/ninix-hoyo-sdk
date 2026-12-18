// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::genshin::ledger::generated::models::{
        LedgerLedgerApiClientGetMonthDetailOptions, LedgerLedgerApiClientGetMonthInfoOptions,
    },
    models::ApiResponseJsonObject,
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct LedgerLedgerApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl LedgerLedgerApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[allow(clippy::too_many_arguments)]
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Ledger.LedgerApi.getMonthDetail")]
    pub async fn get_month_detail(
        &self,
        cookie: String,
        month: i32,
        page: i32,
        type_param: i32,
        bind_uid: &str,
        bind_region: &str,
        options: Option<LedgerLedgerApiClientGetMonthDetailOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/event/ys_ledger/monthDetail");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("bind_region", bind_region);
        query_builder.set_pair("bind_uid", bind_uid);
        if let Some(limit) = options.limit {
            query_builder.set_pair("limit", limit.to_string());
        }
        query_builder.set_pair("month", month.to_string());
        query_builder.set_pair("page", page.to_string());
        query_builder.set_pair("type", type_param.to_string());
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

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Ledger.LedgerApi.getMonthInfo")]
    pub async fn get_month_info(
        &self,
        cookie: String,
        bind_uid: &str,
        bind_region: &str,
        options: Option<LedgerLedgerApiClientGetMonthInfoOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/event/ys_ledger/monthInfo");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("bind_region", bind_region);
        query_builder.set_pair("bind_uid", bind_uid);
        if let Some(month) = options.month {
            query_builder.set_pair("month", month.to_string());
        }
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
