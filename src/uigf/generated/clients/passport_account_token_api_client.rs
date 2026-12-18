// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::generated::models::{
    ApiResponseTokenInfo, PassportAccountTokenApiClientGetCookieAccountInfoBySTokenOptions,
    PassportAccountTokenApiClientGetLTokenByStokenOptions,
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct PassportAccountTokenApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl PassportAccountTokenApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// 返回已通过验证的 SToken Cookie 对应的账号信息。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Passport.AccountTokenApi.getCookieAccountInfoBySToken")]
    pub async fn get_cookie_account_info_by_s_token(
        &self,
        cookie: String,
        options: Option<PassportAccountTokenApiClientGetCookieAccountInfoBySTokenOptions<'_>>,
    ) -> Result<Response<ApiResponseTokenInfo>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/account/auth/api/getCookieAccountInfoBySToken");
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

    /// 使用 SToken Cookie 换取 LToken 数据。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Passport.AccountTokenApi.getLTokenBySToken")]
    pub async fn get_l_token_by_stoken(
        &self,
        cookie: String,
        options: Option<PassportAccountTokenApiClientGetLTokenByStokenOptions<'_>>,
    ) -> Result<Response<ApiResponseTokenInfo>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/account/auth/api/getLTokenBySToken");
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
