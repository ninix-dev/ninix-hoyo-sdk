//! 使用合成历史页演示增量更新。不会访问游戏安装、账号或网络。
use ninix_hoyo_sdk::gacha::{Account, Error, Grant, History, Pager, Region};
use serde_json::json;

fn main() -> Result<(), Error> {
    let cache = b"\0https://webstatic.mihoyo.com/hk4e/event/e20190909gacha-a1b2c3d4/index.html?authkey=fixture&game_biz=hk4e_cn#/log\0";
    let account = Account {
        history: History::Genshin,
        region: Region::China,
        uid: 42,
    };
    let grant = Grant::from_cache(cache, account.history, account.region)?;
    let mut pager = Pager::incremental(grant, account, [(301, 101)])?;
    while let Some(request) = pager.request() {
        let list = if request.pool == 301 {
            json!([
                {"uid":"42","id":"102","gacha_type":"400","name":"示例角色","rank_type":"4","time":"2026-01-10 10:00:00"},
                {"uid":"42","id":"101","gacha_type":"301","name":"示例武器","rank_type":"3","time":"2026-01-09 10:00:00"}
            ])
        } else {
            json!([])
        };
        let response = json!({"retcode":0,"data":{"region_time_zone":8,"list":list}});
        pager.accept(response.to_string().as_bytes())?;
    }
    let log = pager.finish()?;
    println!(
        "模拟查询了 {} 个卡池，新增 {} 条记录",
        log.account.history.pools().len(),
        log.draws.len()
    );
    for draw in &log.draws {
        println!("{} · {} · 卡池 {}", draw.time, draw.name, draw.pool);
    }
    Ok(())
}
