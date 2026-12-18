// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::global::records::generated::models::{
        GlobalGameRecordsZenlessCultivationApiClientGetIconInfoOptions,
        GlobalGameRecordsZenlessCultivationApiClientGetItemsOptions,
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
pub struct GlobalGameRecordsZenlessCultivationApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl GlobalGameRecordsZenlessCultivationApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Global.Records.ZenlessCultivationApi.getIconInfo")]
    pub async fn get_icon_info(
        &self,
        cookie: String,
        uid: &str,
        region: &str,
        options: Option<GlobalGameRecordsZenlessCultivationApiClientGetIconInfoOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/event/nap_cultivate_tool/user/icon_info");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("region", region);
        query_builder.set_pair("uid", uid);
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
    #[tracing::function("UIGF.Mihoyo.Game.Global.Records.ZenlessCultivationApi.getItems")]
    pub async fn get_items(
        &self,
        cookie: String,
        uid: &str,
        region: &str,
        avatar_id: i32,
        options: Option<GlobalGameRecordsZenlessCultivationApiClientGetItemsOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/event/nap_cultivate_tool/user/item_list");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("avatar_id", avatar_id.to_string());
        query_builder.set_pair("region", region);
        query_builder.set_pair("uid", uid);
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
