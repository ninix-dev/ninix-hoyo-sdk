use ninix_hoyo_sdk::gacha::{Account, Error, Grant, History, Pager, Region};
use serde_json::{Value, json};
use url::Url;

fn page(list: Vec<Value>) -> Vec<u8> {
    serde_json::to_vec(&json!({"retcode":0,"data":{"region_time_zone":"8","list":list}})).unwrap()
}

fn row(id: u64) -> Value {
    json!({"id":id.to_string(),"uid":"42","time":"2026-01-01 12:00:00","item_id":123,"name":"模拟物品","rank_type":"4"})
}

fn grant(history: History) -> Grant {
    Grant::from_key("test+/=", history, Region::Global).unwrap()
}

#[test]
fn supports_all_pools_and_regions() {
    for (history, game, size, pools) in [
        (History::Genshin, "hk4e", 20, &[100, 200, 301, 302, 500][..]),
        (History::Beyond, "hk4e", 5, &[1000, 2000][..]),
        (History::StarRail, "hkrpg", 20, &[1, 2, 11, 12, 21, 22][..]),
        (History::Zenless, "nap", 20, &[1, 2, 3, 5, 102, 103][..]),
    ] {
        for (region, domain) in [
            (Region::China, ".mihoyo.com"),
            (Region::Global, "-sg.hoyoverse.com"),
        ] {
            let mut pager = Pager::new(Grant::from_key("test+/=", history, region).unwrap());
            for &pool in pools {
                let req = pager.request().unwrap();
                assert_eq!((req.pool, req.page), (pool, 1));
                assert!(ninix_hoyo_sdk::checked_get(req.expose_url(), &[]).is_some());
                assert!(
                    ninix_hoyo_sdk::checked_get(req.expose_url(), &[("Cookie", "test=only")])
                        .is_none()
                );
                let url = Url::parse(req.expose_url()).unwrap();
                assert_eq!(url.scheme(), "https");
                assert_eq!(
                    url.host_str().unwrap(),
                    format!("public-operation-{game}{domain}")
                );
                let path = match (history, pool) {
                    (History::StarRail, 21 | 22) => "/common/hkrpg_gacha_record/api/getLdGachaLog",
                    (History::StarRail, _) => "/common/hkrpg_gacha_record/api/getGachaLog",
                    (History::Beyond, _) => "/gacha_info/api/getBeyondGachaLog",
                    (History::Genshin, _) => "/gacha_info/api/getGachaLog",
                    (History::Zenless, _) => "/common/gacha_record/api/getGachaLog",
                };
                assert_eq!(url.path(), path);
                let params: std::collections::HashMap<_, _> = url.query_pairs().collect();
                let key = if history == History::Zenless {
                    "real_gacha_type"
                } else {
                    "gacha_type"
                };
                assert_eq!(params[key], pool.to_string());
                assert_eq!(params["size"], size.to_string());
                assert_eq!(params["authkey"], "test+/=");
                let mut item = row(10);
                if matches!(pool, 102 | 103) {
                    item["gacha_type"] = (pool - 100).into();
                }
                pager.accept(&page(vec![item])).unwrap();
            }
            assert!(pager.request().is_none());
            assert_eq!(pager.accept(&page(vec![])), Err(Error::Complete));
            let log = pager.finish().unwrap();
            assert_eq!(
                log.account,
                Account {
                    history,
                    region,
                    uid: 42
                }
            );
            assert_eq!(log.timezone, Some(8));
            assert_eq!(log.draws.len(), pools.len());
            if history == History::Zenless {
                assert_eq!((log.draws[4].pool, log.draws[4].raw_pool), (102, 2));
            }
        }
    }
}

#[test]
fn repeated_or_malformed_page_can_be_retried_without_losing_large_ids() {
    let mut pager = Pager::new(grant(History::Beyond));
    let first = 9_999_999_999_999_999_999;
    let full = page((0..5).map(|offset| row(first - offset)).collect());
    assert_eq!(pager.accept(&full), Ok(false));
    assert_eq!(pager.accept(&full), Err(Error::InvalidCursor));
    assert_eq!(
        pager.accept(&page(vec![row(first - 5), row(first - 5)])),
        Err(Error::InvalidCursor)
    );
    let req = pager.request().unwrap();
    assert_eq!(req.page, 2);
    assert!(req.expose_url().ends_with("end_id=9999999999999999995"));
    assert!(!pager.accept(&page(vec![row(first - 5)])).unwrap());
    assert_eq!(pager.request().unwrap().page, 1);
    assert!(pager.accept(&page(vec![])).unwrap());
    let log = pager.finish().unwrap();
    assert_eq!(log.draws.len(), 6);
    assert_eq!(log.draws[0].id, first);
    assert_eq!(log.draws.last().unwrap().rank, Some(4));
}

#[test]
fn binds_account_and_merges_only_the_correct_pool() {
    let account = Account {
        history: History::Genshin,
        region: Region::Global,
        uid: 42,
    };
    assert!(matches!(
        Pager::incremental(grant(History::Beyond), account, []),
        Err(Error::AccountMismatch)
    ));
    let mut pager =
        Pager::incremental(grant(History::Genshin), account, [(100, 123), (400, 19)]).unwrap();
    let mut other = row(120);
    other["uid"] = 43.into();
    assert_eq!(
        pager.accept(&page(vec![row(124), other])),
        Err(Error::AccountMismatch)
    );
    assert_eq!(pager.request().unwrap().pool, 100);
    pager.accept(&page(vec![row(123)])).unwrap();
    pager.accept(&page(vec![row(123)])).unwrap();
    pager
        .accept(&page((1..=20).rev().map(row).collect()))
        .unwrap();
    assert_eq!(pager.request().unwrap().pool, 302);
    pager.accept(&page(vec![])).unwrap();
    pager.accept(&page(vec![])).unwrap();
    let log = pager.finish().unwrap();
    assert_eq!(log.draws.len(), 20);
    assert_eq!(log.draws[0].pool, 200);
    assert!(log.draws.iter().all(|d| d.id != 19 && d.id != 124));
}

#[test]
fn errors_do_not_leak_links_or_create_partial_output() {
    let mut pager = Pager::new(grant(History::StarRail));
    for (body, error) in [
        (
            json!({"retcode":"-101","message":"private"}),
            Error::Expired,
        ),
        (json!({"retcode":-110}), Error::RateLimited),
        (
            json!({"retcode":-500,"message":"private"}),
            Error::Api(-500),
        ),
        (json!({"data":{"list":[]}}), Error::InvalidResponse),
        (json!({"retcode":0,"data":{}}), Error::InvalidResponse),
        (
            json!({"retcode":0,"data":{"list":[row(0)]}}),
            Error::InvalidResponse,
        ),
        (
            json!({"retcode":0,"data":{"uid":41,"list":[row(99)]}}),
            Error::AccountMismatch,
        ),
    ] {
        let e = pager
            .accept(&serde_json::to_vec(&body).unwrap())
            .unwrap_err();
        assert_eq!(e, error);
        assert!(!format!("{e:?} {e}").contains("private"));
    }
    pager.accept(&page(vec![row(99)])).unwrap();
    assert_eq!(
        pager.accept(br#"{"retcode":0,"data":{"uid":100,"list":[]}}"#),
        Err(Error::AccountMismatch)
    );
    assert_eq!(
        pager.accept(br#"{"retcode":0,"data":{"timezone":-5,"list":[]}}"#),
        Err(Error::InvalidResponse)
    );
    assert_eq!(pager.finish(), Err(Error::Incomplete));
}

#[test]
fn host_transport_retries_one_page_then_uses_the_verified_account() {
    struct Local(std::cell::Cell<u8>);
    impl ninix_hoyo_sdk::Transport for Local {
        fn get(&self, url: &str, headers: &[(&str, &str)]) -> std::io::Result<Vec<u8>> {
            assert!(headers.is_empty());
            let n = self.0.get();
            self.0.set(n + 1);
            if n == 0 {
                return Err(std::io::Error::other("private response"));
            }
            if n == 1 {
                assert!(url.ends_with("real_gacha_type=1&page=1&size=20&end_id=0"));
                let mut rows: Vec<_> = (1..=20).rev().map(row).collect();
                rows[0]["rank_type"] = json!("S");
                return Ok(page(rows));
            }
            Ok(page(vec![]))
        }
    }
    let local = Local(std::cell::Cell::new(0));
    let mut pager = Pager::new(grant(History::Zenless));
    for (uid, id) in [(24, 20), (42, 11)] {
        pager
            .remember(
                Account {
                    history: History::Zenless,
                    region: Region::Global,
                    uid,
                },
                [(1, id)],
            )
            .unwrap();
    }
    assert!(!pager.fetch_next(&local).unwrap());
    assert_eq!(pager.retries(), 1);
    assert_eq!(pager.progress(), Some((1, 6, 1)));
    assert!(!pager.fetch_next(&local).unwrap());
    assert_eq!(pager.retries(), 0);
    assert_eq!(pager.progress(), Some((2, 6, 1)));
    while !pager.fetch_next(&local).unwrap() {}
    assert_eq!(pager.fetch_next(&local), Err(Error::Complete));
    let log = pager.finish().unwrap();
    assert_eq!(log.draws.len(), 19);
    assert_eq!(log.draws[0].rank, Some(4));
    assert_eq!(log.draws[0].raw["rank_type"], "S");
    assert!(log.draws.iter().all(|d| d.id != 11));
}

#[test]
fn never_invents_a_uid_for_empty_history() {
    let mut pager = Pager::new(grant(History::Beyond));
    while pager.request().is_some() {
        pager.accept(&page(vec![])).unwrap();
    }
    assert_eq!(pager.finish(), Err(Error::Empty));
}

#[test]
fn preserves_beyond_metadata_and_rejects_invalid_dates() {
    let mut pager = Pager::new(grant(History::Beyond));
    let mut item = json!({"uid":"42", "id":"123", "op_gacha_type":"1000", "item_name":"示例", "is_up":1, "schedule_id":123});
    for bad in [
        "2026-02-29 12:00:00",
        "2026-04-31 12:30:00",
        "2026-12-01 24:00:00",
        "bad",
    ] {
        item["time"] = bad.into();
        assert_eq!(
            pager.accept(&page(vec![item.clone()])),
            Err(Error::InvalidResponse)
        );
    }
    item["time"] = "2024-02-29 12:59:00".into();
    pager.accept(&page(vec![item.clone()])).unwrap();
    pager.accept(&page(vec![])).unwrap();
    let draw = pager.finish().unwrap().draws.pop().unwrap();
    assert_eq!(draw.name, "示例");
    assert_eq!(draw.gacha_id.as_deref(), Some("123"));
    assert_eq!(draw.raw, item);
}
