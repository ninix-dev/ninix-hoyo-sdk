// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    launcher::sophon::global::generated::models::{
        GlobalSophonBuildApiClientGetBuildOptions, GlobalSophonBuildApiClientGetPatchBuildOptions,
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
pub struct GlobalSophonBuildApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl GlobalSophonBuildApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Launcher.Sophon.Global.BuildApi.getBuild")]
    pub async fn get_build(
        &self,
        branch: &str,
        package_id: &str,
        password: &str,
        options: Option<GlobalSophonBuildApiClientGetBuildOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/downloader/sophon_chunk/api/getBuild");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("branch", branch);
        query_builder.set_pair("package_id", package_id);
        query_builder.set_pair("password", password);
        if let Some(tag) = options.tag.as_ref() {
            query_builder.set_pair("tag", tag);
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
    #[tracing::function("UIGF.Mihoyo.Launcher.Sophon.Global.BuildApi.getPatchBuild")]
    pub async fn get_patch_build(
        &self,
        branch: &str,
        package_id: &str,
        password: &str,
        options: Option<GlobalSophonBuildApiClientGetPatchBuildOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/downloader/sophon_chunk/api/getPatchBuild");
        let mut query_builder = url.query_builder();
        query_builder.set_pair("branch", branch);
        query_builder.set_pair("package_id", package_id);
        query_builder.set_pair("password", password);
        if let Some(tag) = options.tag.as_ref() {
            query_builder.set_pair("tag", tag);
        }
        query_builder.build();
        let mut request = Request::new(url, Method::Post);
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
