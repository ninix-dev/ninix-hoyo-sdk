// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    mi_you_she::mobile::generated::models::{
        MobileMobilePainterApiClientGetFeedPostsOptions,
        MobileMobilePainterApiClientGetUserInstantListOptions,
        MobileMobilePainterApiClientGetVillaSitePushOptions,
    },
    models::{
        ApiResponseMobileFeedPostsData, ApiResponseMobileUserInstantListData,
        ApiResponseMobileVillaSitePushData,
    },
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct MobileMobilePainterApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl MobileMobilePainterApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[allow(clippy::too_many_arguments)]
    #[tracing::function("UIGF.Mihoyo.MiYouShe.Mobile.MobilePainterApi.getFeedPosts")]
    pub async fn get_feed_posts(
        &self,
        algorithm_type: i32,
        cpu: &str,
        device: &str,
        filter: &str,
        fresh_action: i32,
        gids: i32,
        is_first_initialize: bool,
        is_triggered_by_resource: bool,
        last_id: &str,
        options: Option<MobileMobilePainterApiClientGetFeedPostsOptions<'_>>,
    ) -> Result<Response<ApiResponseMobileFeedPostsData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/painter/api/feeds/posts");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("algorithm_type", algorithm_type.to_string());
        query_builder.set_pair("cpu", cpu);
        query_builder.set_pair("device", device);
        query_builder.set_pair("filter", filter);
        query_builder.set_pair("fresh_action", fresh_action.to_string());
        query_builder.set_pair("gids", gids.to_string());
        query_builder.set_pair("is_first_initialize", is_first_initialize.to_string());
        query_builder.set_pair(
            "is_triggered_by_resource",
            is_triggered_by_resource.to_string(),
        );
        query_builder.set_pair("last_id", last_id);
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

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[allow(clippy::too_many_arguments)]
    #[tracing::function("UIGF.Mihoyo.MiYouShe.Mobile.MobilePainterApi.getUserInstantList")]
    pub async fn get_user_instant_list(
        &self,
        game_region: &str,
        game_uid: i64,
        offset: i32,
        size: i32,
        uid: i64,
        view_type: i32,
        options: Option<MobileMobilePainterApiClientGetUserInstantListOptions<'_>>,
    ) -> Result<Response<ApiResponseMobileUserInstantListData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/painter/api/user_instant/list");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("game_region", game_region);
        query_builder.set_pair("game_uid", game_uid.to_string());
        query_builder.set_pair("offset", offset.to_string());
        query_builder.set_pair("size", size.to_string());
        query_builder.set_pair("uid", uid.to_string());
        query_builder.set_pair("view_type", view_type.to_string());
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

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.MiYouShe.Mobile.MobilePainterApi.getVillaSitePush")]
    pub async fn get_villa_site_push(
        &self,
        options: Option<MobileMobilePainterApiClientGetVillaSitePushOptions<'_>>,
    ) -> Result<Response<ApiResponseMobileVillaSitePushData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/painter/api/villa/notification/site_push");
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
