//! 创建米哈游启动器和 HoYoPlay 客户端。默认只检查配置，不发出任何请求。
use ninix_hoyo_sdk::{
    azure_core,
    launcher::{cn::CnLauncherClient, global::GlobalLauncherClient},
};

fn main() -> azure_core::Result<()> {
    let cn = CnLauncherClient::with_no_credential("https://hyp-api.mihoyo.com", None)?;
    let global =
        GlobalLauncherClient::with_no_credential("https://sg-hyp-api.hoyoverse.com", None)?;
    let metadata = cn.get_cn_launcher_metadata_api_client();
    let overseas = global.get_global_launcher_metadata_api_client();
    println!(
        "国服 {}\n国际服 {}",
        metadata.endpoint(),
        overseas.endpoint()
    );
    Ok(())
}
