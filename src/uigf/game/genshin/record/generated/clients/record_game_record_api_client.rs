// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::{
        genshin::record::generated::models::{
            RecordGameRecordApiClientGetActivityCalendarOptions,
            RecordGameRecordApiClientGetCharacterDetailsOptions,
            RecordGameRecordApiClientGetCharacterMasterOptions,
            RecordGameRecordApiClientGetCharacterTpsOptions,
            RecordGameRecordApiClientGetDailyNoteOptions,
            RecordGameRecordApiClientGetExternalContentOptions,
            RecordGameRecordApiClientGetImaginariumTheaterOptions,
            RecordGameRecordApiClientGetIndexOptions,
            RecordGameRecordApiClientGetRoleBasicInfoOptions,
            RecordGameRecordApiClientGetSpiralAbyssOptions,
            RecordGameRecordApiClientGetStygianOnslaughtOptions,
            RecordGameRecordApiClientGetStygianPopularityOptions,
            RecordGameRecordApiClientGetToolOptions,
            RecordGameRecordApiClientListCharactersOptions,
        },
        models::{CharacterDetailRequest, CharacterListRequest},
    },
    models::{
        ApiResponseCharacterList, ApiResponseGenshinActivityCalendarData,
        ApiResponseGenshinCharacterMasterData, ApiResponseGenshinDailyNoteData,
        ApiResponseGenshinExternalContentData, ApiResponseGenshinRecordIndexData,
        ApiResponseGenshinRoleBasicInfoData, ApiResponseGenshinSpiralAbyssData,
        ApiResponseGenshinStygianData, ApiResponseGenshinStygianPopularityData,
        ApiResponseGenshinTheaterData, ApiResponseGenshinToolData, ApiResponseJsonObject,
    },
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, RequestContent, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct RecordGameRecordApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl RecordGameRecordApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getActivityCalendar")]
    pub async fn get_activity_calendar(
        &self,
        cookie: String,
        body: RequestContent<CharacterListRequest>,
        options: Option<RecordGameRecordApiClientGetActivityCalendarOptions<'_>>,
    ) -> Result<Response<ApiResponseGenshinActivityCalendarData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/act_calendar");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
        request.insert_header("cookie", cookie);
        if let Some(ds) = options.ds.as_ref() {
            request.insert_header("ds", ds);
        }
        if let Some(challenge) = options.challenge.as_ref() {
            request.insert_header("x-rpc-challenge", challenge);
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

    /// 按 TeyvatGuide 的方式分批发送角色 ID，每批最多 40 个。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getCharacterDetails")]
    pub async fn get_character_details(
        &self,
        cookie: String,
        body: RequestContent<CharacterDetailRequest>,
        options: Option<RecordGameRecordApiClientGetCharacterDetailsOptions<'_>>,
    ) -> Result<Response<ApiResponseCharacterList>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/character/detail");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
        request.insert_header("cookie", cookie);
        if let Some(ds) = options.ds.as_ref() {
            request.insert_header("ds", ds);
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getCharacterMaster")]
    pub async fn get_character_master(
        &self,
        cookie: String,
        server: &str,
        role_id: &str,
        options: Option<RecordGameRecordApiClientGetCharacterMasterOptions<'_>>,
    ) -> Result<Response<ApiResponseGenshinCharacterMasterData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/char_master");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("role_id", role_id);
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getCharacterTps")]
    pub async fn get_character_tps(
        &self,
        cookie: String,
        server: &str,
        role_id: &str,
        options: Option<RecordGameRecordApiClientGetCharacterTpsOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/tps");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("role_id", role_id);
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getDailyNote")]
    pub async fn get_daily_note(
        &self,
        cookie: String,
        server: &str,
        role_id: &str,
        options: Option<RecordGameRecordApiClientGetDailyNoteOptions<'_>>,
    ) -> Result<Response<ApiResponseGenshinDailyNoteData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/dailyNote");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("role_id", role_id);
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getExternalContent")]
    pub async fn get_external_content(
        &self,
        cookie: String,
        item_id: i64,
        item_type: i32,
        options: Option<RecordGameRecordApiClientGetExternalContentOptions<'_>>,
    ) -> Result<Response<ApiResponseGenshinExternalContentData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/external_content");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("item_id", item_id.to_string());
        query_builder.set_pair("item_type", item_type.to_string());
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getImaginariumTheater")]
    pub async fn get_imaginarium_theater(
        &self,
        cookie: String,
        server: &str,
        role_id: &str,
        options: Option<RecordGameRecordApiClientGetImaginariumTheaterOptions<'_>>,
    ) -> Result<Response<ApiResponseGenshinTheaterData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/role_combat");
        let mut query_builder = url.query_builder();
        if let Some(active) = options.active {
            query_builder.set_pair("active", active.to_string());
        }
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getIndex")]
    pub async fn get_index(
        &self,
        cookie: String,
        server: &str,
        role_id: &str,
        options: Option<RecordGameRecordApiClientGetIndexOptions<'_>>,
    ) -> Result<Response<ApiResponseGenshinRecordIndexData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/index");
        let mut query_builder = url.query_builder();
        if let Some(avatar_list_type) = options.avatar_list_type {
            query_builder.set_pair("avatar_list_type", avatar_list_type.to_string());
        }
        query_builder.set_pair("role_id", role_id);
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getRoleBasicInfo")]
    pub async fn get_role_basic_info(
        &self,
        cookie: String,
        role_id: &str,
        server: &str,
        options: Option<RecordGameRecordApiClientGetRoleBasicInfoOptions<'_>>,
    ) -> Result<Response<ApiResponseGenshinRoleBasicInfoData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/roleBasicInfo");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("role_id", role_id);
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getSpiralAbyss")]
    pub async fn get_spiral_abyss(
        &self,
        cookie: String,
        server: &str,
        role_id: &str,
        options: Option<RecordGameRecordApiClientGetSpiralAbyssOptions<'_>>,
    ) -> Result<Response<ApiResponseGenshinSpiralAbyssData>> {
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getStygianOnslaught")]
    pub async fn get_stygian_onslaught(
        &self,
        cookie: String,
        server: &str,
        role_id: &str,
        options: Option<RecordGameRecordApiClientGetStygianOnslaughtOptions<'_>>,
    ) -> Result<Response<ApiResponseGenshinStygianData>> {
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

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getStygianPopularity")]
    pub async fn get_stygian_popularity(
        &self,
        server: &str,
        role_id: i64,
        options: Option<RecordGameRecordApiClientGetStygianPopularityOptions<'_>>,
    ) -> Result<Response<ApiResponseGenshinStygianPopularityData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/hard_challenge/popularity");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("role_id", role_id.to_string());
        query_builder.set_pair("server", server);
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.getTool")]
    pub async fn get_tool(
        &self,
        cookie: String,
        options: Option<RecordGameRecordApiClientGetToolOptions<'_>>,
    ) -> Result<Response<ApiResponseGenshinToolData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/tool");
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
        request.insert_header("cookie", cookie);
        if let Some(ds) = options.ds.as_ref() {
            request.insert_header("ds", ds);
        }
        if let Some(challenge) = options.challenge.as_ref() {
            request.insert_header("x-rpc-challenge", challenge);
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
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Record.GameRecordApi.listCharacters")]
    pub async fn list_characters(
        &self,
        cookie: String,
        body: RequestContent<CharacterListRequest>,
        options: Option<RecordGameRecordApiClientListCharactersOptions<'_>>,
    ) -> Result<Response<ApiResponseCharacterList>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/game_record/app/genshin/api/character/list");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
        request.insert_header("cookie", cookie);
        if let Some(ds) = options.ds.as_ref() {
            request.insert_header("ds", ds);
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
}
