//! 战绩总览、挑战阵容和派遣列表中的角色标识。
use super::{first, list, text};
use serde_json::Value;
use std::collections::HashMap;

/// 从总览读取玩家头像。和公开资料共用来源校验与查询参数清理。
pub fn role_avatar(raw: &Value) -> Option<String> {
    [
        &raw["cur_head_icon_url"],
        &raw["role"]["AvatarUrl"],
        &raw["role"]["avatar_url"],
        &raw["role"]["game_head_icon"],
    ]
    .into_iter()
    .filter_map(Value::as_str)
    .find_map(super::avatar_url)
}

/// 读取不同游戏的总览角色列表。
pub fn avatars(raw: &Value) -> &[Value] {
    list(first(&[
        &raw["avatars"],
        &raw["avatar_list"],
        &raw["avatar_info_list"],
    ]))
}

/// 读取角色、首领、增益等条目的本地化名称。
pub fn display_name(item: &Value) -> String {
    text(first(&[
        &item["name"],
        &item["name_mi18n"],
        &item["full_name_mi18n"],
        &item["avatar_name"],
    ]))
}

/// 单独读取编号，便于关联队伍和伤害排名。
pub fn avatar_id(item: &Value) -> String {
    text(first(&[&item["avatar_id"], &item["id"]]))
}

fn icon_code(value: &Value) -> Option<&str> {
    let name = value
        .as_str()?
        .split('?')
        .next()?
        .rsplit('/')
        .next()?
        .split('.')
        .next()?;
    let role = name
        .strip_prefix("UI_AvatarIcon_Side_")
        .or_else(|| name.strip_prefix("UI_AvatarIcon_"))?;
    (!role.is_empty()
        && role.len() <= 48
        && role.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
    .then_some(role)
}

/// 以角色编号和图标代号索引总览中的展示角色。
pub fn roster(data: &Value) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for hero in avatars(data).iter().take(512) {
        let name = display_name(hero);
        if name.is_empty() {
            continue;
        }
        let key = avatar_id(hero);
        if !key.is_empty() {
            out.insert(key, name.clone());
        }
        if let Some(code) = icon_code(&hero["icon"]) {
            out.insert(code.into(), name);
        }
    }
    out
}

/// 角色名、编号和图标代号可能单独出现。由调用方决定如何补全缺少的名字。
pub struct Avatar {
    pub name: String,
    pub id: String,
    pub code: Option<String>,
}

impl Avatar {
    pub fn parse(item: &Value) -> Self {
        let icon = first(&[
            &item["avatar_icon"],
            &item["icon"],
            &item["avatar_side_icon"],
            &item["side_icon"],
        ]);
        Self {
            name: display_name(item),
            id: avatar_id(item),
            code: icon_code(icon).map(str::to_owned),
        }
    }
}
