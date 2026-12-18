//! 从官方服务中心的临时链接查询货币和道具流水。只请求预设的 API 地址，
//! 不访问输入链接。请使用不会记录 URL 或跟随重定向的 [Transport]。
use crate::{Game, Transport};
use chrono::NaiveDateTime;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use url::Url;

/// 错误只保留可展示的信息和官方错误码，丢弃可能包含授权或账号信息的原文。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("请从当前游戏的服务中心复制完整的官方查询链接")]
    InvalidPage,
    #[error("查询链接的游戏或区服不匹配")]
    RegionMismatch,
    #[error("链接缺少临时授权，请重新复制完整的查询链接")]
    MissingAuthKey,
    #[error("当前游戏不支持该查询类别")]
    InvalidCategory,
    #[error("无法连接官方查询服务，请检查网络后重试")]
    Network,
    #[error("官方查询失败（{0}），请重试或重新输入链接")]
    Api(i64),
    #[error("无法识别官方查询结果，请稍后刷新")]
    InvalidResponse,
    #[error("查询结果与当前账号不匹配，请重新输入链接")]
    AccountMismatch,
}

type Result<T> = std::result::Result<T, Error>;

/// 官方查询每次请求的记录数。
pub const BATCH: usize = 20;

pub struct Category {
    pub name: &'static str,
    route: &'static str,
    filter: &'static str,
}

const fn category(name: &'static str, route: &'static str, filter: &'static str) -> Category {
    Category {
        name,
        route,
        filter,
    }
}

/// 该游戏支持的查询类别，索引用于 [Session::load]。
pub fn categories(game: Game) -> &'static [Category] {
    const GENSHIN: &[Category] = &[
        category("原石", "GetPrimogemLog", "&selfquery_type=1"),
        category("创世结晶", "GetCrystalLog", "&selfquery_type=1"),
        category("原粹树脂", "GetResinLog", "&selfquery_type=4"),
        category("事象凝核", "GetBeyondCrystalLog", "&selfquery_type=4"),
        category("绮刻之楔", "GetBeyondGachaCoin", "&selfquery_type=4"),
        category("圣遗物", "GetArtifactLog", "&selfquery_type=2"),
        category("武器", "GetWeaponLog", "&selfquery_type=4"),
    ];
    const RAIL: &[Category] = &[
        category("星琼", "Stellar/GetList", ""),
        category("古老梦华", "Dreams/GetList", ""),
        category("遗器", "Relic/GetList", ""),
        category("光锥", "Cone/GetList", ""),
        category("开拓力", "Power/GetList", ""),
    ];
    const ZENLESS: &[Category] = &[
        category("菲林", "Coin/GetList", "&coin_type=film"),
        category("菲林底片", "Coin/GetList", "&coin_type=monochrome_film"),
        category("礼包", "Coin/GetList", "&coin_type=purchase_gift"),
        category("电量", "Battery/GetList", ""),
        category("音擎", "Engine/GetList", ""),
        category("驱动盘", "Disk/GetList", ""),
    ];
    match game {
        Game::Genshin => GENSHIN,
        Game::StarRail => RAIL,
        Game::Zenless => ZENLESS,
    }
}

fn api_base(game: Game, global: bool) -> &'static str {
    match (game, global) {
        (Game::Genshin, false) => {
            "https://public-operation-hk4e.mihoyo.com/common/hk4e_self_help_query/User"
        }
        (Game::Genshin, true) => {
            "https://public-operation-hk4e-sg.hoyoverse.com/common/hk4e_self_help_query/User"
        }
        (Game::StarRail, false) => "https://api-takumi.mihoyo.com/common/hkrpg_self_help_inquiry",
        (Game::StarRail, true) => {
            "https://public-operation-hkrpg-sg.hoyoverse.com/common/hkrpg_self_help_inquiry"
        }
        (Game::Zenless, false) => {
            "https://public-operation-nap.mihoyo.com/common/nap_self_help_query"
        }
        (Game::Zenless, true) => {
            "https://public-operation-nap-sg.hoyoverse.com/common/nap_self_help_query"
        }
    }
}

fn user_route(game: Game) -> &'static str {
    if game == Game::Genshin {
        "GetUserInfo"
    } else {
        "UserInfo/GetUserInfo"
    }
}

pub(crate) fn is_endpoint(base: &str) -> bool {
    Game::ALL.into_iter().any(|game| {
        [false, true].into_iter().any(|global| {
            base.strip_prefix(api_base(game, global))
                .and_then(|s| s.strip_prefix('/'))
                .is_some_and(|path| {
                    path == user_route(game)
                        || categories(game)
                            .iter()
                            .any(|category| category.route == path)
                })
        })
    })
}

/// 会话包含临时授权，仅保存在内存中。为防止授权泄露，不实现 `Debug` 和 `Serialize`。
pub struct Session {
    pub server: &'static str,
    game: Game,
    api: &'static str,
    query: String,
}

impl Session {
    /// 校验官方页面、游戏、区服和临时授权，不发起请求。
    pub fn parse(game: Game, input: &str) -> Result<Self> {
        let input = input.trim();
        if input.len() > 32768 || input.chars().any(char::is_control) {
            return Err(Error::InvalidPage);
        }
        let url = Url::parse(input).map_err(|_| Error::InvalidPage)?;
        let path = match game {
            Game::Genshin => "/event/user-game-search/hk4e/index.html",
            Game::StarRail => "/hkrpg/event/self-help-query/index.html",
            Game::Zenless => "/static/nap-self-help-query-fe/index.html",
        };
        let prefix = game
            .biz()
            .strip_suffix("_cn")
            .ok_or(Error::RegionMismatch)?;
        let host = url.host_str().ok_or(Error::InvalidPage)?;
        let global = match host {
            "webstatic.mihoyo.com" => false,
            "cs.hoyoverse.com" => true,
            _ => return Err(Error::InvalidPage),
        };
        // 规范化 URL 可能掩盖用户信息、显式端口、反斜杠和相对路径，因此还要核对原始前缀。
        if !input.starts_with(&format!("https://{host}{path}?")) {
            return Err(Error::InvalidPage);
        }
        let mut server = None;
        let mut has_key = false;
        let mut params = Vec::new();
        for pair in url
            .query()
            .unwrap_or_default()
            .split('&')
            .filter(|p| !p.is_empty())
        {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            if key.is_empty()
                || !key
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
            {
                return Err(Error::InvalidPage);
            }
            match key {
                "game_biz" => {
                    if server.is_some() {
                        return Err(Error::InvalidPage);
                    }
                    server = Some(match (value.split_once('_'), global) {
                        (Some((g, "cn")), false) if g == prefix => "国服",
                        (Some((g, "bilibili")), false) if g == prefix => "B 服",
                        (Some((g, "global")), true) if g == prefix => "国际服",
                        _ => return Err(Error::RegionMismatch),
                    });
                }
                "authkey" => {
                    if has_key || value.is_empty() {
                        return Err(Error::InvalidPage);
                    }
                    has_key = true;
                }
                // 忽略网页自带的分类、日期和游标，使用本次选择的参数。
                "end_id" | "size" | "begin_time" | "end_time" | "selfquery_type" | "coin_type" => {
                    continue;
                }
                _ => (),
            }
            // 签名字段必须保留原始编码，以免混淆 + 和 %2B。
            params.push(pair);
        }
        if !has_key {
            return Err(Error::MissingAuthKey);
        }
        let api = api_base(game, global);
        Ok(Self {
            server: server.ok_or(Error::InvalidPage)?,
            game,
            api,
            query: params.join("&"),
        })
    }

    fn user_url(&self) -> String {
        let route = user_route(self.game);
        format!("{}/{route}?{}", self.api, self.query)
    }

    fn list_url(&self, category: &Category, end: u64) -> String {
        let dates = if self.game == Game::Genshin {
            ""
        } else {
            "&begin_time=&end_time="
        };
        format!(
            "{}/{}?{}{}&end_id={end}&size={BATCH}{dates}",
            self.api, category.route, self.query, category.filter
        )
    }

    /// 从官方接口获取当前会话的 UID，用于校验后续每页记录。
    pub fn uid(&self, transport: &dyn Transport) -> Result<u64> {
        #[derive(Deserialize)]
        struct User {
            uid: Value,
        }
        let user: User = get(transport, &self.user_url())?;
        id(&user.uid)
    }

    /// 查询 [categories] 中指定索引的一页。首次传 0，之后传 [next_cursor] 的返回值。
    pub fn load(
        &self,
        transport: &dyn Transport,
        uid: u64,
        category: usize,
        end: u64,
    ) -> Result<Vec<Entry>> {
        let category = categories(self.game)
            .get(category)
            .ok_or(Error::InvalidCategory)?;
        let page: List = get(transport, &self.list_url(category, end))?;
        page.entries(uid)
    }
}

/// 用未经过滤或去重的整页记录计算下一页游标。记录不足一页时返回 `None`。
pub fn next_cursor(batch: &[Entry]) -> Option<u64> {
    batch.last().filter(|_| batch.len() == BATCH).map(|e| e.id)
}

fn get<T: DeserializeOwned>(transport: &dyn Transport, url: &str) -> Result<T> {
    let bytes = transport.get(url, &[]).map_err(|_| Error::Network)?;
    decode(&bytes)
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    #[derive(Deserialize)]
    struct Response<T> {
        retcode: i64,
        data: Option<T>,
    }
    let reply: Response<T> = serde_json::from_slice(bytes).map_err(|_| Error::InvalidResponse)?;
    if reply.retcode != 0 {
        return Err(Error::Api(reply.retcode));
    }
    reply.data.ok_or(Error::InvalidResponse)
}

fn id(value: &Value) -> Result<u64> {
    value
        .as_u64()
        .or_else(|| value.as_str()?.parse().ok())
        .filter(|id| *id != 0)
        .ok_or(Error::InvalidResponse)
}

pub struct Entry {
    pub id: u64,
    pub time: NaiveDateTime,
    pub description: String,
    pub amount: Option<i64>,
}

#[derive(Deserialize)]
struct List {
    // 列表为 null 表示没有记录。缺少列表字段则说明响应异常，不能据此清空已有记录。
    #[serde(deserialize_with = "Option::deserialize")]
    list: Option<Vec<Record>>,
}

// 只提取流水字段，忽略 IP、昵称和远程图标等无关信息。
#[derive(Deserialize)]
struct Record {
    id: Value,
    uid: Option<Value>,
    datetime: Option<String>,
    time: Option<String>,
    add_num: Option<Value>,
    reason: Option<String>,
    action: Option<String>,
    action_name: Option<String>,
    name: Option<String>,
    item_name: Option<String>,
    equipment_name: Option<String>,
    relic_name: Option<String>,
    equip_name: Option<String>,
    weapon_name: Option<String>,
}

impl List {
    fn entries(self, uid: u64) -> Result<Vec<Entry>> {
        let rows = self.list.unwrap_or_default();
        if rows.len() > BATCH {
            return Err(Error::InvalidResponse);
        }
        rows.into_iter()
            .map(|r| {
                if let Some(user) = r.uid
                    && id(&user)? != uid
                {
                    return Err(Error::AccountMismatch);
                }
                let time = [r.datetime, r.time]
                    .into_iter()
                    .flatten()
                    .find_map(|s| {
                        NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M:%S%.f")
                            .ok()
                            .or_else(|| s.parse().ok())
                    })
                    .ok_or(Error::InvalidResponse)?;
                let amount = r
                    .add_num
                    .map(|v| {
                        v.as_i64()
                            .or_else(|| v.as_str()?.parse().ok())
                            .ok_or(Error::InvalidResponse)
                    })
                    .transpose()?;
                let mut parts = Vec::new();
                for part in [
                    r.reason,
                    r.action,
                    r.action_name,
                    r.name,
                    r.item_name,
                    r.equipment_name,
                    r.relic_name,
                    r.equip_name,
                    r.weapon_name,
                ]
                .into_iter()
                .flatten()
                {
                    let part = part
                        .trim()
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(120)
                        .collect::<String>();
                    if !part.is_empty() && !parts.contains(&part) {
                        parts.push(part);
                    }
                }
                Ok(Entry {
                    id: id(&r.id)?,
                    time,
                    description: parts.join(" · "),
                    amount,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const PAGE: &str = "https://webstatic.mihoyo.com/event/user-game-search/hk4e/index.html";

    #[test]
    fn loads_validated_pages_through_the_supplied_transport() {
        struct OfficialMock;

        impl Transport for OfficialMock {
            fn get(&self, url: &str, headers: &[(&str, &str)]) -> std::io::Result<Vec<u8>> {
                assert!(headers.is_empty());
                let base =
                    "https://public-operation-hk4e.mihoyo.com/common/hk4e_self_help_query/User";
                let query = "game_biz=hk4e_cn&authkey=synthetic";
                if url == format!("{base}/GetUserInfo?{query}") {
                    return Ok(br#"{"retcode":0,"data":{"uid":"123"}}"#.to_vec());
                }
                let prefix = format!("{base}/GetResinLog?{query}&selfquery_type=4&end_id=");
                let count = match url.strip_prefix(&prefix).unwrap() {
                    "0&size=20" => BATCH,
                    "81&size=20" => 0,
                    "82&size=20" => BATCH + 1,
                    _ => return Err(std::io::Error::other(url.to_owned())),
                };
                let rows: Vec<_> = (0..count)
                    .map(|i| json!({"id": 100 - i, "uid": 123, "time": "2026-01-01 12:00:00"}))
                    .collect();
                Ok(json!({"retcode": 0, "data": {"list": rows}})
                    .to_string()
                    .into_bytes())
            }
        }

        let link = format!("{PAGE}?game_biz=hk4e_cn&authkey=synthetic&begin_time=x&end_time=y");
        let session = Session::parse(Game::Genshin, &link).unwrap();
        let uid = session.uid(&OfficialMock).unwrap();
        assert_eq!(uid, 123);
        let first = session.load(&OfficialMock, uid, 2, 0).unwrap();
        assert_eq!(next_cursor(&first), Some(81));
        let last = session.load(&OfficialMock, uid, 2, 81).unwrap();
        assert_eq!(next_cursor(&last), None);
        assert_eq!(
            session.load(&OfficialMock, uid, 2, 82).err(),
            Some(Error::InvalidResponse)
        );
        assert_eq!(
            session.load(&OfficialMock, uid, usize::MAX, 0).err(),
            Some(Error::InvalidCategory)
        );
        let error = session.load(&OfficialMock, uid, 2, 1).err().unwrap();
        assert_eq!(error, Error::Network);
        assert!(!format!("{error:?} {error}").contains("synthetic"));
    }

    #[test]
    fn rejects_untrusted_or_mismatched_inputs_without_echoing_secrets() {
        let valid = format!("{PAGE}?game_biz=hk4e_cn&authkey=synthetic");
        for input in [
            valid.replace("https:", "http:"),
            valid.replace(".com/", ".com.invalid/"),
            valid.replace(".com/", ".com:443/"),
            valid.replace("webstatic", "name@webstatic"),
            valid.replace(".com/", ".com@invalid.test/"),
            valid.replace("/event/", "/tmp/../event/"),
            valid.replace("index.html", "index.html.extra"),
            valid.replace("hk4e_cn", "hk4e_global"),
            valid.replace("hk4e_cn", "hkrpg_cn"),
            valid.replace("hk4e_cn", "unknown"),
            valid.replace("&authkey", "#&authkey"),
            valid.replace("authkey=synthetic", "authkey="),
            format!("{valid}&game_biz=hk4e_cn"),
            format!("{valid}&authkey=second"),
            format!("{valid}&%67ame_biz=nap_cn"),
            format!("{valid}\r\nExtra:"),
        ] {
            let error = Session::parse(Game::Genshin, &input)
                .err()
                .expect("unsafe link accepted");
            assert!(!error.to_string().contains("synthetic"));
        }
        assert!(Session::parse(Game::Zenless, &valid).is_err());
    }

    #[test]
    fn only_fixed_api_routes_receive_the_original_signed_query() {
        for (game, path, biz, local, global, route) in [
            (
                Game::Genshin,
                "event/user-game-search/hk4e",
                "hk4e",
                "public-operation-hk4e.mihoyo.com",
                "public-operation-hk4e-sg.hoyoverse.com",
                "/User/GetPrimogemLog",
            ),
            (
                Game::StarRail,
                "hkrpg/event/self-help-query",
                "hkrpg",
                "api-takumi.mihoyo.com",
                "public-operation-hkrpg-sg.hoyoverse.com",
                "/Stellar/GetList",
            ),
            (
                Game::Zenless,
                "static/nap-self-help-query-fe",
                "nap",
                "public-operation-nap.mihoyo.com",
                "public-operation-nap-sg.hoyoverse.com",
                "/Coin/GetList",
            ),
        ] {
            for (server, origin, api) in [
                ("cn", "webstatic.mihoyo.com", local),
                ("bilibili", "webstatic.mihoyo.com", local),
                ("global", "cs.hoyoverse.com", global),
            ] {
                let url = format!(
                    "https://{origin}/{path}/index.html?game_biz={biz}_{server}&authkey=a%2Bb+%3D&size=99&end_id=77&selfquery_type=8&coin_type=bad#/ignored"
                );
                let session = Session::parse(game, &url).unwrap();
                let user = session.user_url();
                assert!(user.starts_with(&format!("https://{api}/common/")));
                assert!(user.contains("/GetUserInfo?"));
                assert!(crate::checked_get(&user, &[]).is_some());
                for category in categories(game) {
                    let path = session.list_url(category, 25);
                    assert!(crate::checked_get(&path, &[]).is_some());
                    assert!(crate::checked_get(&path, &[("Cookie", "blocked")]).is_none());
                }
                let list = session.list_url(&categories(game)[0], 25);
                assert!(list.contains(route) && list.contains("authkey=a%2Bb+%3D"));
                assert!(list.contains("&end_id=25&size=20"));
                assert!(
                    !list.contains("ignored")
                        && !list.contains("size=99")
                        && !list.contains("end_id=77")
                );
                assert_eq!(list.contains("&coin_type=film"), game == Game::Zenless);
                assert_eq!(list.contains("&selfquery_type=1"), game == Game::Genshin);
                assert_eq!(
                    list.contains("&begin_time=&end_time="),
                    game != Game::Genshin
                );
            }
        }
    }

    #[test]
    fn normalizes_item_formats_and_ignores_private_fields() {
        let result = json!({ "retcode": 0, "data": {"list": [
            { "id": "9007199254740993", "datetime": "2026-01-01 10:45:00", "uid": "123", "reason": "消耗", "add_num": "-160" },
            { "id": 9, "time": "2026-01-01 09:30:00", "uid": 123, "action": "合成", "relic_name": "遗器", "equipment_name": "", "add_num": 1 },
            { "id": 8, "datetime": "2026-01-01 08:00:00", "item_name": "礼包", "client_ip": "private", "nickname": "private" }
        ] }});
        let rows = decode::<List>(&serde_json::to_vec(&result).unwrap())
            .unwrap()
            .entries(123)
            .unwrap();
        assert_eq!(rows[0].id, 9_007_199_254_740_993);
        assert_eq!(rows[0].amount, Some(-160));
        assert_eq!(rows[1].description, "合成 · 遗器");
        assert_eq!(rows[1].amount, Some(1));
        assert_eq!(rows[2].description, "礼包");
        assert_eq!(rows[2].amount, None);
        assert!(
            decode::<List>(&serde_json::to_vec(&result).unwrap())
                .unwrap()
                .entries(456)
                .is_err()
        );
    }

    #[test]
    fn distinguishes_empty_lists_from_errors_without_echoing_server_text() {
        assert!(
            decode::<List>(br#"{"retcode":0,"data":{"list":null}}"#)
                .unwrap()
                .entries(1)
                .unwrap()
                .is_empty()
        );
        for input in [
            r#"{"retcode":-101,"message":"synthetic","data":null}"#,
            r#"{"retcode":0,"data":{}}"#,
            r#"{"retcode":0,"data":{"list":"synthetic"}}"#,
            "synthetic",
        ] {
            let error = decode::<List>(input.as_bytes())
                .err()
                .expect("malformed response accepted");
            assert!(!error.to_string().contains("synthetic"));
        }
    }
}
