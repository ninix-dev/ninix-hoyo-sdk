// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::generated::models::{
    ApiResponseTokenInfo, GameTokenRequest, PassportSessionApiClientExchangeOptions,
    PassportSessionApiClientGetTokenByGameTokenOptions, TokenExchangeRequest,
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, RequestContent, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct PassportSessionApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl PassportSessionApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// 将来源令牌换成指定类型的目标令牌。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Passport.SessionApi.exchange")]
    pub async fn exchange(
        &self,
        body: RequestContent<TokenExchangeRequest>,
        options: Option<PassportSessionApiClientExchangeOptions<'_>>,
    ) -> Result<Response<ApiResponseTokenInfo>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/account/ma-cn-session/app/exchange");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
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

    /// 使用游戏令牌换取 SToken 和会话数据。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Passport.SessionApi.getTokenByGameToken")]
    pub async fn get_token_by_game_token(
        &self,
        body: RequestContent<GameTokenRequest>,
        options: Option<PassportSessionApiClientGetTokenByGameTokenOptions<'_>>,
    ) -> Result<Response<ApiResponseTokenInfo>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/account/ma-cn-session/app/getTokenByGameToken");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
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
