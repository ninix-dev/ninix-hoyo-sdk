use super::*;
use serde_json::json;
use std::io;

struct Mock(fn(&str, &[(&str, &str)]) -> Value);

impl Transport for Mock {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> io::Result<Vec<u8>> {
        assert!(crate::checked_get(url, headers).is_some());
        let data = (self.0)(url, headers);
        Ok(json!({"retcode": 0, "data": data}).to_string().into_bytes())
    }
}

#[test]
fn account_session_keeps_launch_only_fields_off_record_requests() {
    let short = "account_id_v2=42; cookie_token_v2=fixture";
    let one = Session::parse(short).unwrap();
    assert!(one.passport.is_empty());
    let both = Session::parse(&format!(
        "{short}; stoken=sample; mid=example; other=omitted"
    ))
    .unwrap();
    assert!(one.records == both.records);
    assert!(!both.passport.is_empty() && !both.passport.contains("cookie_token"));
    assert!(matches!(
        Session::parse(&format!("{short}; ltuid=10")),
        Err(Error::ConflictingAccount)
    ));
    assert!(
        crate::checked_get(
            &format!("{RECORD}/game_record/app/genshin/api/other"),
            &[("Cookie", short)]
        )
        .is_none()
    );
}

#[test]
fn request_targets_and_ds_use_only_the_selected_query() {
    let url = |key| record_url(Game::Genshin, "123", "cn_gf01", key);
    let abyss = url(Query::Abyss { schedule: 2 }).unwrap();
    assert_eq!(
        abyss,
        "https://api-takumi-record.mihoyo.com/game_record/app/genshin/api/spiralAbyss?schedule_type=2&server=cn_gf01&role_id=123"
    );
    let options = signing_options(&abyss)
        .with_timestamp(1_700_000_000)
        .with_nonce("100001");
    assert!(
        ds::create_header(&options).unwrap()
            == "1700000000,100001,e2f7414c5736c6574942096b5336767b"
    );
    let detail = url(Query::MonthDetail {
        month: 9,
        currency: 2,
        page: 3,
    })
    .unwrap();
    assert!(detail.starts_with("https://hk4e-api.mihoyo.com/event/ys_ledger/monthDetail?page=3&month=9&limit=100&type=2&bind_uid=123&bind_region=cn_gf01&"));
    assert_eq!(
        url(Query::Hall { schedule: 1 }),
        Err(Error::UnsupportedQuery)
    );
}

#[test]
fn only_explicit_session_errors_invalidate_login() {
    for code in [
        -100, -101, 10001, 10002, -110, 10101, 10102, 1034, 10035, 10041, 503,
    ] {
        let err = check_response(&json!({"retcode":code})).unwrap_err();
        assert_eq!(
            err == Error::Expired,
            matches!(code, -100 | -101 | 10001 | 10002)
        );
    }
    assert_eq!(decode_response(b"offline"), Err(Error::InvalidResponse));
    assert_eq!(
        check_response(&json!({"retcode":0,"data":[]})),
        Err(Error::MissingData)
    );
}

#[test]
fn errors_never_echo_remote_messages_or_body() {
    for code in [-100, 1034, 10102, 12345] {
        let input = json!({"retcode":code,"message":"remote-private-text","data":null});
        let err = decode_response(input.to_string().as_bytes())
            .unwrap_err()
            .to_string();
        assert!(!err.contains("remote-private-text"));
        if code == 1034 {
            assert!(err.contains("验证"));
        }
    }
    for data in [
        "remote-private-text",
        r#"{"data":{"nickname":"remote-private-text"}}"#,
    ] {
        assert!(
            !decode_response(data.as_bytes())
                .unwrap_err()
                .to_string()
                .contains("remote-private-text")
        );
    }
    struct Offline;
    impl Transport for Offline {
        fn get(&self, _: &str, _: &[(&str, &str)]) -> io::Result<Vec<u8>> {
            Err(io::Error::other("remote-private-text"))
        }
    }
    assert!(matches!(
        roles(&Offline, "a=b", Game::Genshin),
        Err(Error::Network)
    ));
}

#[test]
fn public_profile_never_sends_a_session_and_requires_matching_uid() {
    let profile = public_profile(
        &Mock(|url, headers| {
            assert_eq!(
                url,
                "https://bbs-api.miyoushe.com/user/wapi/getUserFullInfo?uid=123"
            );
            assert_eq!(headers, &[("Referer", "https://www.miyoushe.com/")]);
            json!({"user_info":{"uid":123,"nickname":" 甲\n乙 ","avatar_url":"https://upload-bbs.miyoushe.com/icon.png?private=1#image"}})
        }),
        "123",
    )
    .unwrap();
    assert_eq!(profile.nickname, "甲乙");
    assert_eq!(
        profile.avatar_url.as_deref(),
        Some("https://upload-bbs.miyoushe.com/icon.png")
    );
    assert!(avatar_url(BINDING).is_none());
    assert!(avatar_url("https://webstatic.mihoyo.com.invalid/avatar").is_none());
    let other = Mock(|_, _| json!({"user_info":{"uid":"456","nickname":"乙"}}));
    assert!(matches!(
        public_profile(&other, "123"),
        Err(Error::InvalidProfile)
    ));
}

#[test]
fn bindings_check_game_and_role_before_accepting_results() {
    let client = Mock(|url, headers| {
        assert_eq!(
            url,
            "https://passport-api.mihoyo.com/binding/api/getUserGameRolesByCookieToken?game_biz=hk4e_cn"
        );
        assert!(headers.contains(&("Referer", "https://act.mihoyo.com/")));
        assert!(!headers.iter().any(|(key, _)| *key == "DS"));
        json!({"list":[{"game_uid":123,"region":"cn_gf01","nickname":"甲","level":55}]})
    });
    let result = roles(&client, "a=b", Game::Genshin).unwrap();
    assert_eq!(result[0].game, Game::Genshin);
    assert_eq!(result[0].uid, "123");
    assert_eq!(result[0].level, "55");
    assert!(
        roles(&Mock(|_, _| json!({})), "a=b", Game::StarRail)
            .unwrap()
            .is_empty()
    );
    let mut list = [json!({"game_biz":"hk4e_cn","game_uid":123,"region":"cn_gf01"})];
    assert!(matches!(
        parse_roles(&list, Some(Game::Zenless)),
        Err(Error::GameMismatch)
    ));
    assert!(matches!(
        parse_roles(&[list[0].clone(), list[0].clone()], None),
        Err(Error::DuplicateRole)
    ));
    list[0]["region"] = json!("cn_gf01&role_id=456");
    assert!(matches!(
        parse_roles(&list, Some(Game::Genshin)),
        Err(Error::InvalidRole)
    ));
}

#[test]
fn invalid_requests_fail_before_transport() {
    let never = Mock(|_, _| panic!("unexpected transport call"));
    assert!(public_profile(&never, "123&uid=456").is_err());
    for cookie in ["a=b\r\nX-Test: 1", "invalid", &"a=".repeat(8193)] {
        assert!(matches!(
            roles(&never, cookie, Game::Genshin),
            Err(Error::InvalidCookie)
        ));
    }
    let fetch = |uid, region, key| record(&never, "a=b", Game::Genshin, uid, region, key);
    assert_eq!(
        fetch("1&uid=2", "cn_gf01", Query::Notes),
        Err(Error::InvalidRole)
    );
    assert_eq!(
        fetch("123", "cn_gf01#", Query::Notes),
        Err(Error::InvalidRole)
    );
    for key in [
        Query::Abyss { schedule: 3 },
        Query::MonthInfo { month: 13 },
        Query::MonthDetail {
            month: 1,
            currency: 2,
            page: 0,
        },
        Query::MonthDetail {
            month: 1,
            currency: 3,
            page: 1,
        },
    ] {
        assert_eq!(fetch("123", "cn_gf01", key), Err(Error::InvalidQuery));
    }
}

#[test]
fn headers_and_queries_distinguish_records_from_ledger_and_zenless() {
    let client = Mock(|url, headers| {
        let has = |name| headers.iter().any(|(key, _)| *key == name);
        assert!(headers.contains(&("Cookie", "a=b")));
        assert!(headers.contains(&("Referer", "https://webstatic.mihoyo.com/")));
        let ledger = url.starts_with(LEDGER);
        let zenless = url.contains("/game_record_zzz/");
        assert_eq!(has("DS"), !ledger && !zenless);
        assert_eq!(has("x-rpc-client_type"), !ledger && !zenless);
        assert_eq!(has("x-rpc-app_version"), !ledger);
        assert_eq!(has("x-rpc-lang"), zenless);
        assert_eq!(has("x-rpc-language"), zenless);
        assert_eq!(has("X-Requested-With"), !url.contains("/index?"));
        json!({"ok":true})
    });
    for (game, key, path) in [
        (
            Game::Genshin,
            Query::Overview,
            "/genshin/api/index?avatar_list_type=1&server=cn&role_id=123",
        ),
        (
            Game::StarRail,
            Query::Fiction { schedule: 2 },
            "/hkrpg/api/challenge_story?schedule_type=2&server=cn&role_id=123&isPrev=1&need_all=true",
        ),
        (
            Game::Zenless,
            Query::Shiyu { schedule: 1 },
            "/zzz/hadal_info_v2?schedule_type=1&server=cn&role_id=123&need_all=true",
        ),
        (
            Game::Genshin,
            Query::MonthInfo { month: 0 },
            "/ys_ledger/monthInfo?month=0&bind_uid=123&bind_region=cn&",
        ),
    ] {
        assert!(record_url(game, "123", "cn", key).unwrap().contains(path));
        let data = record(&client, "a=b", game, "123", "cn", key).unwrap();
        assert_eq!(data, json!({"ok":true}));
    }
}
