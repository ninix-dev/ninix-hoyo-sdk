// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::uncategorized::ugc::generated::models::{
    UGCLevelApiClientGetCollectionTinyInfoOptions, UGCLevelApiClientGetIndexRedpointOptions,
};
use azure_core::{
    Bytes, Result,
    error::CheckSuccessOptions,
    http::{
        Method, NoFormat, Pipeline, PipelineSendOptions, Request, RequestContent, Response, Url,
        UrlExt,
    },
    tracing,
};

#[tracing::client]
pub struct UGCLevelApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl UGCLevelApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// 网关数据为内部结构不公开的 protobuf 字节流。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Uncategorized.UGC.LevelApi.getCollectionTinyInfo")]
    pub async fn get_collection_tiny_info(
        &self,
        body: RequestContent<Bytes, NoFormat>,
        options: Option<UGCLevelApiClientGetCollectionTinyInfoOptions<'_>>,
    ) -> Result<Response<Vec<u8>, NoFormat>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/ugc_gateway/v1/levels/collection/tiny_info");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/octet-stream");
        request.insert_header("content-type", "application/octet-stream");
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

    /// 使用官方指定的 protobuf 媒体类型。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Uncategorized.UGC.LevelApi.getIndexRedpoint")]
    pub async fn get_index_redpoint(
        &self,
        options: Option<UGCLevelApiClientGetIndexRedpointOptions<'_>>,
    ) -> Result<Response<Vec<u8>, NoFormat>> {
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        url.append_path("/ugc_gateway/v1/level_rec/index_redpoint");
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/octet-stream");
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
