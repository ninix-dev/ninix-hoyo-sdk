use super::{Error, Grant, History, Region, Request};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashSet, time::Duration};

pub(super) const MAX_RESPONSE: usize = 8 * 1024 * 1024;
const MAX_DRAWS: usize = 100_000;
const MAX_TOTAL_BYTES: usize = 128 * 1024 * 1024;

/// 按历史类型、发行区和 UID 区分账号。即使 UID 相同，不同游戏和发行区的记录也分开统计。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Account {
    pub history: History,
    pub region: Region,
    pub uid: u64,
}

/// 单条抽卡记录。`pool` 表示本次查询的卡池，`raw_pool` 保留接口返回的原始卡池类型。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draw {
    pub id: u64,
    pub pool: u32,
    pub raw_pool: u32,
    pub time: String,
    pub name: String,
    pub item_id: Option<String>,
    pub rank: Option<u8>,
    pub item_type: Option<String>,
    pub gacha_id: Option<String>,
    pub lang: Option<String>,
    /// 历史条目的完整字段，保留游戏特有的 `is_up`、`schedule_id` 等数据。
    pub raw: Value,
}

/// 完整查询的结果。增量模式只返回尚未在本地出现的记录。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Log {
    pub account: Account,
    pub draws: Vec<Draw>,
    pub timezone: Option<i32>,
}

/// 每个分页器对应一次同步，完成前不对调用方暴露部分数据。
pub struct Pager {
    grant: Grant,
    pool: usize,
    page: u32,
    cursor: u64,
    expected: Option<u64>,
    confirmed: Option<u64>,
    timezone: Option<i32>,
    known: HashSet<(u64, u32, u64)>,
    retries: u8,
    received_bytes: usize,
    draws: Vec<Draw>,
}

fn number(value: &Value) -> Result<u64, Error> {
    value
        .as_u64()
        .or_else(|| value.as_str()?.parse().ok())
        .ok_or(Error::InvalidResponse)
}

fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(v) => Some(v.clone()),
        Value::Number(v) => Some(v.to_string()),
        _ => None,
    }
}

fn valid_time(value: &str) -> bool {
    const FMT: &str = "%Y-%m-%d %H:%M:%S";
    value.len() == 19
        && !value.starts_with("0000")
        && !value.ends_with(":60")
        && chrono::NaiveDateTime::parse_from_str(value, FMT)
            .is_ok_and(|date| date.format(FMT).to_string() == value)
}

fn draw(row: &Value, pool: u32, history: History) -> Result<Draw, Error> {
    let id = number(&row["id"])?;
    let time = row["time"]
        .as_str()
        .filter(|s| valid_time(s))
        .ok_or(Error::InvalidResponse)?;
    if id == 0 {
        return Err(Error::InvalidResponse);
    }
    let raw_pool = row
        .get("op_gacha_type")
        .or_else(|| row.get("gacha_type"))
        .map(number)
        .transpose()?
        .unwrap_or(pool.into())
        .try_into()
        .map_err(|_| Error::InvalidResponse)?;
    let rank = text(&row["rank_type"])
        .filter(|s| !s.is_empty())
        .map(|s| match (history, s.as_str()) {
            (History::Zenless, "S" | "s") => Ok(4),
            (History::Zenless, "A" | "a") => Ok(3),
            (History::Zenless, "B" | "b") => Ok(2),
            _ => s.parse::<u8>().map_err(|_| Error::InvalidResponse),
        })
        .transpose()?;
    Ok(Draw {
        id,
        pool,
        raw_pool,
        time: time.to_owned(),
        name: text(&row["name"])
            .or_else(|| text(&row["item_name"]))
            .unwrap_or_default(),
        item_id: text(&row["item_id"]),
        rank,
        item_type: text(&row["item_type"]),
        gacha_id: text(&row["gacha_id"]).or_else(|| text(&row["schedule_id"])),
        lang: text(&row["lang"]),
        raw: row.clone(),
    })
}

impl Pager {
    /// 新账号由官方响应确认 UID。若历史页上有 UID，响应必须与它一致。
    pub fn new(grant: Grant) -> Self {
        Self {
            expected: grant.uid,
            grant,
            pool: 0,
            page: 1,
            cursor: 0,
            confirmed: None,
            timezone: None,
            known: HashSet::new(),
            retries: 0,
            received_bytes: 0,
            draws: Vec::new(),
        }
    }

    /// 绑定已有账号，按查询卡池与记录 ID 去重。传空迭代器即可在固定账号下全量同步。
    pub fn incremental(
        grant: Grant,
        account: Account,
        known: impl IntoIterator<Item = (u32, u64)>,
    ) -> Result<Self, Error> {
        if grant.uid.is_some_and(|u| u != account.uid) {
            return Err(Error::AccountMismatch);
        }
        let mut pager = Self::new(grant);
        pager.expected = Some(account.uid);
        pager.remember(account, known)?;
        Ok(pager)
    }

    /// 登记候选角色的已有记录。若授权未绑定角色，收到响应后再根据 UID 判断何时停止翻页。
    pub fn remember(
        &mut self,
        account: Account,
        known: impl IntoIterator<Item = (u32, u64)>,
    ) -> Result<(), Error> {
        if self.grant.history() != account.history
            || self.grant.region() != account.region
            || account.uid == 0
        {
            return Err(Error::AccountMismatch);
        }
        if self.expected.is_none_or(|uid| uid == account.uid) {
            self.known.extend(known.into_iter().map(|(pool, id)| {
                let pool = match (account.history, pool) {
                    (History::Genshin, 400) => 301,
                    (History::Beyond, 20011 | 20012 | 20021 | 20022) => 2000,
                    _ => pool,
                };
                (account.uid, pool, id)
            }));
        }
        Ok(())
    }

    pub fn grant(&self) -> &Grant {
        &self.grant
    }

    /// 返回当前池的序号（从 1 开始）、卡池总数和页码。
    pub fn progress(&self) -> Option<(usize, usize, u32)> {
        let total = self.grant.history().pools().len();
        (self.pool < total).then_some((self.pool + 1, total, self.page))
    }

    pub fn retries(&self) -> u8 {
        self.retries
    }

    /// 使用宿主同步传输处理当前一页。调用前由宿主按 [`Self::delay`] 等待并检查取消状态。
    pub fn fetch_next(&mut self, transport: &impl crate::Transport) -> Result<bool, Error> {
        let response = self.request().ok_or(Error::Complete)?.send(transport);
        self.accept_result(response)
    }

    /// 返回发送下一次请求前应等待的时间。宿主可在等待期间取消同步。
    pub fn delay(&self) -> Duration {
        match self.retries {
            0 if self.pool == 0 && self.page == 1 => Duration::ZERO,
            0 => Duration::from_millis(250),
            n => Duration::from_secs(1 << n),
        }
    }

    /// 接收传输结果。遇到网络错误、限流或 HTTP 502 至 504 时，保留当前游标，最多重试两次。
    pub fn accept_result(&mut self, result: Result<Vec<u8>, Error>) -> Result<bool, Error> {
        match result.and_then(|bytes| self.accept(&bytes)) {
            Err(Error::Network | Error::RateLimited | Error::Http(502..=504))
                if self.retries < 2 =>
            {
                self.retries += 1;
                Ok(false)
            }
            result => result,
        }
    }

    /// 生成待请求的当前页。在成功接收本页前重复调用返回相同请求。
    pub fn request(&self) -> Option<Request> {
        let pool = *self.grant.history().pools().get(self.pool)?;
        Some(self.grant.request(pool, self.page, self.cursor))
    }

    /// 校验并接收一页 JSON。返回 `true` 表示全部卡池已完成。失败时保持上一页状态。
    pub fn accept(&mut self, body: &[u8]) -> Result<bool, Error> {
        let history = self.grant.history();
        let pool = *history.pools().get(self.pool).ok_or(Error::Complete)?;
        if body.len() > MAX_RESPONSE || self.received_bytes + body.len() > MAX_TOTAL_BYTES {
            return Err(Error::Limit);
        }
        let json: Value = serde_json::from_slice(body).map_err(|_| Error::InvalidResponse)?;
        let code = &json["retcode"];
        match code
            .as_i64()
            .or_else(|| code.as_str()?.parse().ok())
            .ok_or(Error::InvalidResponse)?
        {
            0 => (),
            -101 | -100 | -1 => return Err(Error::Expired),
            -110 | 429 => return Err(Error::RateLimited),
            n => return Err(Error::Api(n)),
        }
        let data = &json["data"];
        let rows = data["list"].as_array().ok_or(Error::InvalidResponse)?;
        if rows.len() > history.page_size() {
            return Err(Error::InvalidResponse);
        }
        let mut timezone = self.timezone;
        if let Some(raw) = data
            .get("region_time_zone")
            .or_else(|| data.get("timezone"))
            .filter(|t| !t.is_null())
        {
            let offset = text(raw)
                .and_then(|s| s.parse::<i32>().ok())
                .filter(|t| (-12..=14).contains(t))
                .ok_or(Error::InvalidResponse)?;
            if timezone.is_some_and(|t| t != offset) {
                return Err(Error::InvalidResponse);
            }
            timezone = Some(offset);
        }
        let mut uid = self.confirmed;
        let page_uid = data.get("uid").filter(|v| !v.is_null());
        for raw in page_uid
            .into_iter()
            .chain(rows.iter().map(|row| &row["uid"]))
        {
            let id = number(raw)?;
            if id == 0 || self.expected.is_some_and(|u| u != id) || uid.is_some_and(|u| u != id) {
                return Err(Error::AccountMismatch);
            }
            uid = Some(id);
        }
        let mut page = Vec::with_capacity(rows.len());
        let mut cursor = self.cursor;
        let mut overlap = false;
        for row in rows {
            let item = draw(row, pool, history)?;
            if cursor != 0 && item.id >= cursor {
                return Err(Error::InvalidCursor);
            }
            cursor = item.id;
            if self
                .known
                .contains(&(uid.ok_or(Error::InvalidResponse)?, pool, item.id))
            {
                overlap = true;
            } else {
                page.push(item);
            }
        }
        if self.draws.len() + page.len() > MAX_DRAWS {
            return Err(Error::Limit);
        }
        self.confirmed = uid;
        self.retries = 0;
        self.timezone = timezone;
        self.received_bytes += body.len();
        self.draws.extend(page);
        if rows.len() == history.page_size() && !overlap {
            self.cursor = cursor;
            self.page += 1;
        } else {
            self.pool += 1;
            self.cursor = 0;
            self.page = 1;
        }
        Ok(self.pool == history.pools().len())
    }

    /// 所有卡池成功后返回记录。空响应且官方未确认 UID 时返回 `Error::Empty`。
    pub fn finish(self) -> Result<Log, Error> {
        if self.pool != self.grant.history().pools().len() {
            return Err(Error::Incomplete);
        }
        let account = Account {
            history: self.grant.history(),
            region: self.grant.region(),
            uid: self.confirmed.ok_or(Error::Empty)?,
        };
        Ok(Log {
            account,
            draws: self.draws,
            timezone: self.timezone,
        })
    }
}
