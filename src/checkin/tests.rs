use super::*;

const COOKIE: &str = "account_id_v2=101; cookie_token_v2=fake; stoken=launch-only; mid=private; _MHYUUID=example; DEVICEFP=test";

fn success(data: Value) -> Vec<u8> {
    json!({"retcode":0,"data":data}).to_string().into_bytes()
}

fn info(signed: bool) -> Vec<u8> {
    success(json!({"is_sign":signed, "total_sign_day":if signed {4} else {3},"today":"2026-12-22"}))
}

fn day() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 22).unwrap()
}

#[test]
fn calendars_and_landing_pages_are_public_and_scoped() {
    for (game, biz, activity, host, base) in [
        (
            Game::Genshin,
            "hk4e",
            "e202311201442471",
            "api-takumi.mihoyo.com",
            "/event/luna",
        ),
        (
            Game::StarRail,
            "hkrpg",
            "e202304121516551",
            "api-takumi.mihoyo.com",
            "/event/luna",
        ),
        (
            Game::Zenless,
            "zzz",
            "e202406242138391",
            "act-nap-api.mihoyo.com",
            "/event/luna/zzz",
        ),
    ] {
        let page = official_page(game);
        assert!(page.starts_with("https://act.mihoyo.com/bbs/event/signin/"));
        assert!(page.ends_with(activity));
        let calendar = calendar(game, |req| {
            assert_eq!(req.host, host);
            assert_eq!(req.path, format!("{base}/home?lang=zh-cn&act_id={activity}"));
            assert!(req.body.is_none());
            assert!(!req.headers.iter().any(|(k,_)|k.eq_ignore_ascii_case("cookie")));
            assert!(req.headers.contains(&("x-rpc-signgame", biz)));
            Ok(success(json!({"month":12,"biz":biz,"awards":[
                {"name":"测试物品","cnt":3,"icon":"https://webstatic.mihoyo.com/upload/event/item.png"},
                {"name":"模拟奖励","cnt":88,"icon":"https://example.invalid/user.png"}]})))
        }).unwrap();
        assert_eq!(calendar.awards[0].count, 3);
        assert!(calendar.awards[0].icon.is_some() && calendar.awards[1].icon.is_none());
        let client = CheckIn::new(game, "123", "cn_gf01", COOKIE).unwrap();
        let mut calls = 0;
        let result = client
            .sign(day(), |req| {
                calls += 1;
                assert_eq!(req.host, host);
                assert!(
                    req.headers
                        .contains(&("Cookie", "account_id_v2=101; cookie_token_v2=fake"))
                );
                if calls == 2 {
                    assert_eq!(req.path, format!("{base}/sign"));
                    assert_eq!(
                        serde_json::from_slice::<Value>(req.body.unwrap()).unwrap(),
                        json!({"act_id":activity,"region":"cn_gf01","uid":"123"})
                    );
                    Ok(success(json!({"success":0})))
                } else {
                    assert!(req.body.is_none());
                    assert_eq!(
                        req.path,
                        format!("{base}/info?lang=zh-cn&act_id={activity}&region=cn_gf01&uid=123")
                    );
                    Ok(info(calls == 3))
                }
            })
            .unwrap();
        assert_eq!(calls, 3);
        assert!(result.signed);
    }
}

#[test]
fn empty_role_echo_keeps_the_selected_genshin_role() {
    let client = CheckIn::new(Game::Genshin, "100000001", "cn_gf01", COOKIE).unwrap();
    let mut calls = 0;
    let result = client.sign(day(), |req| {
        calls += 1;
        if calls == 2 {
            let payload: Value = serde_json::from_slice(req.body.unwrap()).unwrap();
            assert_eq!(payload["uid"], "100000001");
            assert_eq!(payload["region"], "cn_gf01");
            return Ok(success(json!({"success":0})));
        }
        assert!(req.body.is_none());
        assert!(req.path.ends_with("&region=cn_gf01&uid=100000001"));
        Ok(success(json!({
            "region":"", "today":"2026-12-22", "is_sign":calls == 3,
            "total_sign_day": if calls == 3 {4} else {3}
        })))
    });
    assert_eq!(
        result,
        Ok(Status {
            signed: true,
            days: 4,
            today: Some(day())
        })
    );
    assert_eq!(calls, 3);
}

#[test]
fn optional_role_fields_are_checked_independently() {
    let client = CheckIn::new(Game::Genshin, "100000001", "cn_gf01", COOKIE).unwrap();
    for (uid, region) in [
        (json!(100000001), json!("cn_gf01")),
        (json!("100000001"), json!("")),
        (json!(""), json!("cn_gf01")),
        (Value::Null, Value::Null),
    ] {
        let status = client
            .status(|_| {
                Ok(success(json!({
                    "uid":uid, "region":region, "is_sign":false, "total_sign_day":3
                })))
            })
            .unwrap();
        assert!(!status.signed);
        assert_eq!(status.days, 3);
    }
    for (uid, region) in [
        (json!("100000002"), json!("")),
        (json!(100000002), Value::Null),
        (json!(""), json!("cn_qd01")),
        (json!("100000001"), json!("os_asia")),
        (json!(false), json!("cn_gf01")),
        (json!("100000001"), json!([])),
    ] {
        let result = client.sign(day(), |req| {
            assert!(req.body.is_none());
            Ok(success(
                json!({"uid":uid, "region":region, "is_sign":false, "total_sign_day":3}),
            ))
        });
        assert_eq!(result, Err(Error::Role));
    }
}

#[test]
fn invalid_roles_mixed_identity_and_expired_dates_never_submit() {
    assert!(CheckIn::new(Game::StarRail, "123&uid=456", "prod_gf_cn", COOKIE).is_err());
    assert!(CheckIn::new(Game::Zenless, "123", "prod_gf_us", COOKIE).is_err());
    assert!(CheckIn::new(Game::Genshin, "123", "cn_gf01", "stoken=fake").is_err());
    let c = CheckIn::new(Game::StarRail, "123", "prod_gf_cn", COOKIE).unwrap();
    for (body, error) in [
        (
            success(json!({"uid":"456","is_sign":false,"total_sign_day":2})),
            Error::Role,
        ),
        (
            success(json!({"is_sign":false,"total_sign_day":25,"today":"2026-12-21"})),
            Error::DateChanged,
        ),
        (success(json!({"total_sign_day":0})), Error::Invalid),
        (
            success(json!({"is_sign":false,"total_sign_day":32})),
            Error::Invalid,
        ),
        (
            br#"{"retcode":-100,"message":"private"}"#.to_vec(),
            Error::Login,
        ),
    ] {
        assert_eq!(
            c.sign(day(), |r| {
                assert!(r.body.is_none());
                Ok(body.clone())
            }),
            Err(error)
        );
        assert!(!error.to_string().contains("private"));
    }
    assert!(
        c.sign(day(), |r| {
            assert!(r.body.is_none());
            Ok(info(true))
        })
        .unwrap()
        .signed
    );
}

#[test]
fn verified_once_after_uncertain_post_and_no_retry_on_challenge() {
    let c = CheckIn::new(Game::Zenless, "123", "prod_gf_cn", COOKIE).unwrap();
    for (post, confirmed, error) in [
        (None, false, Some(Error::Unconfirmed)),
        (None, true, None),
        (Some(br#"{"retcode":-5003}"#.to_vec()), true, None),
        (
            Some(success(json!({"is_risk":true}))),
            false,
            Some(Error::Verification),
        ),
        (
            Some(success(json!({"success":1,"challenge":"private"}))),
            false,
            Some(Error::Verification),
        ),
        (
            Some(br#"{"retcode":-110}"#.to_vec()),
            false,
            Some(Error::Limited),
        ),
        (Some(success(json!({}))), false, Some(Error::Unconfirmed)),
    ] {
        let mut writes = 0;
        let result = c.sign(day(), |req| {
            if req.body.is_some() {
                writes += 1;
                return post.clone().ok_or_else(|| io::ErrorKind::TimedOut.into());
            }
            if matches!(error, Some(Error::Verification | Error::Limited)) {
                assert_eq!(writes, 0);
            }
            Ok(info(confirmed && writes != 0))
        });
        assert_eq!(writes, 1);
        assert_eq!(result.err(), error);
    }
}

#[test]
fn reject_unrelated_or_malformed_calendar() {
    for data in [
        json!({"month":2,"biz":"zzz","awards":[{"name":"x","cnt":1}]}),
        json!({"month":13,"awards":[]}),
        json!({"month":3,"awards":[{"name":"y","cnt":0}]}),
        json!({"month":3,"awards":vec![json!({"name":"y","cnt":1});32]}),
    ] {
        assert_eq!(
            calendar(Game::Genshin, |_| Ok(success(data.clone()))),
            Err(Error::Invalid)
        );
    }
}
