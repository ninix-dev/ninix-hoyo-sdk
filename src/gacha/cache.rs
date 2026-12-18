//! 从玩家明确指定的本机游戏安装读取历史页。

use super::{Error, Grant, History, Region};
use std::{
    fs::{self, Metadata, OpenOptions},
    io::{ErrorKind, Read},
    path::{Component, Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

const MAX_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ENTRIES: usize = 64;

/// 读取指定游戏和区服最新的历史页缓存。请先在游戏内打开对应历史页。
///
/// `exe` 必须是玩家授权的游戏主程序绝对路径。仅检查该安装的 `webCaches`
/// 及其一级数字版本目录，最多检查 64 个目录项，最多读取 64 MiB 的文件。
/// 最新文件无有效页面时直接返回错误，不回退到旧文件。
pub fn read(exe: &Path, history: History, region: Region) -> Result<Grant, Error> {
    read_install(exe, history, Some(region), &mut None)
}

/// 自动识别发行区。原神按主程序文件名区分国服和国际服，
/// 星穹铁道和绝区零以缓存中最后一个完整的对应历史页为准。
pub fn read_auto(exe: &Path, history: History) -> Result<Grant, Error> {
    read_install(exe, history, None, &mut None)
}

/// 只识别安装文件名，供宿主从已登记的游戏中选择，不访问磁盘。
pub fn matches_install(exe: &Path, history: History) -> bool {
    installation(exe, history).is_ok()
}

struct Stamp {
    path: PathBuf,
    len: u64,
    modified: SystemTime,
    read: Instant,
}

/// 供宿主轮询历史页。仅记录文件状态和要排除的旧授权，不缓存游戏文件内容。
pub struct Watcher {
    exe: PathBuf,
    history: History,
    region: Option<Region>,
    previous: Option<Grant>,
    last: Option<Stamp>,
}

impl Watcher {
    /// `region` 为 `None` 时按 [`read_auto`] 的规则识别发行区。构造时不访问文件系统。
    pub fn new(
        exe: &Path,
        history: History,
        region: Option<Region>,
        previous: Option<Grant>,
    ) -> Self {
        Self {
            exe: exe.to_owned(),
            history,
            region,
            previous,
            last: None,
        }
    }

    /// 在工作线程检查一次。返回 `None` 表示尚未出现新授权，调用方可取消或稍后再检查。
    pub fn poll(&mut self) -> Result<Option<Grant>, Error> {
        match read_install(&self.exe, self.history, self.region, &mut self.last) {
            Ok(grant)
                if self
                    .previous
                    .as_ref()
                    .is_some_and(|old| grant.same_key(old)) =>
            {
                Ok(None)
            }
            Ok(grant) => Ok(Some(grant)),
            Err(Error::CacheNotFound | Error::PageNotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

fn read_install(
    exe: &Path,
    history: History,
    region: Option<Region>,
    last: &mut Option<Stamp>,
) -> Result<Grant, Error> {
    let (folder, fixed) = installation(exe, history)?;
    if fixed.is_some() && region.is_some() && fixed != region {
        return Err(Error::InvalidInstall);
    }
    let base = cache_root(exe, folder)?;
    let mut latest = candidate(&base)?;
    let entries = fs::read_dir(&base).map_err(|_| Error::CacheIo)?;
    for (index, entry) in entries.enumerate() {
        // 超限时不能确定最新来源，拒绝使用枚举到的部分结果。
        if index >= MAX_ENTRIES {
            return Err(Error::CacheTooLarge);
        }
        let entry = entry.map_err(|_| Error::CacheIo)?;
        let name = entry.file_name();
        let Some(version) = name.to_str() else {
            continue;
        };
        if !version
            .split('.')
            .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        {
            continue;
        }
        let dir = entry.path();
        if metadata(&dir)?.is_some_and(|m| m.is_dir()) {
            latest = latest.max(candidate(&dir)?);
        }
    }
    let (_, path) = latest.ok_or(Error::CacheNotFound)?;
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        };
        options
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(&path).map_err(|_| Error::CacheIo)?;
    let meta = file.metadata().map_err(|_| Error::CacheIo)?;
    if !meta.is_file() || is_link(&meta) {
        return Err(Error::InvalidInstall);
    }
    if meta.len() > MAX_BYTES {
        return Err(Error::CacheTooLarge);
    }
    // Windows 仍有写入句柄时，修改时间可能延后更新。即使长度不变也定期重新检查。
    let modified = meta.modified().map_err(|_| Error::CacheIo)?;
    if last.as_ref().is_some_and(|old| {
        old.path == path
            && old.modified == modified
            && old.len == meta.len()
            && old.read.elapsed() < Duration::from_secs(5)
    }) {
        return Err(Error::PageNotFound);
    }
    // 游戏可能在读取期间追加数据，多取一个字节以识别超限，避免解析截断的页面。
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::CacheIo)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(Error::CacheTooLarge);
    }
    *last = Some(Stamp {
        path,
        len: meta.len(),
        modified,
        read: Instant::now(),
    });
    Grant::from_snapshot(&bytes, history, region.or(fixed))
}

/// 在阻塞线程读取指定安装的最新缓存，不占用异步执行器。
#[cfg(feature = "http")]
pub async fn read_async(exe: &Path, history: History, region: Region) -> Result<Grant, Error> {
    let exe = exe.to_owned();
    tokio::task::spawn_blocking(move || read(&exe, history, region))
        .await
        .map_err(|_| Error::CacheIo)?
}

/// 立即检查指定安装的本地缓存，之后每秒检查一次，不发送网络请求。
/// 传入 `previous` 可忽略旧授权。丢弃返回的 `Future` 即可停止等待。
#[cfg(feature = "http")]
pub async fn wait_for_page(
    exe: &Path,
    history: History,
    region: Region,
    previous: Option<&Grant>,
    timeout: std::time::Duration,
) -> Result<Grant, Error> {
    let wait = async {
        let mut watcher = Watcher::new(exe, history, Some(region), previous.cloned());
        loop {
            let (result, next) = tokio::task::spawn_blocking(move || (watcher.poll(), watcher))
                .await
                .map_err(|_| Error::CacheIo)?;
            if let Some(grant) = result? {
                return Ok(grant);
            }
            watcher = next;
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    };
    tokio::time::timeout(timeout, wait)
        .await
        .map_err(|_| Error::Timeout)?
}

fn installation(exe: &Path, history: History) -> Result<(&'static str, Option<Region>), Error> {
    let name = exe
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or(Error::InvalidInstall)?;
    match (history, name.to_ascii_lowercase().as_str()) {
        (History::Genshin | History::Beyond, "yuanshen.exe") => {
            Ok(("YuanShen_Data", Some(Region::China)))
        }
        (History::Genshin | History::Beyond, "genshinimpact.exe") => {
            Ok(("GenshinImpact_Data", Some(Region::Global)))
        }
        (History::StarRail, "starrail.exe" | "honkaistarrail.exe") => Ok(("StarRail_Data", None)),
        (History::Zenless, "zenlesszonezero.exe") => Ok(("ZenlessZoneZero_Data", None)),
        _ => Err(Error::InvalidInstall),
    }
}

fn cache_root(exe: &Path, folder: &str) -> Result<PathBuf, Error> {
    let name = exe
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or(Error::InvalidInstall)?;
    let raw = exe.as_os_str().as_encoded_bytes();
    if !exe.is_absolute() || raw.starts_with(b"//") || !raw.ends_with(name.as_bytes()) {
        return Err(Error::InvalidInstall);
    }
    #[cfg(windows)]
    if !local_drive(exe) {
        return Err(Error::InvalidInstall);
    }
    let mut path = PathBuf::new();
    let parent = exe.parent().ok_or(Error::InvalidInstall)?;
    for part in parent.components() {
        match part {
            Component::Prefix(_) | Component::RootDir => path.push(part),
            Component::Normal(dir) => {
                #[cfg(windows)]
                {
                    // 禁止嵌入盘符、数据流和 Windows 会重新解释的目录名。
                    let bytes = dir.as_encoded_bytes();
                    if bytes.contains(&b':')
                        || bytes.contains(&b'/')
                        || matches!(bytes.last(), Some(b' ' | b'.'))
                    {
                        return Err(Error::InvalidInstall);
                    }
                }
                path.push(dir);
                if !metadata(&path)?.is_some_and(|m| m.is_dir()) {
                    return Err(Error::InvalidInstall);
                }
            }
            _ => return Err(Error::InvalidInstall),
        }
    }
    if !metadata(exe)?.is_some_and(|m| m.is_file()) {
        return Err(Error::InvalidInstall);
    }
    for name in [folder, "webCaches"] {
        path.push(name);
        if !metadata(&path)?.is_some_and(|m| m.is_dir()) {
            return Err(Error::CacheNotFound);
        }
    }
    Ok(path)
}

#[cfg(windows)]
fn local_drive(exe: &Path) -> bool {
    use std::path::Prefix;
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;

    let Some(Component::Prefix(prefix)) = exe.components().next() else {
        return false;
    };
    let (Prefix::Disk(drive) | Prefix::VerbatimDisk(drive)) = prefix.kind() else {
        return false;
    };
    let root = [drive as u16, b':' as u16, b'\\' as u16, 0];
    // root 保存以空字符结尾的 UTF-16 盘符根路径，传入的指针在调用期间始终有效。
    // 盘符也可能映射到网络共享，仅接受可移动磁盘和固定磁盘。
    matches!(unsafe { GetDriveTypeW(root.as_ptr()) }, 2 | 3)
}

fn is_link(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    meta.is_symlink()
}

fn metadata(path: &Path) -> Result<Option<Metadata>, Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) if is_link(&meta) => Err(Error::InvalidInstall),
        Ok(meta) => Ok(Some(meta)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(Error::CacheIo),
    }
}

fn candidate(dir: &Path) -> Result<Option<(SystemTime, PathBuf)>, Error> {
    let mut path = dir.to_owned();
    for name in ["Cache", "Cache_Data"] {
        path.push(name);
        if !metadata(&path)?.is_some_and(|m| m.is_dir()) {
            return Ok(None);
        }
    }
    path.push("data_2");
    let Some(meta) = metadata(&path)? else {
        return Ok(None);
    };
    if !meta.is_file() {
        return Err(Error::InvalidInstall);
    }
    Ok(Some((meta.modified().map_err(|_| Error::CacheIo)?, path)))
}
