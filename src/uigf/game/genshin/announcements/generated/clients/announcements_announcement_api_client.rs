// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::genshin::announcements::generated::models::{
        AnnouncementsAnnouncementApiClientGetAlertOptions,
        AnnouncementsAnnouncementApiClientGetAlertPictureOptions,
        AnnouncementsAnnouncementApiClientListOptions,
    },
    models::{
        ApiResponseAnnouncementAlertData, ApiResponseAnnouncementListData,
        ApiResponseAnnouncementPictureData, ListRequestPlatform,
    },
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct AnnouncementsAnnouncementApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl AnnouncementsAnnouncementApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[allow(clippy::too_many_arguments)]
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Announcements.AnnouncementApi.getAlert")]
    pub async fn get_alert(
        &self,
        game: &str,
        game_biz: &str,
        lang: &str,
        bundle_id: &str,
        platform: ListRequestPlatform,
        region: &str,
        options: Option<AnnouncementsAnnouncementApiClientGetAlertOptions<'_>>,
    ) -> Result<Response<ApiResponseAnnouncementAlertData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/common/hk4e_cn/announcement/api/getAlertAnn");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("bundle_id", bundle_id);
        if let Some(channel_id) = options.channel_id {
            query_builder.set_pair("channel_id", channel_id.to_string());
        }
        query_builder.set_pair("game", game);
        query_builder.set_pair("game_biz", game_biz);
        query_builder.set_pair("lang", lang);
        if let Some(level) = options.level {
            query_builder.set_pair("level", level.to_string());
        }
        query_builder.set_pair("platform", platform.as_ref());
        query_builder.set_pair("region", region);
        if let Some(uid) = options.uid.as_ref() {
            query_builder.set_pair("uid", uid);
        }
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
    #[allow(clippy::too_many_arguments)]
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Announcements.AnnouncementApi.getAlertPicture")]
    pub async fn get_alert_picture(
        &self,
        game: &str,
        game_biz: &str,
        lang: &str,
        bundle_id: &str,
        platform: ListRequestPlatform,
        region: &str,
        options: Option<AnnouncementsAnnouncementApiClientGetAlertPictureOptions<'_>>,
    ) -> Result<Response<ApiResponseAnnouncementPictureData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/common/hk4e_cn/announcement/api/getAlertPic");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("bundle_id", bundle_id);
        if let Some(channel_id) = options.channel_id {
            query_builder.set_pair("channel_id", channel_id.to_string());
        }
        query_builder.set_pair("game", game);
        query_builder.set_pair("game_biz", game_biz);
        query_builder.set_pair("lang", lang);
        if let Some(level) = options.level {
            query_builder.set_pair("level", level.to_string());
        }
        query_builder.set_pair("platform", platform.as_ref());
        query_builder.set_pair("region", region);
        if let Some(uid) = options.uid.as_ref() {
            query_builder.set_pair("uid", uid);
        }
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
    #[allow(clippy::too_many_arguments)]
    #[tracing::function("UIGF.Mihoyo.Game.Genshin.Announcements.AnnouncementApi.list")]
    pub async fn list(
        &self,
        game: &str,
        game_biz: &str,
        lang: &str,
        bundle_id: &str,
        platform: ListRequestPlatform,
        region: &str,
        options: Option<AnnouncementsAnnouncementApiClientListOptions<'_>>,
    ) -> Result<Response<ApiResponseAnnouncementListData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/common/hk4e_cn/announcement/api/getAnnList");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("bundle_id", bundle_id);
        if let Some(channel_id) = options.channel_id {
            query_builder.set_pair("channel_id", channel_id.to_string());
        }
        query_builder.set_pair("game", game);
        query_builder.set_pair("game_biz", game_biz);
        query_builder.set_pair("lang", lang);
        if let Some(level) = options.level {
            query_builder.set_pair("level", level.to_string());
        }
        query_builder.set_pair("platform", platform.as_ref());
        query_builder.set_pair("region", region);
        if let Some(uid) = options.uid.as_ref() {
            query_builder.set_pair("uid", uid);
        }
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
