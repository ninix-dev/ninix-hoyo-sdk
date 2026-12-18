// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::global::community_records::generated::models::{
        CommunityRecordsGenshinChallengeApiClientGetImaginariumTheaterOptions,
        CommunityRecordsGenshinChallengeApiClientGetSpiralAbyssOptions,
        CommunityRecordsGenshinChallengeApiClientGetStygianOnslaughtOptions,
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
pub struct CommunityRecordsGenshinChallengeApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl CommunityRecordsGenshinChallengeApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function(
        "UIGF.Mihoyo.Game.Global.CommunityRecords.GenshinChallengeApi.getImaginariumTheater"
    )]
    pub async fn get_imaginarium_theater(
        &self,
        cookie: String,
        server: &str,
        role_id: &str,
        options: Option<CommunityRecordsGenshinChallengeApiClientGetImaginariumTheaterOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/role_combat");
        let mut query_builder = url.query_builder();
        if let Some(need_all) = options.need_all {
            query_builder.set_pair("need_all", need_all.to_string());
        }
        if let Some(need_detail) = options.need_detail {
            query_builder.set_pair("need_detail", need_detail.to_string());
        }
        query_builder.set_pair("role_id", role_id);
        if let Some(schedule_type) = options.schedule_type {
            query_builder.set_pair("schedule_type", schedule_type.to_string());
        }
        query_builder.set_pair("server", server);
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
    #[tracing::function(
        "UIGF.Mihoyo.Game.Global.CommunityRecords.GenshinChallengeApi.getSpiralAbyss"
    )]
    pub async fn get_spiral_abyss(
        &self,
        cookie: String,
        server: &str,
        role_id: &str,
        options: Option<CommunityRecordsGenshinChallengeApiClientGetSpiralAbyssOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/spiralAbyss");
        let mut query_builder = url.query_builder();
        if let Some(need_all) = options.need_all {
            query_builder.set_pair("need_all", need_all.to_string());
        }
        if let Some(need_detail) = options.need_detail {
            query_builder.set_pair("need_detail", need_detail.to_string());
        }
        query_builder.set_pair("role_id", role_id);
        if let Some(schedule_type) = options.schedule_type {
            query_builder.set_pair("schedule_type", schedule_type.to_string());
        }
        query_builder.set_pair("server", server);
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
    #[tracing::function(
        "UIGF.Mihoyo.Game.Global.CommunityRecords.GenshinChallengeApi.getStygianOnslaught"
    )]
    pub async fn get_stygian_onslaught(
        &self,
        cookie: String,
        server: &str,
        role_id: &str,
        options: Option<CommunityRecordsGenshinChallengeApiClientGetStygianOnslaughtOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/hard_challenge");
        let mut query_builder = url.query_builder();
        if let Some(need_all) = options.need_all {
            query_builder.set_pair("need_all", need_all.to_string());
        }
        if let Some(need_detail) = options.need_detail {
            query_builder.set_pair("need_detail", need_detail.to_string());
        }
        query_builder.set_pair("role_id", role_id);
        if let Some(schedule_type) = options.schedule_type {
            query_builder.set_pair("schedule_type", schedule_type.to_string());
        }
        query_builder.set_pair("server", server);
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
