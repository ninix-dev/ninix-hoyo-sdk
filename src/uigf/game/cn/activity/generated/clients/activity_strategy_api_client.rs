// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::cn::activity::generated::models::{
        ActivityStrategyApiClientGetHomeInfoOptions, ActivityStrategyApiClientGetHomeNavbarOptions,
        ActivityStrategyApiClientGetLatestContentOptions,
    },
    models::{
        ApiResponseStrategyHomeInfoData, ApiResponseStrategyHomeNavbarData,
        ApiResponseStrategyLatestContentData,
    },
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct ActivityStrategyApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl ActivityStrategyApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.CN.Activity.StrategyApi.getHomeInfo")]
    pub async fn get_home_info(
        &self,
        app_sn: &str,
        options: Option<ActivityStrategyApiClientGetHomeInfoOptions<'_>>,
    ) -> Result<Response<ApiResponseStrategyHomeInfoData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/common/blackboard/ys_strategy/v1/home/index/info");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("app_sn", app_sn);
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

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.CN.Activity.StrategyApi.getHomeNavbar")]
    pub async fn get_home_navbar(
        &self,
        app_sn: &str,
        options: Option<ActivityStrategyApiClientGetHomeNavbarOptions<'_>>,
    ) -> Result<Response<ApiResponseStrategyHomeNavbarData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/common/blackboard/ys_strategy/v1/home/index/navbar");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("app_sn", app_sn);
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

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.CN.Activity.StrategyApi.getLatestContent")]
    pub async fn get_latest_content(
        &self,
        app_sn: &str,
        options: Option<ActivityStrategyApiClientGetLatestContentOptions<'_>>,
    ) -> Result<Response<ApiResponseStrategyLatestContentData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/common/blackboard/ys_strategy/v1/content/latest");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("app_sn", app_sn);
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
