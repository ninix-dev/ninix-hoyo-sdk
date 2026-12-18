use ninix_hoyo_sdk::gacha::{Error, Grant, History, Pager, Region};
use url::Url;

const PAGE: &str = "https://webstatic.mihoyo.com/hk4e/event/e20190909gacha";

#[test]
fn reads_latest_complete_build_tagged_page_and_rebuilds_the_request() {
    let mut data = vec![0xff, 0, 1];
    for (tag, key) in [("-v3", "old"), ("-df01aea2", "demo%2B%2F%3D")] {
        let row = format!(
            "{PAGE}{tag}/index.html?authkey={key}&lang=zh-cn&no_joypad_close=1&game_biz=hk4e_cn&page=7&end_id=9&redirect=bad#/log\0"
        );
        data.extend_from_slice(row.as_bytes());
    }
    data.extend_from_slice(format!("{PAGE}-df01aea2/assets/app.js\0").as_bytes());
    let grant = Grant::from_cache(&data, History::Genshin, Region::China).unwrap();
    assert!(!format!("{grant:?}").contains("demo"));
    let request = Pager::new(grant).request().unwrap();
    assert!(!format!("{request:?}").contains("demo"));
    let url = Url::parse(request.expose_url()).unwrap();
    assert_eq!(url.host_str(), Some("public-operation-hk4e.mihoyo.com"));
    assert_eq!(url.path(), "/gacha_info/api/getGachaLog");
    let params: std::collections::HashMap<_, _> = url.query_pairs().collect();
    assert_eq!(params["authkey"], "demo+/=");
    assert_eq!(params["auth_appid"], "webview_gacha");
    assert_eq!(params["authkey_ver"], "1");
    assert_eq!(params["sign_type"], "2");
    assert_eq!(params["no_joypad_close"], "1");
    assert_eq!(params["gacha_type"], "100");
    assert_eq!(params["page"], "1");
    assert_eq!(params["end_id"], "0");
    assert!(!params.contains_key("redirect"));
}

#[test]
fn does_not_require_a_specific_deployment_label() {
    for suffix in [
        "",
        "/",
        "/index.html",
        "-v3/index.html",
        "-bd56af09/index.html",
        "-build-2026.2/index.html",
        "-v3/index.html#/log",
    ] {
        let page = format!("{PAGE}{suffix}?authkey=fixture");
        let grant = Grant::from_page(&page, History::Genshin, Region::China).unwrap();
        assert!(grant.same_key(&Grant::parse(&page).unwrap()));
        assert!(grant.same_key(&Grant::parse(&grant.expose_for_storage()).unwrap()));
    }
}

#[test]
fn rejects_mixed_origins_and_ambiguous_queries_without_echoing_the_input() {
    for source in [
        PAGE.replace(".com", ".com.invalid"),
        PAGE.replace("https://", "http://"),
        PAGE.replace("webstatic", "user@webstatic"),
        format!("{PAGE}Fake"),
        format!("{PAGE}/script.js"),
        format!("{PAGE}-v3/../other"),
        format!("{PAGE}-v3/index.html/extra"),
    ] {
        let input = format!("{source}?authkey=fixture&authkey_ver=1");
        assert!(Grant::from_page(&input, History::Genshin, Region::China).is_err());
        assert!(Grant::parse(&input).is_err());
    }
    for query in [
        "authkey=fixture&authkey=other",
        "authkey=fixture&game_biz=nap_cn",
        "authkey=fixture&uid=10&game_uid=20",
        "authkey=fixture%0a",
    ] {
        let input = format!("{PAGE}?{query}");
        let error = Grant::from_page(&input, History::Genshin, Region::China).unwrap_err();
        assert!(!format!("{error:?} {error}").contains("fixture"));
    }
    assert_eq!(
        Grant::from_cache(b"unrelated", History::Genshin, Region::China).unwrap_err(),
        Error::PageNotFound
    );
}

#[test]
fn ignores_nested_links_and_round_trips_unescaped_base64() {
    let bytes = format!(
        "0/0/{PAGE}-a1b2c3d4/index.html?authkey=demo+/=\0https://invalid.example/?url={PAGE}?authkey=other\0"
    );
    let grant = Grant::from_cache(bytes.as_bytes(), History::Genshin, Region::China).unwrap();
    let req = Pager::new(grant).request().unwrap();
    assert!(req.expose_url().contains("authkey=demo%2B%2F%3D"));
    for value in ["broken%", "broken%1x", "one%20two"] {
        assert!(
            Grant::from_page(
                &format!("{PAGE}?authkey={value}"),
                History::Genshin,
                Region::China
            )
            .is_err()
        );
    }
}
