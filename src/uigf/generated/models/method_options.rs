// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`PassportAccountTokenApiClient::get_cookie_account_info_by_s_token()`](crate::generated::clients::PassportAccountTokenApiClient::get_cookie_account_info_by_s_token()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportAccountTokenApiClientGetCookieAccountInfoBySTokenOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`PassportAccountTokenApiClient::get_l_token_by_stoken()`](crate::generated::clients::PassportAccountTokenApiClient::get_l_token_by_stoken()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportAccountTokenApiClientGetLTokenByStokenOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`PassportAuthTicketApiClient::create_by_game_biz()`](crate::generated::clients::PassportAuthTicketApiClient::create_by_game_biz()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportAuthTicketApiClientCreateByGameBizOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`PassportCaptchaApiClient::create()`](crate::generated::clients::PassportCaptchaApiClient::create()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportCaptchaApiClientCreateOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`PassportQrLoginApiClient::create()`](crate::generated::clients::PassportQrLoginApiClient::create()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportQrLoginApiClientCreateOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`PassportQrLoginApiClient::get_status()`](crate::generated::clients::PassportQrLoginApiClient::get_status()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportQrLoginApiClientGetStatusOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`PassportQrLoginApiClient::login_by_auth_ticket()`](crate::generated::clients::PassportQrLoginApiClient::login_by_auth_ticket()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportQrLoginApiClientLoginByAuthTicketOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`PassportQrLoginApiClient::login_by_mobile_captcha()`](crate::generated::clients::PassportQrLoginApiClient::login_by_mobile_captcha()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportQrLoginApiClientLoginByMobileCaptchaOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`PassportSessionApiClient::exchange()`](crate::generated::clients::PassportSessionApiClient::exchange()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportSessionApiClientExchangeOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`PassportSessionApiClient::get_token_by_game_token()`](crate::generated::clients::PassportSessionApiClient::get_token_by_game_token()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportSessionApiClientGetTokenByGameTokenOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`PassportWebSessionApiClient::verify_cookie_token()`](crate::generated::clients::PassportWebSessionApiClient::verify_cookie_token()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct PassportWebSessionApiClientVerifyCookieTokenOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
