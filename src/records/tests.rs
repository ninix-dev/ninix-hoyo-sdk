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

const ACCOUNT: &str = "account_id_v2=42; cookie_token_v2=fixture";

#[test]
fn hyperion_agent_matches_the_webview_and_version_headers() {
    let expected = "Mozilla/5.0 (Linux; Android 17) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/157.0.0.0 Mobile Safari/537.36 miHoYoBBS/2.119.2";
    assert_eq!(user_agent(), expected);
    let client = Mock(|url, headers| {
        let values = |key: &str| {
            headers
                .iter()
                .filter(|(name, _)| name.eq_ignore_ascii_case(key))
                .map(|(_, value)| *value)
                .collect::<Vec<_>>()
        };
        assert_eq!(values("User-Agent"), [user_agent()]);
        assert_eq!(values("Accept"), ["application/json"]);
        assert_eq!(values("x-rpc-channel"), ["miyousheluodi"]);
        if url.starts_with(RECORD) || url.starts_with(ZZZ_LEDGER) {
            assert_eq!(values("x-rpc-app_version"), ["2.119.2"]);
        } else {
            assert!(values("x-rpc-app_version").is_empty());
        }
        if url.starts_with(RECORD) {
            let zzz_note = url.contains("/zzz/note?");
            let zzz = url.contains("/game_record_zzz/");
            if zzz {
                assert!(values("x-rpc-client_type").is_empty());
            } else {
                assert_eq!(values("x-rpc-client_type"), ["5"]);
            }
            assert_eq!(values("DS").is_empty(), zzz);
            assert_eq!(
                values("Referer"),
                [if zzz_note {
                    "https://act.mihoyo.com/"
                } else {
                    "https://webstatic.mihoyo.com/"
                }]
            );
        }
        json!({"list":[]})
    });
    for (game, challenge, ledger) in [
        (
            Game::Genshin,
            Query::Abyss { schedule: 1 },
            Query::MonthInfo { month: 0 },
        ),
        (
            Game::StarRail,
            Query::Hall { schedule: 1 },
            Query::Calendar { month: 0 },
        ),
        (
            Game::Zenless,
            Query::Shiyu { schedule: 1 },
            Query::Monthly { month: 0 },
        ),
    ] {
        roles(&client, ACCOUNT, game).unwrap();
        for query in [Query::Overview, Query::Notes, challenge, ledger] {
            record(&client, ACCOUNT, game, "123", "cn", query).unwrap();
        }
    }
}

#[test]
fn web_headers_are_scoped_to_official_role_and_record_reads() {
    let signed = |s: &str| web_record_ds(&url::Url::parse(s).unwrap(), None).is_some();
    let calendar = url::Url::parse(
        "https://api-takumi-record.mihoyo.com/game_record/app/genshin/api/act_calendar",
    )
    .unwrap();
    assert!(web_record_ds(&calendar, Some(r#"{"role_id":"123"}"#)).is_some());
    assert!(web_record_ds(&calendar, Some("not-json")).is_none());
    assert!(web_record_ds(&calendar.join("index").unwrap(), Some("{}")).is_none());
    assert!(signed(
        "https://api-takumi.mihoyo.com/binding/api/getUserGameRolesByCookie?game_biz=hk4e_cn"
    ));
    assert!(signed(
        "https://api-takumi-record.mihoyo.com/game_record/app/card/wapi/getGameRecordCard?uid=1"
    ));
    for game in [Game::Genshin, Game::StarRail] {
        let good = record_url(game, "123", "cn", Query::Overview).unwrap();
        assert!(signed(&good));
        assert!(!signed(&good.replace("https:", "http:")));
        assert!(!signed(&good.replace(".com/", ".com.example/")));
        assert!(!signed(&good.replace("/api/", "/api/../unrelated/")));
    }
    assert!(!signed(BINDING));
    assert!(!signed(PROFILE));
    assert!(!signed(
        "https://api-takumi.mihoyo.com/binding/api/getUserGameRolesByCookieExtra"
    ));
}

#[test]
fn registered_device_is_used_consistently_instead_of_browser_fields() {
    let device = Device {
        id: "app-id".into(),
        fp: "app-fp".into(),
        name: "Phone".into(),
        model: "Test1".into(),
        manufacturer: "brand".into(),
        os: "16".into(),
        build: "Build1".into(),
    };
    let client = Mock(|_, headers| {
        assert!(headers.contains(&("Cookie", ACCOUNT)));
        assert!(headers.contains(&("x-rpc-device_id", "app-id")));
        assert!(headers.contains(&("x-rpc-device_fp", "app-fp")));
        assert!(headers.contains(&("x-rpc-device_name", "Brand%20Test1")));
        assert!(headers.contains(&("x-rpc-device_model", "Test1")));
        assert!(headers.contains(&("x-rpc-sys_version", "16")));
        assert!(
            headers
                .iter()
                .any(|(k, v)| *k == "User-Agent" && v.contains("Android 16; Test1 Build/Build1"))
        );
        assert!(!headers.iter().any(|(_, v)| v.contains("browser")));
        json!({"ok":true})
    });
    for (game, monthly) in [
        (Game::Genshin, Query::MonthInfo { month: 0 }),
        (Game::StarRail, Query::Calendar { month: 0 }),
        (Game::Zenless, Query::Monthly { month: 0 }),
    ] {
        for key in [Query::Overview, Query::Notes, monthly] {
            let cookie = format!("{ACCOUNT}; _MHYUUID=browser-id; DEVICEFP=browser-fp");
            record_with_device(&client, &cookie, game, "123", "cn", key, Some(&device)).unwrap();
        }
    }
}

#[test]
fn bridge_signs_original_query_and_body_before_the_webpage_sends_them() {
    let sample = r#"{"v4":{"b":2,"a":1}}"#;
    let payload = json!({"query":{"z":"a&b","is_high":true,"captcha_version":"v4"}, "body":sample});
    for method in ["getDS", "getDS2"] {
        let header = web_bridge_ds(method, &payload).unwrap();
        let fields: Vec<_> = header.split(',').collect();
        let [time, nonce, digest] = fields[..] else {
            panic!("invalid web header")
        };
        let message = if method == "getDS" {
            format!("salt=8fb73233f73e200aa1f818b5705d4442&t={time}&r={nonce}")
        } else {
            format!(
                "salt={RECORD_SALT}&t={time}&r={nonce}&b={sample}&q=captcha_version=v4&is_high=true&z=a&b"
            )
        };
        assert_eq!(format!("{:x}", md5::compute(message)), digest);
    }
    assert!(web_bridge_ds("getDS2", &json!({"query":false})).is_none());
    assert!(web_bridge_ds("getDS2", &json!({"body":"a".repeat(16385)})).is_none());
}

#[test]
fn web_ds_matches_the_decoded_bridge_query_and_original_body() {
    for (suffix, body, query) in [
        (
            "?is_high=true&captcha_version=v4",
            None,
            "captcha_version=v4&is_high=true",
        ),
        (
            "?z=a%26b%3Dc&active=True&name=a+b",
            None,
            "active=true&name=a b&z=a&b=c",
        ),
        ("", Some(r#"{"b":2,"a":1}"#), ""),
    ] {
        let path = GENSHIN_WEB_VERIFICATION[usize::from(body.is_some())];
        let url = url::Url::parse(&format!("{path}{suffix}")).unwrap();
        let header = web_record_ds(&url, body).unwrap();
        let fields: Vec<_> = header.split(',').collect();
        let [time, nonce, digest] = fields[..] else {
            panic!("invalid DS header format")
        };
        let input = format!(
            "salt={RECORD_SALT}&t={time}&r={nonce}&b={}&q={query}",
            body.unwrap_or_default()
        );
        assert!(format!("{:x}", md5::compute(input)) == digest);
    }
}

#[test]
fn webview_verification_headers_are_bound_to_the_official_method_and_path() {
    for (base, create, verify) in [
        (
            "https://api-takumi-record.mihoyo.com/game_record/app/card/wapi/",
            "createVerification",
            "verifyVerification",
        ),
        (
            "https://api-takumi.mihoyo.com/event/toolcomsrv/risk/",
            "createGeetest",
            "verifyGeetest",
        ),
    ] {
        let get = url::Url::parse(&format!("{base}{create}?is_high=true")).unwrap();
        let post = url::Url::parse(&format!("{base}{verify}")).unwrap();
        let body = Some(r#"{"v4":{}}"#);
        assert!(web_record_ds(&get, None).is_some());
        assert!(web_record_ds(&post, body).is_some());
        assert!(web_record_ds(&post, None).is_none());
        assert!(web_record_ds(&get, body).is_none());
        assert!(web_record_ds(&post, Some("not-json")).is_none());
        assert!(web_record_ds(&post.join(&format!("{verify}More")).unwrap(), body).is_none());
        assert!(
            web_record_ds(
                &url::Url::parse(&format!("{base}{create}").replace(".com/", ".com.invalid/"))
                    .unwrap(),
                None
            )
            .is_none()
        );
    }
}

#[test]
fn official_device_fields_reach_all_three_genshin_records_only() {
    let client = Mock(|url, headers| {
        assert!(headers.contains(&("Cookie", ACCOUNT)));
        if url.starts_with(RECORD) {
            assert!(headers.contains(&("x-rpc-device_id", "official-id")));
            assert!(headers.contains(&("x-rpc-device_fp", "official-fp")));
            assert!(headers.iter().any(|(name, _)| *name == "DS"));
        } else {
            assert!(
                !headers
                    .iter()
                    .any(|(name, _)| name.starts_with("x-rpc-device_"))
            );
        }
        if url.starts_with(BINDING) {
            json!({"list":[{"game_uid":123,"region":"cn_gf01"}]})
        } else {
            json!({"ok":true})
        }
    });
    let cookie =
        format!("{ACCOUNT}; _MHYUUID=official-id; DEVICEFP=official-fp; DEVICEFP_SEED_ID=ignored");
    let session = Session::parse(&cookie).unwrap();
    assert!(session.launch.is_empty());
    assert!(!session.records.contains("SEED"));
    let saved = Session::parse(&session.records).unwrap().records;
    let role = roles(&client, &saved, Game::Genshin).unwrap().remove(0);
    for key in [
        Query::Overview,
        Query::Notes,
        Query::Abyss { schedule: 1 },
        Query::MonthInfo { month: 0 },
    ] {
        let data = record(&client, &saved, role.game, &role.uid, &role.region, key).unwrap();
        assert_eq!(data["ok"], true);
    }
    let both = Session::parse(&format!("{cookie}; stoken=sample; mid=example")).unwrap();
    assert!(both.records == saved);
    assert!(both.launch.contains("DEVICEFP=official-fp") && !both.launch.contains("_MHYUUID"));
}

#[test]
fn device_headers_are_restricted_to_known_record_routes() {
    for name in [
        "x-rpc-device_fp",
        "X-Rpc-Device_Id",
        "x-rpc-device_model",
        "x-rpc-device_name",
        "x-rpc-sys_version",
    ] {
        let headers = [(name, "fixture")];
        let url = record_url(Game::Genshin, "123", "cn_gf01", Query::Notes).unwrap();
        assert!(crate::checked_get(&url, &headers).is_some());
        assert!(crate::checked_get(&url, &[(name, "fixture\r\nBad: yes")]).is_none());
        for path in ["month_info", "month_detail"] {
            assert!(crate::checked_get(&format!("{ZZZ_LEDGER}/{path}"), &headers).is_some());
        }
        for path in [
            format!("{LEDGER}/monthInfo"),
            format!("{SR_LEDGER}/month_info"),
        ] {
            assert!(crate::checked_get(&path, &headers).is_some());
        }
        for other in [
            BINDING,
            PROFILE,
            &format!("{ZZZ_LEDGER}/month_detail_extra"),
            &format!("{ZZZ_LEDGER}/other/month_detail"),
            "https://webstatic.mihoyo.com/icon.png",
            &format!("{RECORD}/other"),
        ] {
            assert!(crate::checked_get(other, &headers).is_none());
        }
    }
}

#[test]
fn checked_get_rejects_verification_endpoints() {
    for path in [
        "createVerification?is_high=true&captcha_version=v4",
        "createVerification",
        "verifyVerification",
    ] {
        let url = format!("{RECORD}/game_record/app/card/wapi/{path}");
        assert!(crate::checked_get(&url, &[]).is_none());
        assert!(crate::checked_get(&url, &[("Cookie", ACCOUNT)]).is_none());
    }
}

#[test]
fn checked_get_rejects_verification_headers() {
    let record = record_url(Game::Genshin, "123", "cn_gf01", Query::Overview).unwrap();
    for url in [&record, BINDING, PROFILE, &format!("{LEDGER}/monthInfo")] {
        assert!(crate::checked_get(url, &[]).is_some());
        for name in [
            "X-Rpc-Challenge",
            "x-rpc-challenge_game",
            "x-rpc-challenge_path",
            "x-rpc-challenge_trace",
        ] {
            assert!(crate::checked_get(url, &[(name, "fixture")]).is_none());
        }
    }
}

#[test]
fn restricted_records_return_after_one_query_and_keep_session_errors_distinct() {
    use std::cell::Cell;

    struct Failure(Cell<Option<i64>>);
    impl Transport for Failure {
        fn get(&self, url: &str, headers: &[(&str, &str)]) -> io::Result<Vec<u8>> {
            assert!(crate::checked_get(url, headers).is_some());
            let has = |key| headers.iter().any(|(name, _)| *name == key);
            assert_eq!(has("x-rpc-device_id"), has("x-rpc-device_fp"));
            let code = self.0.take().expect("unexpected extra request");
            let response = json!({"retcode":code,"message":"private-text","data":null});
            Ok(response.to_string().into_bytes())
        }
    }
    for (code, fields, expected) in [
        (5003, "", Error::MissingDevice),
        (5003, "; _MHYUUID=example", Error::MissingDevice),
        (5003, "; DEVICEFP=sample", Error::MissingDevice),
        (
            5003,
            "; _MHYUUID=example; device_fp=sample",
            Error::Restricted,
        ),
        (1034, "", Error::Verification),
        (10035, "", Error::Verification),
        (10041, "", Error::Verification),
        (10053, "", Error::Verification),
        (-5003, "", Error::Api(-5003)),
    ] {
        let session = Session::parse(&format!("{ACCOUNT}{fields}")).unwrap();
        let client = Failure(Cell::new(Some(code)));
        let err = record(
            &client,
            &session.records,
            Game::Genshin,
            "123",
            "cn_gf01",
            Query::Overview,
        )
        .unwrap_err();
        assert_eq!(client.0.get(), None);
        assert_eq!(err, expected);
        let message = err.to_string();
        if code == 5003 {
            assert!(message.contains("5003"));
            assert_eq!(message.contains("重新登录"), err == Error::MissingDevice);
        }
        assert!(!message.contains("private-text"));
    }
    assert_eq!(
        check_response(&json!({"retcode":5003})),
        Err(Error::Restricted)
    );
    let limited = || Failure(Cell::new(Some(5003)));
    assert_eq!(
        record(
            &limited(),
            ACCOUNT,
            Game::Zenless,
            "123",
            "cn",
            Query::Monthly { month: 0 }
        ),
        Err(Error::MissingDevice)
    );
    assert!(matches!(
        roles(&limited(), ACCOUNT, Game::Genshin),
        Err(Error::Restricted)
    ));
    assert_eq!(
        record(
            &limited(),
            ACCOUNT,
            Game::Genshin,
            "123",
            "cn_gf01",
            Query::MonthInfo { month: 0 },
        ),
        Err(Error::Restricted)
    );
}

#[test]
fn account_session_keeps_launch_only_fields_off_record_requests() {
    let short = "account_id_v2=42; cookie_token_v2=fixture";
    let one = Session::parse(short).unwrap();
    assert!(one.launch.is_empty());
    let both = Session::parse(&format!(
        "{short}; stoken=sample; mid=example; other=omitted"
    ))
    .unwrap();
    assert!(one.records == both.records);
    assert!(!both.launch.is_empty() && !both.launch.contains("cookie_token"));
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
        -100, -101, 10001, 10002, -110, 10101, 10102, 1034, 10035, 10041, 10053, 503,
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
fn rail_and_zenless_records_use_fixed_game_routes_and_session_headers() {
    use Game::*;
    use Query::*;
    let client = Mock(|url, headers| {
        let has = |key| headers.iter().any(|(name, _)| *name == key);
        let record = url.starts_with(RECORD);
        assert!(headers.contains(&("Cookie", ACCOUNT)));
        for name in ["x-rpc-device_id", "x-rpc-device_fp"] {
            assert_eq!(has(name), record || url.starts_with(ZZZ_LEDGER));
        }
        for name in ["DS", "x-rpc-client_type"] {
            assert_eq!(has(name), record && !url.contains("/game_record_zzz/"));
        }
        assert_eq!(has("x-rpc-app_version"), !url.starts_with(SR_LEDGER));
        assert_eq!(
            has("X-Requested-With"),
            !url.starts_with(ZZZ_LEDGER) && !url.contains("/challenge_peak?")
        );
        json!({"ok":true})
    });
    let session = format!("{ACCOUNT}; stoken=sample; mid=example; DEVICEFP=fixture; _MHYUUID=test");
    for (game, key, url) in [
        (
            StarRail,
            Universe,
            format!(
                "{RECORD}/game_record/app/hkrpg/api/rogue?role_id=123&server=cn&schedule_type=3&need_detail=true"
            ),
        ),
        (
            StarRail,
            Peak,
            format!(
                "{RECORD}/game_record/app/hkrpg/api/challenge_peak?server=cn&role_id=123&schedule_type=3"
            ),
        ),
        (
            Zenless,
            Assault { schedule: 2 },
            format!(
                "{RECORD}/event/game_record_zzz/api/zzz/hadal_mem_detail_v2?schedule_type=2&region=cn&uid=123"
            ),
        ),
        (
            StarRail,
            Calendar { month: 0 },
            format!("{SR_LEDGER}/month_info?uid=123&region=cn&month="),
        ),
        (
            StarRail,
            CalendarDetail {
                month: 202612,
                currency: 2,
                page: 4,
            },
            format!(
                "{SR_LEDGER}/month_detail?uid=123&region=cn&month=202612&type=2&current_page=4&page_size=100&total=0"
            ),
        ),
        (
            Zenless,
            Monthly { month: 202701 },
            format!("{ZZZ_LEDGER}/month_info?uid=123&region=cn&month=202701"),
        ),
        (
            Zenless,
            MonthlyDetail {
                month: 202701,
                currency: 2,
                page: 1,
            },
            format!(
                "{ZZZ_LEDGER}/month_detail?uid=123&region=cn&month=202701&type=MatserTapeData&current_page=1&page_size=100"
            ),
        ),
    ] {
        assert_eq!(record_url(game, "123", "cn", key).unwrap(), url);
        assert_eq!(
            record(&client, &session, game, "123", "cn", key).unwrap()["ok"],
            true
        );
        for wrong in Game::ALL.into_iter().filter(|&other| other != game) {
            assert_eq!(
                record_url(wrong, "123", "cn", key),
                Err(Error::UnsupportedQuery)
            );
        }
    }
}

#[test]
fn rail_and_zenless_reject_invalid_parameters_and_unrelated_paths() {
    use Game::*;
    use Query::*;
    for url in [
        format!("{SR_LEDGER}/monthInfo"),
        format!("{ZZZ_LEDGER}/other/month_detail"),
        format!("{RECORD}/game_record/app/genshin/api/rogue"),
        format!("{RECORD}/game_record/app/hkrpg/api/hadal_mem_detail_v2"),
        format!("{RECORD}/event/game_record_zzz/api/zzz/month_info"),
        "https://api-takumi.mihoyo.com.invalid/event/nap_ledger/month_info".into(),
    ] {
        assert!(crate::checked_get(&url, &[("Cookie", ACCOUNT)]).is_none());
    }
    for (game, key) in [
        (StarRail, Calendar { month: 12 }),
        (Zenless, Monthly { month: 202600 }),
        (Zenless, Monthly { month: 202613 }),
        (
            StarRail,
            CalendarDetail {
                month: 0,
                currency: 1,
                page: 1,
            },
        ),
        (
            StarRail,
            CalendarDetail {
                month: 202610,
                currency: 3,
                page: 1,
            },
        ),
        (
            Zenless,
            MonthlyDetail {
                month: 202610,
                currency: 4,
                page: 1,
            },
        ),
        (
            Zenless,
            MonthlyDetail {
                month: 202610,
                currency: 0,
                page: 1,
            },
        ),
        (
            Zenless,
            MonthlyDetail {
                month: 202610,
                currency: 3,
                page: 1001,
            },
        ),
        (Zenless, Assault { schedule: 3 }),
    ] {
        assert_eq!(record_url(game, "123", "cn", key), Err(Error::InvalidQuery));
    }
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
fn avatar_catalog_paths_support_cached_portraits_without_credentials() {
    for url in [
        "https://uploadstatic.mihoyo.com/hk4e/e20200928calculate/common/mona.png",
        "https://fastcdn.mihoyo.com/static-resource-v2/avatar/role.webp",
    ] {
        assert_eq!(
            avatar_url(&format!("{url}?tmp=1#img")).as_deref(),
            Some(url)
        );
        assert!(crate::checked_get(url, &[("Cookie", "test=fixture")]).is_none());
    }
    for url in [
        "https://uploadstatic.mihoyo.com/other/mona.png",
        "https://fastcdn.mihoyo.com/static-resource-v2-other/avatar.png",
        "https://fastcdn.mihoyo.com/static-resource-v2/../private/avatar.png",
    ] {
        assert!(avatar_url(url).is_none());
        assert!(crate::checked_get(url, &[]).is_none());
    }
}

#[test]
fn public_profile_never_sends_a_session_and_requires_matching_uid() {
    let profile = public_profile(
        &Mock(|url, headers| {
            assert_eq!(
                url,
                "https://bbs-api.miyoushe.com/user/wapi/getUserFullInfo?uid=123"
            );
            assert_eq!(headers, &[("Accept", "application/json"), ("User-Agent", user_agent()), ("Referer", "https://www.miyoushe.com/")]);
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
fn headers_and_queries_distinguish_records_from_ledger() {
    let client = Mock(|url, headers| {
        let has = |name| headers.iter().any(|(key, _)| *key == name);
        assert!(headers.contains(&("Cookie", "a=b")));
        assert!(headers.contains(&("Referer", "https://webstatic.mihoyo.com/")));
        let ledger = url.starts_with(LEDGER);
        let zzz = url.contains("/game_record_zzz/");
        assert_eq!(has("DS"), !ledger && !zzz);
        assert_eq!(has("x-rpc-client_type"), !ledger && !zzz);
        assert_eq!(has("x-rpc-app_version"), !ledger);
        for name in ["x-rpc-lang", "x-rpc-language"] {
            assert_eq!(has(name), zzz);
            assert_eq!(headers.contains(&(name, "zh-cn")), zzz);
        }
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
