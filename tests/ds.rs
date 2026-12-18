// 保留固定版本的上游测试，仅调整导入的包名。
#[rustfmt::skip]
#[path = "upstream/ds.rs"]
mod upstream;

#[test]
fn service_manifest_is_unique_and_complete() {
    let manifest: serde_json::Value = serde_json::from_str(ninix_hoyo_sdk::SERVICES_JSON).unwrap();
    let services: std::collections::BTreeSet<_> = manifest["services"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item.as_str().unwrap())
        .collect();
    assert_eq!(services.len(), 50);
    assert!(services.contains("UIGF.Mihoyo.Game.Genshin.Gacha"));
    assert!(services.contains("UIGF.Mihoyo.Launcher.Sophon.Global"));
}
