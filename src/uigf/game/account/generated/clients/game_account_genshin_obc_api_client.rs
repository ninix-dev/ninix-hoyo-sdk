// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::account::generated::models::{
        GameAccountGenshinObcApiClientGetGachaPoolOptions,
        GameAccountGenshinObcApiClientGetHomePositionsOptions,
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
pub struct GameAccountGenshinObcApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl GameAccountGenshinObcApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Account.GenshinObcApi.getGachaPool")]
    pub async fn get_gacha_pool(
        &self,
        app_sn: &str,
        options: Option<GameAccountGenshinObcApiClientGetGachaPoolOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/common/blackboard/ys_obc/v1/gacha_pool");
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
    #[tracing::function("UIGF.Mihoyo.Game.Account.GenshinObcApi.getHomePositions")]
    pub async fn get_home_positions(
        &self,
        app_sn: &str,
        options: Option<GameAccountGenshinObcApiClientGetHomePositionsOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/common/blackboard/ys_obc/v1/home/position");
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
