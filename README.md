# ninix-hoyo-sdk

面向 Rust 应用的非官方米哈游与 HoYoverse 客户端库。

![Rust 1.88 或更高版本](https://img.shields.io/badge/Rust-1.88%2B-92502D?style=flat)
[![GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-5267A5?style=flat)](https://github.com/ninix-dev/ninix-hoyo-sdk/blob/main/LICENSE)

[快速开始](#快速开始) · [抽卡同步](#增量同步抽卡记录) · [服务清单](https://github.com/ninix-dev/ninix-hoyo-sdk/blob/main/services.json) · [反馈问题](https://github.com/ninix-dev/ninix-hoyo-sdk/issues)

[Ninix 启动器](https://github.com/ninix-dev/ninix) 通过这个库读取游戏记录。你可以在本地解析已有的战绩快照，也可以接入应用自己的网络层。SDK 不负责保存账号和查询结果。

- 同步原神祈愿、千星奇域颂愿、星穹铁道跃迁和绝区零调频记录，区分国服与国际服。
- 查询米游社绑定角色、实时便笺、挑战战绩和月报，读取服务中心流水。
- 获取启动器公告、轮播图和各版本背景，处理用户授权的游戏登录。

## 快速开始

准备 Rust 1.88 或更高版本。在同一父目录下克隆 SDK 并创建示例项目。接入已有项目时，按该项目的 `Cargo.toml` 所在位置调整依赖路径。

```sh
git clone https://github.com/ninix-dev/ninix-hoyo-sdk.git
cargo new --bin note-demo
cd note-demo
```

在 `Cargo.toml` 的 `[dependencies]` 下添加以下两行。

```toml
ninix-hoyo-sdk = { path = "../ninix-hoyo-sdk" }
serde_json = "1"
```

将 `src/main.rs` 替换为下面的代码。示例使用虚构的原神便笺数据，无需安装游戏或登录账号。

```rust
use ninix_hoyo_sdk::Game;
use ninix_hoyo_sdk::records::{Error, notes::DailyNote};
use serde_json::json;

fn main() -> Result<(), Error> {
    let data = json!({"current_resin": 120, "max_resin": 200});
    let note = DailyNote::parse(Game::Genshin, &data)?;
    if let Some(resin) = note.energy {
        println!("当前原粹树脂为 {}", resin.current);
    }
    Ok(())
}
```

运行 `cargo run`，应看到「当前原粹树脂为 120」。接入在线查询时，把示例中的 `data` 换成 `records::record` 查询 `Query::Notes` 返回的对象。缺少体力字段时，`note.energy` 为 `None`，体力为零时仍有进度数据。

## 增量同步抽卡记录

以下函数在 Tokio 运行时中调用。取得玩家许可后，传入国服原神主程序的绝对路径。玩家在游戏内打开祈愿历史页后，`wait_for_page` 从本地缓存读取临时授权，`Client` 再向官方接口请求记录。

```rust,no_run
use ninix_hoyo_sdk::gacha::{Client, Error, History, Log, Pager, Region, cache};
use std::{path::Path, time::Duration};

async fn update(exe: &Path, previous: Option<&Log>) -> Result<Log, Error> {
    let grant = cache::wait_for_page(
        exe, History::Genshin, Region::China, None, Duration::from_secs(60),
    ).await?;
    let pager = match previous {
        None => Pager::new(grant),
        Some(log) => Pager::incremental(
            grant, log.account, log.draws.iter().map(|draw| (draw.pool, draw.id)),
        )?,
    };
    Client::new()?.sync(pager).await
}
```

首次同步传 `None`。以后传入该账号已保存的完整记录，成功后按账号、`pool` 和 `id` 合并新增行。账号由历史类型、发行区和 UID 共同确定。`pool` 是查询卡池，`raw_pool` 保留原始类型。例如原神 400 和 301 共用 301 查询。

增量同步遇到已有记录时会读完当前页，再切换到下一个卡池。需要补齐缺口时，用 `Pager::incremental(grant, account, [])` 重新查询该账号仍可获取的全部记录。与 JavaScript 交换数据时，将 `u64` 记录 ID 转为十进制字符串以免丢失精度。

授权过期时提示玩家重新打开历史页。遇到 `AccountMismatch`、`InvalidCursor` 或 `InvalidResponse` 时终止本次同步。不要记录完整请求地址、Cookie 或启动参数。

## 模块与特性

默认启用 `http` 和 `uigf`。Ninix 使用 `default-features = false, features = ["uigf"]`，由应用实现 `Transport` 并在工作线程发起请求。

| 模块 | 所需特性 | 主要入口 |
| --- | --- | --- |
| `gacha` | 无 | `cache::Watcher` 轮询本地历史页，`Pager` 分页并核对 UID |
| `gacha::Client` | `http` | `from_install` 全量查询，`sync_with_progress` 报告卡池和页码 |
| `records` | `uigf` | `roles` 查询绑定角色，`record` 查询战绩，`notes::DailyNote` 解析便笺 |
| `checkin` | `uigf` | `calendar` 读取国服公开奖励，`CheckIn::status` 查询角色进度，`CheckIn::sign` 手动签到 |
| `catalog` | 无 | `launcher` 读取首页内容，`icons` 获取公开图鉴 |
| `ledger` | 无 | `Session::uid` 确认账号，`Session::load` 查询流水，`next_cursor` 续页 |
| `launch` | 无 | `Session::authorize` 通过独立的 HTTPS POST 回调获取一次性启动参数 |
| `uigf` | `uigf` | 生成的服务客户端、请求与响应模型和 DS 签名工具 |

在 SDK 仓库运行 `cargo doc --locked --no-deps --open` 查看 API 文档。参考[离线增量同步](https://github.com/ninix-dev/ninix-hoyo-sdk/blob/main/examples/offline.rs)和[创建启动器客户端](https://github.com/ninix-dev/ninix-hoyo-sdk/blob/main/examples/clients.rs)两个可运行示例。

### 接入应用的网络层

国服签到单独接收发送 `checkin::Request` 的回调。使用 HTTPS，禁用自动重定向、自动附加 Cookie 和写请求重试。仅在用户确认角色并主动签到后调用 `sign`，传入北京时间的日期。遇到验证时引导用户访问 `checkin::official_page`，返回后通过 `status` 确认。

- 实现 `Transport` 时设置超时和响应大小上限，禁用重定向及自动附加的 Cookie。用 `checked_get` 校验战绩、历史、流水、图鉴和头像请求。启动器首页单独使用公开传输。
- 手动分页时，每次调用 `Pager::fetch_next` 前按 `Pager::delay` 等待并检查取消状态。全部完成后用 `finish` 取回结果。
- 获取背景时，用 `Launcher::backgrounds()` 逐组读取同一版本的海报、视频和图层。`background()` 优先选取带视频的一组，没有视频时返回首组。
- 用 `records::Session::parse` 分离战绩和启动授权。已注册的设备资料可传给 `record_with_device`。遇到 `MissingDevice`、`Restricted` 或 `Verification` 时保留账号，让用户按官方页面提示处理后再刷新。
- 仅在用户确认启动且应用已校验并锁定目标程序后调用 `launch::Session::authorize`。加密保存续期结果，一次性参数只交给本次选中的游戏。

### 查询启动器信息

启用 `uigf` 后，`ninix_hoyo_sdk::SERVICES_JSON` 提供服务清单。下面的示例使用生成的客户端读取国服游戏列表。直接调用底层接口时，由应用选择可信服务地址，按业务需要配置授权和签名，并检查响应中的业务错误。

```rust,no_run
use ninix_hoyo_sdk::{
    azure_core, launcher::cn::CnLauncherClient, models::LauncherResponseGameBasicInfo,
};

async fn launcher_info() -> azure_core::Result<LauncherResponseGameBasicInfo> {
    let client = CnLauncherClient::with_no_credential("https://hyp-api.mihoyo.com", None)?;
    let metadata = client.get_cn_launcher_metadata_api_client();
    let response = metadata
        .get_all_game_basic_info("jGHBHlcOq1", "zh-cn", None)
        .await?;
    response.into_model()
}
```

## 开发与验证

在 SDK 仓库根目录运行以下命令。两个示例都不会请求在线游戏服务。

```sh
cargo test --locked
cargo test --locked --no-default-features
cargo test --locked --no-default-features --features uigf
cargo run --locked --no-default-features --example offline
cargo run --locked --example clients
```

提交变更时请附上所用的 Cargo 特性和测试结果。复现问题时使用虚构数据。

## 许可与归属

本项目采用 [GNU GPL 第 3 版（GPL-3.0-only）](https://github.com/ninix-dev/ninix-hoyo-sdk/blob/main/LICENSE)，与米哈游、HoYoverse 无官方隶属关系。

[UIGF 生成的 Rust 客户端](https://github.com/UIGF-org/mihoyo-api-sdk/tree/7c3107f95b72e7324af966b2e8989eb8375e5fc7/generated/clients/rust)及其测试保留 [MIT 许可](https://github.com/ninix-dev/ninix-hoyo-sdk/blob/main/LICENSE-UIGF)。本仓库对生成代码做了中文注释、模块可见性和 DS 签名适配。生成器和早期代码的版权声明见 [NOTICE](https://github.com/ninix-dev/ninix-hoyo-sdk/blob/main/NOTICE)。
