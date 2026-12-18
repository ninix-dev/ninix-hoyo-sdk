use super::{Error, Grant, History, Log, Pager, Region, Request, cache, pager::MAX_RESPONSE};
use std::{path::Path, time::Duration};

/// 仅向预设的官方历史接口发送 GET 请求。建议在整个应用中复用客户端。
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
}

impl Client {
    pub fn new() -> Result<Self, Error> {
        let http = reqwest::Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .build()
            .map_err(|_| Error::Network)?;
        Ok(Self { http })
    }

    /// 对指定游戏进行一次只读查询。磁盘访问放在阻塞线程中。
    pub async fn from_install(
        &self,
        exe: &Path,
        history: History,
        region: Region,
    ) -> Result<Log, Error> {
        let grant = cache::read_async(exe, history, region).await?;
        self.sync(Pager::new(grant)).await
    }

    /// 用已有授权进行全量查询。需要增量同步或指定账号时使用 [`Self::sync`]。
    pub async fn history(&self, grant: Grant) -> Result<Log, Error> {
        self.sync(Pager::new(grant)).await
    }

    /// 依次查询所有卡池，不写入本地游戏库。丢弃返回的 `Future` 即可取消查询。
    pub async fn sync(&self, pager: Pager) -> Result<Log, Error> {
        self.sync_with_progress(pager, |_, _| ()).await
    }

    /// 回调参数依次是卡池和页码。短暂网络故障或限流最多重试两次。
    pub async fn sync_with_progress(
        &self,
        pager: Pager,
        progress: impl FnMut(u32, u32),
    ) -> Result<Log, Error> {
        drive(pager, progress, |request| self.fetch(request)).await
    }

    async fn fetch(&self, request: Request) -> Result<Vec<u8>, Error> {
        let mut response = self
            .http
            .get(request.url)
            .header(reqwest::header::ACCEPT, "application/json")
            .send()
            .await
            .map_err(|_| Error::Network)?;
        match response.status().as_u16() {
            200 => (),
            429 => return Err(Error::RateLimited),
            code => return Err(Error::Http(code)),
        }
        if response
            .content_length()
            .is_some_and(|n| n > MAX_RESPONSE as u64)
        {
            return Err(Error::Limit);
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| Error::Network)? {
            if body.len() + chunk.len() > MAX_RESPONSE {
                return Err(Error::Limit);
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }
}

async fn drive<F: Future<Output = Result<Vec<u8>, Error>>>(
    mut pager: Pager,
    mut progress: impl FnMut(u32, u32),
    mut fetch: impl FnMut(Request) -> F,
) -> Result<Log, Error> {
    while let Some(request) = pager.request() {
        let delay = pager.delay();
        if !delay.is_zero() {
            tokio::time::sleep(delay).await;
        }
        progress(request.pool, request.page);
        pager.accept_result(fetch(request).await)?;
    }
    pager.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::ready;

    fn pager() -> Pager {
        Pager::new(Grant::from_key("sample", History::Genshin, Region::China).unwrap())
    }

    #[tokio::test(start_paused = true)]
    async fn retries_then_completes_all_pools() {
        let _client = Client::new().unwrap();
        let mut pages = Vec::new();
        let mut attempt = 0;
        let log = drive(
            pager(),
            |pool, page| pages.push((pool, page)),
            |_| {
                attempt += 1;
                ready(match attempt {
                    1 => Err(Error::Network),
                    2 => Ok(br#"{"retcode":-110}"#.to_vec()),
                    _ => Ok(br#"{"retcode":0,"data":{"uid":"123","list":[]}}"#.to_vec()),
                })
            },
        )
        .await
        .unwrap();
        assert_eq!(
            pages,
            [
                (100, 1),
                (100, 1),
                (100, 1),
                (200, 1),
                (301, 1),
                (302, 1),
                (500, 1)
            ]
        );
        assert!(log.draws.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn bounded_retries_and_no_retry_on_expiry() {
        for (error, expected) in [
            (Error::RateLimited, 3),
            (Error::Expired, 1),
            (Error::Http(403), 1),
        ] {
            let mut calls = 0;
            let result = drive(pager(), |_, _| calls += 1, |_| ready(Err(error))).await;
            assert_eq!(result, Err(error));
            assert_eq!(calls, expected);
        }
    }
}
