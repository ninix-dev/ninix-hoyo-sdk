// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    game::{
        account::generated::models::{
            GameAccountBindingApiClientGenerateAuthKeyOptions,
            GameAccountBindingApiClientGetRolesOptions,
        },
        models::AuthKeyRequest,
    },
    models::{ApiResponseGameRoleList, ApiResponseJsonObject},
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, RequestContent, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct GameAccountBindingApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl GameAccountBindingApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// 为已授权的游戏角色生成抽卡查询所需的临时授权。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Account.BindingApi.generateAuthKey")]
    pub async fn generate_auth_key(
        &self,
        cookie: String,
        body: RequestContent<AuthKeyRequest>,
        options: Option<GameAccountBindingApiClientGenerateAuthKeyOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/binding/api/genAuthKey");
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

    /// 列出当前登录的社区账号所绑定的游戏角色。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Game.Account.BindingApi.getRoles")]
    pub async fn get_roles(
        &self,
        cookie: String,
        options: Option<GameAccountBindingApiClientGetRolesOptions<'_>>,
    ) -> Result<Response<ApiResponseGameRoleList>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/binding/api/getUserGameRolesByCookie");
        let mut query_builder = url.query_builder();
        if let Some(game_biz) = options.game_biz.as_ref() {
            query_builder.set_pair("game_biz", game_biz);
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
