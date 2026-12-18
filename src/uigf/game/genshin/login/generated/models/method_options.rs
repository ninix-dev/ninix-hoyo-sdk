// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::{fmt::SafeDebug, http::ClientMethodOptions};

/// 调用 [`LoginGranterApiClient::login()`](crate::game::genshin::login::generated::clients::LoginGranterApiClient::login()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct LoginGranterApiClientLoginOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,

    pub rpc_app_id: Option<String>,

    pub rpc_app_version: Option<String>,

    pub rpc_channel_id: Option<String>,

    pub rpc_channel_version: Option<String>,

    pub rpc_client_type: Option<String>,

    pub rpc_combo_version: Option<String>,

    pub rpc_device_fingerprint: Option<String>,

    pub rpc_device_id: Option<String>,

    pub rpc_device_model: Option<String>,

    pub rpc_device_name: Option<String>,

    pub rpc_game_biz: Option<String>,

    pub rpc_goods_third_party: Option<String>,

    pub rpc_language: Option<String>,

    pub rpc_mdk_version: Option<String>,

    pub rpc_payment_version: Option<String>,

    pub rpc_sdk_version: Option<String>,

    pub rpc_sub_channel_id: Option<String>,

    pub rpc_system_version: Option<String>,
}

/// 调用 [`LoginPandaQrApiClient::create()`](crate::game::genshin::login::generated::clients::LoginPandaQrApiClient::create()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct LoginPandaQrApiClientCreateOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}

/// 调用 [`LoginPandaQrApiClient::get_status()`](crate::game::genshin::login::generated::clients::LoginPandaQrApiClient::get_status()) 时使用的选项。
#[derive(Clone, Default, SafeDebug)]
pub struct LoginPandaQrApiClientGetStatusOptions<'a> {
    /// 设置本次调用的可选参数。
    pub method_options: ClientMethodOptions<'a>,
}
