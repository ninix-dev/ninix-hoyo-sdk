use super::*;
use serde_json::json;
use std::cell::RefCell;

#[derive(Default)]
struct Mock {
    urls: RefCell<Vec<String>>,
    replies: RefCell<std::collections::VecDeque<Vec<u8>>>,
}

impl Mock {
    fn reply(&self, data: Value) {
        self.replies
            .borrow_mut()
            .push_back(serde_json::to_vec(&json!({"retcode": 0, "data": data})).unwrap());
    }
}

impl Transport for Mock {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> io::Result<Vec<u8>> {
        assert!(headers.is_empty());
        self.urls.borrow_mut().push(url.to_owned());
        self.replies
            .borrow_mut()
            .pop_front()
            .ok_or_else(|| io::ErrorKind::TimedOut.into())
    }
}

#[test]
fn launcher_requests_only_one_games_content_and_tolerates_optional_failures() {
    for (game, id) in [
        (Game::Genshin, "1Z8W5NHUQb"),
        (Game::StarRail, "64kMb5iAWu"),
        (Game::Zenless, concat!("x6zn", "KlJ0xK")),
    ] {
        let transport = Mock::default();
        transport.reply(json!({"content":{"game":{"id":id},"posts":[{"title":" news "}]}}));
        let page = launcher(&transport, game).unwrap();
        assert_eq!(page.posts().next().unwrap().title, "news");
        assert!(page.background().is_none());
        assert!(page.display(game).icon.is_empty());
        let base = "https://hyp-api.mihoyo.com/hyp/hyp-connect/api";
        let query = "launcher_id=jGHBHlcOq1&language=zh-cn";
        assert_eq!(
            transport.urls.into_inner(),
            [
                format!("{base}/getGameContent?{query}&game_id={id}"),
                format!("{base}/getAllGameBasicInfo?{query}"),
                format!("{base}/getGames?{query}"),
            ]
        );
    }
}

#[test]
fn only_a_trusted_background_for_this_game_can_replace_missing_content() {
    let id = game_id(Game::Genshin);
    let cover = "https://launcher-webstatic.mihoyo.com/launcher-public/cover.png";
    let transport = Mock::default();
    transport.reply(json!({"content":{"game":{"id":"other"},"posts":[{}]}}));
    transport.reply(json!({"game_info_list":[
        {"game":{"id":"other"},"backgrounds":[{"background":{"url":cover}}]},
        {"game":{"id":id},"backgrounds":[{"background":{"url":"https://example.test/cover.png"}}]}
    ]}));
    assert!(matches!(
        launcher(&transport, Game::Genshin),
        Err(Error::GameMismatch)
    ));
    assert_eq!(transport.urls.borrow().len(), 2);

    transport.reply(json!({"content":{"game":{"id":id}}}));
    transport.reply(json!({"game_info_list":[
        {"game":{"id":id},"backgrounds":[
            {"background":{"url":cover}},
            {"background":{"url":"https://example.test/foreign.jpg"}},
            {"background":{"url":format!("{cover}?second")},"video":{"url":"https://launcher-webstatic.mihoyo.com/launcher-public/clip.webm"}}
        ]}
    ]}));
    let page = launcher(&transport, Game::Genshin).unwrap();
    assert_eq!(page.posts().count(), 0);
    let choices: Vec<_> = page.backgrounds().collect();
    assert_eq!(choices.len(), 2);
    assert_eq!(choices[0].image, cover);
    assert!(choices[0].video.is_none());
    assert_eq!(page.background().unwrap().image, choices[1].image);
    assert!(page.background().unwrap().video.is_some());
}

#[test]
fn launcher_rejects_invalid_envelopes_and_oversized_json() {
    let mut oversized = br#"{"retcode":0,"data":{}}"#.to_vec();
    oversized.resize(LAUNCHER_JSON_LIMIT as usize + 1, b' ');
    for bytes in [
        br#"{"retcode":1,"data":{}}"#.to_vec(),
        br#"{"retcode":0,"data":[]}"#.to_vec(),
        oversized,
    ] {
        let transport = Mock::default();
        transport.replies.borrow_mut().push_back(bytes);
        assert!(matches!(
            launcher(&transport, Game::Zenless),
            Err(Error::InvalidReply("getGameContent"))
        ));
    }
}

#[test]
fn official_catalogs_accept_only_first_party_icons() {
    let data = json!({
        "all_avatar":[{"name":" Hero ","icon":"https://act-webstatic.mihoyo.com/a.png"}],
        "all_weapon":[{"name":"Weapon","icon":"https://act-webstatic.mihoyo.com.evil.test/w.png"}],
        "avatar":[{"item_name":"Visitor","icon_url":"https://act-webstatic.mihoyo.com/b.png"}],
        "equipment":[{"item_name":"Cone","icon_url":"https://act-webstatic.mihoyo.com/c.png"}]
    });
    let transport = Mock::default();
    transport.reply(data.clone());
    transport.reply(data);
    let genshin = icons(&transport, Game::Genshin).unwrap();
    assert_eq!(genshin.len(), 1);
    assert!(genshin.contains_key("Hero"));
    let rail = icons(&transport, Game::StarRail).unwrap();
    assert!(rail.contains_key("Visitor") && rail.contains_key("Cone"));
    assert!(icons(&transport, Game::Zenless).is_none());
    assert_eq!(
        transport.urls.into_inner(),
        [
            "https://api-takumi.mihoyo.com/event/platsimulator/config?gids=2&game=hk4e",
            "https://api-takumi.mihoyo.com/event/rpgsimulator/config?game=hkrpg",
        ]
    );
}

#[test]
fn launcher_only_games_use_their_own_id_and_directory_status() {
    let transport = Mock::default();
    let cases = [
        (LauncherGame::Honkai3, "osvnlOc0S8", "bh3_cn"),
        (LauncherGame::PetitPlanet, "ERYDdvf0w8", "hyg_cn"),
        (LauncherGame::NexusAnima, "m8TGERqknS", "abc_cn"),
    ];
    let games: Vec<_> = cases
        .iter()
        .map(|(game, id, _)| {
            let status = if *game == LauncherGame::NexusAnima {
                "LAUNCHER_GAME_DISPLAY_STATUS_RESERVATION_ENABLED"
            } else {
                "LAUNCHER_GAME_DISPLAY_STATUS_AVAILABLE"
            };
            json!({"id":id,"display_status":status,"display":{"icon":{"url":game.key()}}})
        })
        .collect();
    transport.reply(json!({"games":games}));
    let directory = Launcher::directory(&transport).unwrap();
    assert_eq!(transport.urls.borrow().len(), 1);
    assert_eq!(directory.available(LauncherGame::Genshin), None);
    for (game, id, biz) in cases {
        assert_eq!(game.id(), id);
        assert_eq!(game.biz(false), biz);
        assert_eq!(directory.display(game).icon, game.key());
        assert_eq!(
            directory.available(game),
            Some(game != LauncherGame::NexusAnima)
        );
        transport.reply(json!({"content":{"game":{"id":id},"posts":[{"title":game.title()}]}}));
        let page = launcher(&transport, game).unwrap();
        assert_eq!(page.posts().next().unwrap().title, game.title());
        assert!(
            transport
                .urls
                .borrow()
                .iter()
                .any(|url| url.ends_with(&format!("&game_id={id}")))
        );
    }
    assert_eq!(
        media_ext(
            "https://launcher-webstatic.hoyoverse.com/launcher-public/logo.png",
            false
        ),
        Some("png")
    );
    assert_eq!(
        media_ext(
            "https://launcher-webstatic.hoyoverse.com.example.org/launcher-public/logo.png",
            false
        ),
        None
    );
}
