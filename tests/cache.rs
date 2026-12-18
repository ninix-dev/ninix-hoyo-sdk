use ninix_hoyo_sdk::gacha::{Error, Grant, History, Region, cache};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};
use tempfile::TempDir;

const PAGE: &[u8] =
    b"\xff\0https://webstatic.mihoyo.com/hk4e/event/e20190909gacha-v3/index.html?authkey=fixture\0";

fn install() -> (TempDir, PathBuf, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    // 某些系统的临时目录本身是符号链接，测试从真实目录开始。
    let root = temp.path().canonicalize().unwrap();
    let exe = root.join("YuanShen.exe");
    fs::write(&exe, b"fixture").unwrap();
    (temp, exe, root.join("YuanShen_Data/webCaches"))
}

fn put(base: &Path, bytes: &[u8]) -> PathBuf {
    let dir = base.join("Cache/Cache_Data");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("data_2");
    fs::write(&file, bytes).unwrap();
    file
}

fn read(exe: &Path) -> Result<Grant, Error> {
    cache::read(exe, History::Genshin, Region::China)
}

#[cfg(feature = "http")]
#[tokio::test]
async fn stops_waiting_when_the_game_appends_a_build_tagged_page() {
    use ninix_hoyo_sdk::gacha::Pager;
    use std::io::Write;
    let (_temp, exe, base) = install();
    let path = put(&base.join("5.8.0.1"), PAGE);
    let previous = read(&exe).unwrap();
    let mut writer = fs::OpenOptions::new().append(true).open(&path).unwrap();
    let fresh = cache::wait_for_page(
        &exe,
        History::Genshin,
        Region::China,
        Some(&previous),
        Duration::from_secs(5),
    );
    let game = async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        writer.write_all(b"0/0/https://webstatic.mihoyo.com/hk4e/event/e20190909gacha-df01aea2/index.html?authkey=new-demo#/log\0").unwrap();
        writer.flush().unwrap();
    };
    let (grant, ()) = tokio::join!(fresh, game);
    let request = Pager::new(grant.unwrap()).request().unwrap();
    assert!(request.expose_url().contains("authkey=new-demo"));
    assert_eq!(request.page, 1);
}

#[cfg(feature = "http")]
#[tokio::test]
async fn waiting_has_a_deadline_and_rejects_wrong_installations_immediately() {
    let (_temp, exe, _base) = install();
    let wait =
        |game| cache::wait_for_page(&exe, game, Region::China, None, Duration::from_millis(300));
    assert_eq!(
        wait(History::StarRail).await.unwrap_err(),
        Error::InvalidInstall
    );
    assert_eq!(wait(History::Genshin).await.unwrap_err(), Error::Timeout);
}

#[test]
fn watcher_skips_an_unchanged_grant_and_checks_only_its_history() {
    let (_temp, exe, base) = install();
    let mut watcher = cache::Watcher::new(&exe, History::Genshin, None, None);
    assert!(watcher.poll().unwrap().is_none());
    put(&base, PAGE);
    let previous = watcher.poll().unwrap().unwrap();
    assert!(watcher.poll().unwrap().is_none());
    let mut renew = cache::Watcher::new(&exe, History::Genshin, None, Some(previous));
    let event = "https://webstatic.mihoyo.com/hk4e/event/";
    let old = format!("{event}e20190909gacha-v3/index.html?authkey=fixture&timestamp=2026\0");
    let ode = format!("{event}e20250716gacha/index.html?authkey=ode\0");
    put(&base, format!("{old}{ode}").as_bytes());
    assert!(renew.poll().unwrap().is_none());
    assert!(
        cache::read_auto(&exe, History::Beyond)
            .unwrap()
            .same_key(&Grant::parse(ode.trim_end_matches('\0')).unwrap())
    );
    let fresh = format!("{event}e20190909gacha-df01aea2/index.html?authkey=fresh");
    put(&base, format!("{old}{ode}{fresh}\0").as_bytes());
    assert!(
        renew
            .poll()
            .unwrap()
            .unwrap()
            .same_key(&Grant::parse(&fresh).unwrap())
    );
}

#[test]
fn reads_only_the_selected_installation_and_game() {
    let (_first, exe, base) = install();
    let (_second, other, _) = install();
    put(&base, PAGE);
    let grant = read(&exe).unwrap();
    assert_eq!(grant.history(), History::Genshin);
    assert_eq!(grant.region(), Region::China);
    assert_eq!(read(&other).err(), Some(Error::CacheNotFound));
    for (history, region) in [
        (History::Genshin, Region::Global),
        (History::Beyond, Region::Global),
        (History::StarRail, Region::China),
        (History::Zenless, Region::China),
    ] {
        assert_eq!(
            cache::read(&exe, history, region).err(),
            Some(Error::InvalidInstall)
        );
    }
}

#[test]
fn uses_matching_game_data_folders() {
    let (_temp, exe, _) = install();
    let root = exe.parent().unwrap();
    for (name, folder, history, region, page) in [
        (
            "GenshinImpact.exe",
            "GenshinImpact_Data",
            History::Beyond,
            Region::Global,
            "https://gs.hoyoverse.com/genshin/event/e20250716gacha",
        ),
        (
            "StarRail.exe",
            "StarRail_Data",
            History::StarRail,
            Region::China,
            "https://webstatic.mihoyo.com/hkrpg/event/e20211215gacha",
        ),
        (
            "HonkaiStarRail.exe",
            "StarRail_Data",
            History::StarRail,
            Region::Global,
            "https://gs.hoyoverse.com/hkrpg/event/e20211215gacha",
        ),
        (
            "ZenlessZoneZero.exe",
            "ZenlessZoneZero_Data",
            History::Zenless,
            Region::China,
            "https://webstatic.mihoyo.com/nap/event/e20230424gacha",
        ),
    ] {
        let game = root.join(name);
        fs::write(&game, b"fixture").unwrap();
        let base = root.join(folder).join("webCaches/1.2.3");
        put(
            &base,
            format!("{page}-a1b2c3d4/index.html?authkey=fixture\0").as_bytes(),
        );
        let grant = cache::read(&game, history, region).unwrap();
        assert_eq!(grant.history(), history);
        assert_eq!(grant.region(), region);
        assert!(cache::matches_install(&game, history));
        assert!(grant.same_key(&cache::read_auto(&game, history).unwrap()));
    }
    assert_eq!(
        read(&root.join("GenshinImpact.exe")).err(),
        Some(Error::InvalidInstall)
    );
}

#[test]
fn auto_detection_honors_client_and_last_complete_matching_page() {
    let (_temp, exe, base) = install();
    let cn = std::str::from_utf8(&PAGE[2..]).unwrap();
    let global = "https://gs.hoyoverse.com/genshin/event/e20190909gacha?authkey=foreign";
    put(&base, format!("{cn}\0{global}\0").as_bytes());
    assert_eq!(
        cache::read_auto(&exe, History::Genshin).unwrap().region(),
        Region::China
    );
    let rail = exe.with_file_name("StarRail.exe");
    fs::write(&rail, b"fixture").unwrap();
    let root = exe.with_file_name("StarRail_Data/webCaches");
    let cn = "https://webstatic.mihoyo.com/hkrpg/event/e20211215gacha?authkey=china";
    let global = "https://gs.hoyoverse.com/hkrpg/event/e20211215gacha?authkey=global";
    for (one, two, region) in [(cn, global, Region::Global), (global, cn, Region::China)] {
        put(&root, format!("{one}\0{two}\0").as_bytes());
        assert_eq!(
            cache::read_auto(&rail, History::StarRail).unwrap().region(),
            region
        );
    }
}

#[test]
fn newest_file_wins_even_when_it_has_no_page() {
    let (_temp, exe, base) = install();
    let flat = put(&base, PAGE);
    let version = put(&base.join("1.2.3"), b"no page");
    let set_time = |path: &Path, seconds| {
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds))
            .unwrap();
    };
    set_time(&flat, 1_700_000_000);
    set_time(&version, 1_700_000_100);
    assert_eq!(read(&exe).err(), Some(Error::PageNotFound));
    set_time(&flat, 1_700_000_200);
    assert!(read(&exe).is_ok());
}

#[test]
fn ignores_unrelated_and_nested_directories() {
    let (_temp, exe, base) = install();
    put(&base.join("unrelated"), PAGE);
    put(&base.join("1.2/3.4"), PAGE);
    assert_eq!(read(&exe).err(), Some(Error::CacheNotFound));
}

#[test]
fn rejects_relative_missing_and_incorrect_executables() {
    let (_temp, exe, _) = install();
    let launcher = exe.with_file_name("launcher.exe");
    fs::write(&launcher, b"fixture").unwrap();
    let mut traversal = exe.with_file_name("child");
    fs::create_dir(&traversal).unwrap();
    let sep = std::path::MAIN_SEPARATOR;
    traversal
        .as_mut_os_string()
        .push(format!("{sep}..{sep}YuanShen.exe"));
    for path in [
        PathBuf::from("YuanShen.exe"),
        launcher,
        exe.with_file_name("missing/YuanShen.exe"),
        traversal,
    ] {
        assert_eq!(read(&path).err(), Some(Error::InvalidInstall));
    }
}

#[cfg(windows)]
#[test]
fn rejects_network_and_device_prefixes() {
    for name in [
        r"\\fixture.invalid\share\YuanShen.exe",
        r"\\?\UNC\fixture.invalid\share\YuanShen.exe",
        r"\\.\fixture\YuanShen.exe",
    ] {
        assert_eq!(read(Path::new(name)).err(), Some(Error::InvalidInstall));
    }
}

#[test]
fn bounds_directory_enumeration_and_file_size() {
    let (_temp, exe, base) = install();
    let page = put(&base, b"");
    fs::File::create(&page)
        .unwrap()
        .set_len(64 * 1024 * 1024 + 1)
        .unwrap();
    assert_eq!(read(&exe).err(), Some(Error::CacheTooLarge));
    fs::write(&page, PAGE).unwrap();
    for index in 0..64 {
        fs::create_dir(base.join(index.to_string())).unwrap();
    }
    assert_eq!(read(&exe).err(), Some(Error::CacheTooLarge));
}

#[cfg(unix)]
#[test]
fn rejects_links_in_the_installation_and_in_the_cache() {
    use std::os::unix::fs::symlink;
    let (_first, exe, base) = install();
    let (_second, other, other_base) = install();
    let source = put(&other_base, PAGE);
    let alias = exe.with_file_name("alias");
    symlink(other.parent().unwrap(), &alias).unwrap();
    assert_eq!(
        read(&alias.join("YuanShen.exe")).err(),
        Some(Error::InvalidInstall)
    );
    let dir = base.join("Cache/Cache_Data");
    fs::create_dir_all(&dir).unwrap();
    symlink(source, dir.join("data_2")).unwrap();
    assert_eq!(read(&exe).err(), Some(Error::InvalidInstall));
    let (_third, third, third_base) = install();
    fs::create_dir_all(&third_base).unwrap();
    symlink(other_base, third_base.join("1.2.3")).unwrap();
    assert_eq!(read(&third).err(), Some(Error::InvalidInstall));
}
