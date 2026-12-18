// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::generated::models::{
    ApiResponseAuthTicketLoginData, ApiResponseQrLoginStatus, ApiResponseQrLoginTicket,
    ApiResponseTokenInfo, AuthTicketLoginRequest, MobileCaptchaLoginRequest,
    PassportQrLoginApiClientCreateOptions, PassportQrLoginApiClientGetStatusOptions,
    PassportQrLoginApiClientLoginByAuthTicketOptions,
    PassportQrLoginApiClientLoginByMobileCaptchaOptions, QrLoginCreateRequest,
    QrLoginStatusRequest,
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, RequestContent, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct PassportQrLoginApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl PassportQrLoginApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// 创建官方扫码登录票据。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Passport.QrLoginApi.create")]
    pub async fn create(
        &self,
        body: RequestContent<QrLoginCreateRequest>,
        options: Option<PassportQrLoginApiClientCreateOptions<'_>>,
    ) -> Result<Response<ApiResponseQrLoginTicket>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/account/ma-cn-passport/app/createQRLogin");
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

    /// 查询官方扫码登录票据。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Passport.QrLoginApi.getStatus")]
    pub async fn get_status(
        &self,
        body: RequestContent<QrLoginStatusRequest>,
        options: Option<PassportQrLoginApiClientGetStatusOptions<'_>>,
    ) -> Result<Response<ApiResponseQrLoginStatus>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/account/ma-cn-passport/app/queryQRLoginStatus");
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

    /// 使用官方授权票据换取对应的登录会话数据。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Passport.QrLoginApi.loginByAuthTicket")]
    pub async fn login_by_auth_ticket(
        &self,
        body: RequestContent<AuthTicketLoginRequest>,
        options: Option<PassportQrLoginApiClientLoginByAuthTicketOptions<'_>>,
    ) -> Result<Response<ApiResponseAuthTicketLoginData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/account/ma-cn-passport/app/loginByAuthTicket");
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

    /// 使用官方流程获取的手机验证码登录。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Passport.QrLoginApi.loginByMobileCaptcha")]
    pub async fn login_by_mobile_captcha(
        &self,
        body: RequestContent<MobileCaptchaLoginRequest>,
        options: Option<PassportQrLoginApiClientLoginByMobileCaptchaOptions<'_>>,
    ) -> Result<Response<ApiResponseTokenInfo>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/account/ma-cn-passport/app/loginByMobileCaptcha");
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
