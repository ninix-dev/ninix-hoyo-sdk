// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    community::generated::models::CommunityUserApiClientGetFullInfoOptions,
    models::ApiResponseCommunityUser,
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct CommunityUserApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl CommunityUserApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// 获取登录后的米游社用户资料或公开资料。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Community.UserApi.getFullInfo")]
    pub async fn get_full_info(
        &self,
        gids: &str,
        options: Option<CommunityUserApiClientGetFullInfoOptions<'_>>,
    ) -> Result<Response<ApiResponseCommunityUser>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/user/wapi/getUserFullInfo");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("gids", gids);
        if let Some(uid) = options.uid.as_ref() {
            query_builder.set_pair("uid", uid);
        }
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
}
