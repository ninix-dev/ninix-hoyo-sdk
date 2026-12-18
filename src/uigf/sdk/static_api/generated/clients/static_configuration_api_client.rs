// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    models::{ApiResponseSdkFeCnConfigData, ApiResponseSdkPorteData},
    sdk::static_api::generated::models::{
        StaticConfigurationApiClientGetCnPorteOptions,
        StaticConfigurationApiClientGetFeCnConfigOptions,
    },
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct StaticConfigurationApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl StaticConfigurationApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.SDK.Static.ConfigurationApi.getCnPorte")]
    pub async fn get_cn_porte(
        &self,
        app_id: &str,
        client_type: i32,
        options: Option<StaticConfigurationApiClientGetCnPorteOptions<'_>>,
    ) -> Result<Response<ApiResponseSdkPorteData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/combo/box/api/config/porte-cn/porte");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("app_id", app_id);
        query_builder.set_pair("client_type", client_type.to_string());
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
    #[tracing::function("UIGF.Mihoyo.SDK.Static.ConfigurationApi.getFeCnConfig")]
    pub async fn get_fe_cn_config(
        &self,
        type_param: &str,
        options: Option<StaticConfigurationApiClientGetFeCnConfigOptions<'_>>,
    ) -> Result<Response<ApiResponseSdkFeCnConfigData>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/combo/box/api/config/porte-fe-cn/config");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("type", type_param);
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
