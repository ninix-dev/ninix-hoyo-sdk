// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use crate::{
    commerce::{
        cn::generated::models::{
            CommerceShopApiClientCheckOrderOptions, CommerceShopApiClientCreateOrderOptions,
            CommerceShopApiClientFetchGoodsOptions,
            CommerceShopApiClientGetCurrencyAndCountryByIPOptions,
        },
        models::{CreateOrderRequest, ShopGoodsRequest},
    },
    models::{
        ApiResponseCurrencyAndCountry, ApiResponseJsonObject, ApiResponseOrderStatus,
        ApiResponseShopGoods,
    },
};
use azure_core::{
    Result,
    error::CheckSuccessOptions,
    http::{Method, Pipeline, PipelineSendOptions, Request, RequestContent, Response, Url, UrlExt},
    tracing,
};

#[tracing::client]
pub struct CommerceShopApiClient {
    pub(crate) endpoint: Url,
    pub(crate) pipeline: Pipeline,
}

impl CommerceShopApiClient {
    /// 返回此客户端使用的服务地址。
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Commerce.CN.ShopApi.checkOrder")]
    pub async fn check_order(
        &self,
        game_biz: &str,
        order_no: &str,
        game: &str,
        region: &str,
        uid: &str,
        options: Option<CommerceShopApiClientCheckOrderOptions<'_>>,
    ) -> Result<Response<ApiResponseOrderStatus>> {
        if game_biz.is_empty() {
            return Err(azure_core::Error::with_message(
                azure_core::error::ErrorKind::Other,
                "parameter game_biz cannot be empty",
            ));
        }
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        let mut path = String::from("/{gameBiz}/mdk/atropos/api/checkOrder");
        path = path.replace("{gameBiz}", game_biz);
        url.append_path(&path);
        let mut query_builder = url.query_builder();
        query_builder.set_pair("game", game);
        query_builder.set_pair("order_no", order_no);
        query_builder.set_pair("region", region);
        query_builder.set_pair("uid", uid);
        query_builder.build();
        let mut request = Request::new(url, Method::Get);
        request.insert_header("accept", "application/json");
        if let Some(cookie) = options.cookie.as_ref() {
            request.insert_header("cookie", cookie);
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

    /// 发送已由官方签名的订单请求。本 SDK 不生成支付签名。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Commerce.CN.ShopApi.createOrder")]
    pub async fn create_order(
        &self,
        game_biz: &str,
        cookie: String,
        device_id: String,
        body: RequestContent<CreateOrderRequest>,
        options: Option<CommerceShopApiClientCreateOrderOptions<'_>>,
    ) -> Result<Response<ApiResponseJsonObject>> {
        if game_biz.is_empty() {
            return Err(azure_core::Error::with_message(
                azure_core::error::ErrorKind::Other,
                "parameter game_biz cannot be empty",
            ));
        }
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        let mut path = String::from("/{gameBiz}/mdk/atropos/api/createOrder");
        path = path.replace("{gameBiz}", game_biz);
        url.append_path(&path);
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
        request.insert_header("cookie", cookie);
        request.insert_header("x-rpc-device_id", device_id);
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

    /// 返回当前已登录游戏账号可购买的商品列表。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Commerce.CN.ShopApi.fetchGoods")]
    pub async fn fetch_goods(
        &self,
        game_biz: &str,
        body: RequestContent<ShopGoodsRequest>,
        options: Option<CommerceShopApiClientFetchGoodsOptions<'_>>,
    ) -> Result<Response<ApiResponseShopGoods>> {
        if game_biz.is_empty() {
            return Err(azure_core::Error::with_message(
                azure_core::error::ErrorKind::Other,
                "parameter game_biz cannot be empty",
            ));
        }
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        let mut path = String::from("/{gameBiz}/mdk/shopwindow/shopwindow/fetchGoods");
        path = path.replace("{gameBiz}", game_biz);
        url.append_path(&path);
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        request.insert_header("content-type", "application/json");
        if let Some(cookie) = options.cookie.as_ref() {
            request.insert_header("cookie", cookie);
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

    /// 返回商店所用的货币及所在国家或地区。
    ///
    /// # 参数
    ///
    /// * `options` 为本次请求的可选参数。
    #[tracing::function("UIGF.Mihoyo.Commerce.CN.ShopApi.getCurrencyAndCountryByIp")]
    pub async fn get_currency_and_country_by_ip(
        &self,
        game_biz: &str,
        options: Option<CommerceShopApiClientGetCurrencyAndCountryByIPOptions<'_>>,
    ) -> Result<Response<ApiResponseCurrencyAndCountry>> {
        if game_biz.is_empty() {
            return Err(azure_core::Error::with_message(
                azure_core::error::ErrorKind::Other,
                "parameter game_biz cannot be empty",
            ));
        }
        let options = options.unwrap_or_default();
        let ctx = options.method_options.context.to_borrowed();
        let mut url = self.endpoint.clone();
        let mut path =
            String::from("/{gameBiz}/mdk/shopwindow/shopwindow/getCurrencyAndCountryByIp");
        path = path.replace("{gameBiz}", game_biz);
        url.append_path(&path);
        let mut request = Request::new(url, Method::Post);
        request.insert_header("accept", "application/json");
        if let Some(body) = options.body.clone() {
            request.insert_header("content-type", "application/json");
            request.set_body(body);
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
