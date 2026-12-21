//! 三款游戏的实时便笺。只解析战绩响应的 data 对象，在线查询和本地快照共用。
//! 缺字段表示未知。尤其是 0 体力、0 积分和 0 秒都有明确含义。
use super::{Avatar, Error, first, list, text};
use crate::Game;
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub current: usize,
    pub max: Option<usize>,
}

impl Progress {
    fn read(current: &Value, max: &Value) -> Option<Self> {
        Some(Self {
            current: number(current)?,
            max: number(max).filter(|&n| n > 0),
        })
    }
}

pub struct DailyNote {
    pub energy: Option<Progress>,
    pub recovery_seconds: Option<usize>,
    pub daily: Option<Progress>,
    pub expedition_count: Option<Progress>,
    pub expeditions: Vec<Expedition>,
    pub details: Details,
}

pub struct Expedition {
    pub avatar: Avatar,
    pub finished: bool,
    pub remaining_seconds: Option<usize>,
}

pub enum Details {
    Genshin(Genshin),
    StarRail(StarRail),
    Zenless(Zenless),
}

pub struct Genshin {
    pub home_coin: Option<Progress>,
    pub coin_recovery_seconds: Option<usize>,
    pub extra_reward_claimed: Option<bool>,
    pub stored_attendance: String,
    pub weekly_discounts: Option<Progress>,
    pub weekly_activity: Option<Progress>,
    pub transformer: Option<Transformer>,
    pub archon_quests: Vec<Quest>,
}

pub enum Transformer {
    Ready,
    Cooling {
        days: Option<usize>,
        hours: Option<usize>,
        minutes: Option<usize>,
    },
}

pub struct Quest {
    pub chapter: String,
    pub title: String,
    pub status: Option<QuestStatus>,
}

pub enum QuestStatus {
    Finished,
    Ongoing,
    Locked,
}

pub struct StarRail {
    pub reserve_stamina: Option<usize>,
    pub echo_of_war: Option<Progress>,
    /// 模拟宇宙（含差分宇宙）与货币战争共用的周期积分。
    pub period_score: Option<Progress>,
}

pub struct Zenless {
    pub weekly: Option<Progress>,
    pub bounty: Option<Progress>,
    pub scratch_card_claimed: Option<bool>,
    pub video_store: Option<StoreState>,
}

pub enum StoreState {
    Closed,
    Open,
    Finished,
}

fn number(value: &Value) -> Option<usize> {
    value
        .as_u64()
        .and_then(|n| n.try_into().ok())
        .or_else(|| value.as_str()?.trim().parse().ok())
}

impl DailyNote {
    /// 输入为 [super::record] 查询 [super::Query::Notes] 返回的对象。
    pub fn parse(game: Game, data: &Value) -> Result<Self, Error> {
        if !data.is_object() {
            return Err(Error::MissingData);
        }
        let (energy, recovery_seconds, daily, expedition_count, details) = match game {
            Game::Genshin => {
                let tasks = &data["daily_task"];
                (
                    Progress::read(&data["current_resin"], &data["max_resin"]),
                    number(&data["resin_recovery_time"]),
                    Progress::read(
                        first(&[&tasks["finished_num"], &data["finished_task_num"]]),
                        first(&[&tasks["total_num"], &data["total_task_num"]]),
                    ),
                    Progress::read(&data["current_expedition_num"], &data["max_expedition_num"]),
                    Details::Genshin(Genshin::parse(data, tasks)),
                )
            }
            Game::StarRail => (
                Progress::read(&data["current_stamina"], &data["max_stamina"]),
                number(&data["stamina_recover_time"]),
                Progress::read(&data["current_train_score"], &data["max_train_score"]),
                // 部分响应的 epedition 少写了一个 x，旧备份也沿用此拼法。
                Progress::read(
                    first(&[
                        &data["accepted_epedition_num"],
                        &data["accepted_expedition_num"],
                    ]),
                    &data["total_expedition_num"],
                ),
                Details::StarRail(StarRail {
                    reserve_stamina: number(&data["current_reserve_stamina"]),
                    echo_of_war: Progress::read(
                        &data["weekly_cocoon_cnt"],
                        &data["weekly_cocoon_limit"],
                    ),
                    // rogue_tourn_weekly_* 表示额外拟合值。共享积分与差分宇宙解锁状态无关。
                    period_score: Progress::read(&data["period_score"], &data["period_max_score"]),
                }),
            ),
            Game::Zenless => {
                let energy = &data["energy"]["progress"];
                let daily = &data["vitality"];
                let weekly = &data["weekly_task"];
                let bounty = &data["bounty_commission"];
                (
                    Progress::read(&energy["current"], &energy["max"]),
                    number(&data["energy"]["restore"]),
                    Progress::read(&daily["current"], &daily["max"]),
                    None,
                    Details::Zenless(Zenless {
                        weekly: Progress::read(&weekly["cur_point"], &weekly["max_point"]),
                        bounty: Progress::read(&bounty["num"], &bounty["total"]),
                        scratch_card_claimed: match data["card_sign"].as_str() {
                            Some("CardSignDone") => Some(true),
                            Some("CardSignNo") => Some(false),
                            _ => None,
                        },
                        video_store: match data["vhs_sale"]["sale_state"].as_str() {
                            Some("SaleStateNo") => Some(StoreState::Closed),
                            Some("SaleStateDoing") => Some(StoreState::Open),
                            Some("SaleStateDone") => Some(StoreState::Finished),
                            _ => None,
                        },
                    }),
                )
            }
        };
        let expeditions = list(&data["expeditions"])
            .iter()
            .take(40)
            .map(|item| {
                let remaining_seconds =
                    number(first(&[&item["remained_time"], &item["remaining_time"]]));
                Expedition {
                    avatar: Avatar::parse(item),
                    finished: matches!(
                        item["status"].as_str(),
                        Some("Finished" | "Finish" | "ExpeditionFinished")
                    ) || remaining_seconds == Some(0),
                    remaining_seconds,
                }
            })
            .collect();
        Ok(Self {
            energy,
            recovery_seconds,
            daily,
            expedition_count,
            expeditions,
            details,
        })
    }
}

impl Genshin {
    fn parse(data: &Value, tasks: &Value) -> Self {
        let week = &data["week_active_progress"];
        let trans = &data["transformer"];
        let transformer = (trans["obtained"] == true).then(|| {
            let left = &trans["recovery_time"];
            if left["reached"] == true {
                Transformer::Ready
            } else {
                Transformer::Cooling {
                    days: number(&left["Day"]),
                    hours: number(&left["Hour"]),
                    minutes: number(&left["Minute"]),
                }
            }
        });
        let archon = &data["archon_quest_progress"];
        let archon_quests = list(&archon["list"])
            .iter()
            .take(if archon["is_open_archon_quest"] == true {
                60
            } else {
                0
            })
            .map(|item| Quest {
                chapter: text(&item["chapter_num"]),
                title: text(&item["chapter_title"]),
                status: match item["status"].as_str() {
                    Some("StatusFinished") => Some(QuestStatus::Finished),
                    Some("StatusOngoing") => Some(QuestStatus::Ongoing),
                    Some("StatusNotOpen") => Some(QuestStatus::Locked),
                    _ => None,
                },
            })
            .collect();
        Self {
            home_coin: Progress::read(&data["current_home_coin"], &data["max_home_coin"]),
            coin_recovery_seconds: number(&data["home_coin_recovery_time"]),
            extra_reward_claimed: first(&[
                &tasks["is_extra_task_reward_received"],
                &data["is_extra_task_reward_received"],
            ])
            .as_bool(),
            stored_attendance: text(&tasks["stored_attendance"]),
            weekly_discounts: Progress::read(
                &data["remain_resin_discount_num"],
                &data["resin_discount_num_limit"],
            ),
            weekly_activity: Progress::read(&week["progress_current"], &week["progress_total"])
                .filter(|_| week["unlock"] == true),
            transformer,
            archon_quests,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shared_score_does_not_depend_on_divergent_universe() {
        for unlocked in [false, true] {
            let raw = json!({
                "period_score":"0", "period_max_score":18000,
                "rogue_tourn_weekly_unlocked":unlocked,
                "rogue_tourn_weekly_cur":18000, "rogue_tourn_weekly_max":1000,
                "grid_fight_weekly_cur":5000, "current_rogue_score":9000
            });
            let Details::StarRail(note) = DailyNote::parse(Game::StarRail, &raw).unwrap().details
            else {
                panic!()
            };
            assert_eq!(
                note.period_score,
                Some(Progress {
                    current: 0,
                    max: Some(18000)
                })
            );
        }
    }

    #[test]
    fn never_mix_weekly_counters_or_invent_progress() {
        for (data, expected) in [
            (
                json!({"rogue_tourn_weekly_unlocked":true, "rogue_tourn_weekly_cur":1000,"rogue_tourn_weekly_max":1000}),
                None,
            ),
            (json!({"period_max_score":18000}), None),
            (json!({"period_score":-1}), None),
            (
                json!({"period_score":9000, "rogue_tourn_weekly_max":1000}),
                Some(Progress {
                    current: 9000,
                    max: None,
                }),
            ),
        ] {
            let Details::StarRail(note) = DailyNote::parse(Game::StarRail, &data).unwrap().details
            else {
                panic!()
            };
            assert_eq!(note.period_score, expected);
        }
    }

    #[test]
    fn zero_recovery_and_sparse_fields_survive_conversion() {
        let raw = json!({"resin_recovery_time":"0","daily_task":{"finished_num":0},
            "finished_task_num":3,"total_task_num":4,"expeditions":[{"remaining_time":"0"}]});
        let note = DailyNote::parse(Game::Genshin, &raw).unwrap();
        assert_eq!(note.recovery_seconds, Some(0));
        assert_eq!(note.energy, None);
        assert_eq!(
            note.daily,
            Some(Progress {
                current: 0,
                max: Some(4)
            })
        );
        assert!(note.expeditions[0].finished);
        let note = DailyNote::parse(
            Game::Zenless,
            &json!({"energy":{"progress":{"current":0}, "restore":"80"}}),
        )
        .unwrap();
        assert_eq!(note.recovery_seconds, Some(80));
        assert_eq!(
            note.energy,
            Some(Progress {
                current: 0,
                max: None
            })
        );
        assert!(DailyNote::parse(Game::StarRail, &Value::Null).is_err());
    }
}
