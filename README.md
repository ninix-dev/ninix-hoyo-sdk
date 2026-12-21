# ninix-hoyo-sdk 0.1.0

面向 Rust 的非官方米哈游与 HoYoverse 客户端库，[Ninix 桌面启动器](https://github.com/ninix-dev/ninix) 使用它同步抽卡记录、查询战绩和流水、获取首页资讯及处理已授权的游戏登录。

常用功能提供同步接口，可复用应用已有的网络层。抽卡模块也提供异步客户端。需要更底层的接口时，可以直接使用 [UIGF](https://github.com/UIGF-org/mihoyo-api-sdk) 生成的服务客户端、请求参数、响应模型和 DS 签名工具。

## 接入

需要 Rust 1.88 或更新版本。将仓库克隆至应用的同级目录，再在应用的 `Cargo.toml` 中声明依赖。路径相对于声明依赖的清单所在目录。

```sh
git clone https://github.com/ninix-dev/ninix-hoyo-sdk.git
```

```toml
[dependencies]
ninix-hoyo-sdk = { path = "../ninix-hoyo-sdk" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

| Cargo 特性 | 用途 |
| --- | --- |
| 默认 | 同时开启 `http` 和 `uigf` |
| `http` | 基于 Tokio 和 reqwest 的抽卡请求、进度回调、等待游戏历史页刷新 |
| `uigf` | 启动器、Sophon、游戏账号、战绩、社区等 50 个服务及 DS 工具，服务清单由 `SERVICES_JSON` 导出。同时启用 `records` |
| `default-features = false` | 包含 `gacha` 的同步接口、`catalog`、`ledger` 和 `launch`，可由应用接管网络层 |

## 桌面应用接入

Ninix 使用 `default-features = false, features = ["uigf"]`，在工作线程通过 `Transport` 复用现有 HTTPS 传输。实现方需要限制超时和响应大小，禁用重定向、自动附加会话以及包含完整地址或请求体的日志。

| 模块 | 应用调用方式 |
| --- | --- |
| `gacha` | `cache::Watcher::poll` 等待已获许可的安装出现新页面。`Grant::parse` 识别官方历史页链接和 `Grant::expose_for_storage` 返回的授权地址。`Pager::remember` 按 UID 注册已有记录，`fetch_next` 处理一页，`finish` 交付已完成的结果 |
| `catalog` | `launcher` 返回首页、轮播、公告和多组官方背景，`icons` 返回公开图鉴。媒体下载和本地缓存由宿主控制 |
| `ledger` | `Session::parse` 校验服务中心链接，`uid` 确认账号，`load` 查询所选类别，`next_cursor` 计算续页位置 |
| `records` | `Session::parse` 分离战绩与启动授权。`public_profile`、`roles`、`record` 分别查询公开资料、绑定角色和战绩或札记。战绩接口按需调用底层 `ds`，使用该业务的固定签名配置。直接使用生成客户端时仍需自行配置签名 |
| `launch` | `Session::authorize` 使用独立的 HTTPS POST 回调。宿主先确认启动权限并校验和锁定游戏程序，负责取消检查及续期结果的加密保存。一次性启动参数只交给本次选中的游戏 |

`Launcher::backgrounds()` 按官方顺序列出当前游戏的可用版本背景。每组的海报、视频、图层和版本链接应配套使用。只需默认背景时，`Launcher::background()` 优先返回带视频的一组，没有视频时返回首组。游戏目录封面可从 `launcher.display(game).background` 单独读取。不同游戏和版本的背景数量可能不同。

战绩、历史、流水、图鉴和头像请求可用 `checked_get` 校验地址和请求头。只有指定的战绩与绑定接口允许携带登录会话。启动器首页使用独立的公开传输。每次调用 `fetch_next` 前按 `Pager::delay` 等待并检查取消状态，更新进度时可读取 `progress` 和 `retries`。宿主可随时丢弃尚未完成的查询。

打开国服战绩页时，宿主在首次导航前将 WebView2 的 `UserAgent` 设为 `records::user_agent()`，为指定的米游社顶层战绩页注册客户端回调。用 `getHTTPRequestHeaders` 提供战绩设备信息，收到 `getDS` 或 `getDS2` 时将方法名和原始 `payload` 交给 `records::web_bridge_ds`，再把结果传回页面。请保留网页生成的签名。`records::web_record_ds` 可为缺少签名的受信请求提供兼容处理。脚本不接收登录令牌。米游社网页登录保留浏览器默认 UA。

宿主可将已注册的 `records::Device` 传给 `records::record_with_device`。原生战绩、便笺和月报使用该设备的 ID、指纹、型号、名称、系统版本和对应的 UA。绑定角色和公开资料不携带设备信息。使用 `records::record` 或传入 `None` 时，战绩和绳网月报仅使用登录会话中成对的 `_MHYUUID` 与 `DEVICEFP`。请分开加密保存设备资料与账号会话，避免记录原文。

`records::notes::DailyNote::parse(game, &data)` 接收 `record` 返回的便笺数据，也可以读取备份中单条战绩的 `data`。体力、每日进度和派遣使用通用字段，各游戏特有的资源在 `Details` 中。星穹铁道的 `StarRail::period_score` 只读共享周期积分，缺少上限时保留 `None`，由应用决定展示方式。`records::roster` 和 `records::Avatar::parse` 可用于关联角色总览与阵容。

战绩查询返回 5003 时，`MissingDevice` 表示缺少设备字段，可提示用户更新战绩设备指纹。`Restricted` 表示查询受限。1034、10035、10041 和 10053 对应 `Verification`。这三类错误都应保留已登录账号。验证码由官方页面决定是否弹出，例如 5003 和 10041 可能只显示风险提示。

原神的旅行者札记使用 1 至 12 的月份，星穹铁道的开拓月历和绝区零的绳网月报使用六位年月 `YYYYMM`。汇总传 `0` 查询当月，明细传具体月份。模拟宇宙和异相仲裁在一次响应中包含多个周期，危局强袭战按当期或上期分别请求。

`records` 只发送 GET 请求，不申请或提交验证码，也不会自动重试。用户主动选择查看时，宿主打开对应的米游社官方页面，由用户按页面提示操作。用户返回并刷新时，宿主用同一份设备信息再次查询战绩。

## 查询抽卡记录

以下示例由应用传入玩家选定的游戏主程序绝对路径。游戏里已打开历史页时，SDK 会立即读取。页面尚未出现时，`wait_for_page` 每秒检查一次，直到找到页面或超时。该方法只读本地文件，调用 `Client` 才会发送网络请求。

```rust,no_run
use ninix_hoyo_sdk::gacha::{cache, Client, Error, History, Log, Pager, Region};
use std::{path::Path, time::Duration};

async fn update(exe: &Path, previous: Option<&Log>) -> Result<Log, Error> {
    let grant = cache::wait_for_page(
        exe, History::Genshin, Region::China, None, Duration::from_secs(60),
    ).await?;
    let pager = match previous {
        Some(log) => Pager::incremental(
            grant, log.account, log.draws.iter().map(|draw| (draw.pool, draw.id)),
        )?,
        None => Pager::new(grant),
    };
    Client::new()?.sync_with_progress(pager, |pool, page| {
        println!("卡池 {pool}，第 {page} 页");
    }).await
}
```

增量查询只返回新增行。请把上次保存的完整记录作为输入，在成功后按账号、查询卡池和记录 ID 合并。首次遇到已有记录时仍会处理完整页，然后进入下一个卡池。若历史库有缺口，使用 `Pager::incremental(grant, account, [])` 固定账号并重新查询全部可用历史。官方接口的保留期限决定了能找回的范围。

要一次性读取可直接调用 `Client::from_install`。已有官方历史页可用 `Grant::from_page`，已有合法的未编码临时授权可用 `Grant::from_key`。`Error::Expired` 表示需要刷新历史页。传入旧授权的引用作为 `wait_for_page` 的第四个参数，可以忽略同一临时授权。应用可以随时丢弃异步任务来停止后续轮询和查询。

| `History` | 页面 | 查询卡池 | 每页条数 |
| --- | --- | --- | --- |
| `Genshin` | 原神祈愿 | 100、200、301、302、500，400 归入 301 查询 | 20 |
| `Beyond` | 千星奇域颂愿 | 1000、2000 | 5 |
| `StarRail` | 星穹铁道跃迁 | 1、2、11、12、21、22，联动使用 `getLdGachaLog` | 20 |
| `Zenless` | 绝区零调频 | 1、2、3、5、102、103，使用 `real_gacha_type` | 20 |

四类均区分 `Region::China` 和 `Region::Global`。`Draw::raw` 保留原始行字段，`pool` 表示查询卡池，`raw_pool` 表示响应中的原始类型。记录 ID 使用 `u64`。与 JavaScript 交换数据时请先把 ID 转为十进制字符串，以免精度丢失。

## 使用 UIGF 客户端

以下代码展示国服启动器的基础信息查询。底层客户端由调用方指定可信服务地址和参数，服务所需的登录授权、签名配置及业务错误处理也由调用方负责。

```rust,no_run
use ninix_hoyo_sdk::{azure_core, launcher::cn::CnLauncherClient};

async fn launcher_info() -> azure_core::Result<()> {
    let client = CnLauncherClient::with_no_credential("https://hyp-api.mihoyo.com", None)?;
    let metadata = client.get_cn_launcher_metadata_api_client();
    let response = metadata.get_all_game_basic_info("jGHBHlcOq1", "zh-cn", None).await?;
    let _game_info = response.into_model()?;
    Ok(())
}
```

用 `cargo doc --no-deps --open` 查看 `game`、`launcher`、`community`、`ds` 等模块。`ninix_hoyo_sdk::game` 与 `ninix_hoyo_sdk::uigf::game` 是同一套接口。

## 本地读取、网络与隐私

- 只读取调用方选定安装下的 `webCaches/Cache/Cache_Data/data_2` 和一级数字版本目录内的对应文件。取最新文件，按字节从后往前查找对应游戏的官方历史页。支持无后缀、`-v3`、`-df01aea2` 等构建标签。Windows 允许游戏同时读写，拒绝网络盘、重解析点和错误主程序。最多检查 64 个目录项、读取 64 MiB。
- 高层 `gacha::Client` 根据游戏与发行区选择官方 HTTPS 地址，关闭重定向，不附带登录 Cookie。相邻页面间隔 250 毫秒，遇到限流、网络故障或 502 至 504 时最多重试两次。每页最多 8 MiB，一次同步最多 128 MiB 响应和 10 万条新增记录。
- `Grant` 和 `Request` 的调试输出不含授权。`Request::expose_url` 仅供自定义网络层使用。`Grant::expose_for_storage` 仅供宿主在核实响应 UID 后，按游戏、发行区和账号加密存储。切勿记录完整地址。`Log` 和 `Draw::raw` 含玩家数据，存储和展示前请取得玩家同意。SDK 无常驻监听、数据库写入或自动上报。
- `AccountMismatch`、`InvalidCursor` 和 `InvalidResponse` 均应终止本次同步。所有卡池都为空且响应无法确认 UID 时返回 `Empty`。离线测试只使用合成数据与回环服务，真实服务可用性会受版本及区域影响。

## 开发与验证

```sh
cargo test --locked
cargo test --locked --no-default-features
cargo run --locked --no-default-features --example offline
cargo run --locked --example clients
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
```

两个示例都不会访问在线接口。`offline` 演示增量查询，`clients` 创建国服和国际服启动器客户端并显示服务地址。特性组合还可用 `cargo test --locked --no-default-features --features uigf` 和 `cargo test --locked --no-default-features --features http` 分别验证。

## 上游与许可

[UIGF Rust 客户端](https://github.com/UIGF-org/mihoyo-api-sdk/tree/7c3107f95b72e7324af966b2e8989eb8375e5fc7/generated/clients/rust) 固定在 `7c3107f95b72e7324af966b2e8989eb8375e5fc7`。导入工具调整两个内部模块的可见性、仅用于根模块的文档属性和测试引用名，并利用[中文词表](https://github.com/ninix-dev/ninix-hoyo-sdk/blob/main/tools/uigf_zh.json)翻译注释。服务清单与上游许可保留原文。

常规编译无需 Python 或上游归档。复核时请下载[该提交的源码归档](https://codeload.github.com/UIGF-org/mihoyo-api-sdk/zip/7c3107f95b72e7324af966b2e8989eb8375e5fc7)，保存为 `uigf.zip`，运行 `python tools/import_uigf.py --check uigf.zip`。工具会先验证归档 SHA-256，再对照导入结果逐文件检查。省略 `--check` 可补齐缺失文件。

项目以 **GNU GPL 第 3 版（GPL-3.0-only）** 发布，详见 [LICENSE](https://github.com/ninix-dev/ninix-hoyo-sdk/blob/main/LICENSE)。UIGF 的代码和测试保留 [MIT 许可](https://github.com/ninix-dev/ninix-hoyo-sdk/blob/main/LICENSE-UIGF)，生成器和早期代码的版权声明见 [NOTICE](https://github.com/ninix-dev/ninix-hoyo-sdk/blob/main/NOTICE)。项目与米哈游、HoYoverse 无官方隶属关系。
