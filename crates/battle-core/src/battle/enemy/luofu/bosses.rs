//! Xianzhou Luofu bosses: Kafka, Yanqing, Abundant Ebon Deer (Xuanlu), and Hoolay.
//! Handles kit construction and AI selection; skill resolution lives in bosses/resolve.rs.

mod resolve;

use crate::{BattleError, fixture::Element};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyOnHit, EnemyPassiveKind, EnemySkillAction,
    EnemySkillPlan,
    catalog::{RawEnemy, scaled_u64},
    kit::{EliteKitSpec, find_skill, param_bp, param_u32, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Kafka,
    Yanqing,
    Xuanlu,
    Hoolay,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    KafkaSingleShock {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        shock_chance_bp: u32,
        shock_turns: u32,
        shock_dot_bp: u16,
    },
    KafkaBlastShockSpread {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        shock_turns: u32,
        shock_dot_bp: u16,
    },
    KafkaAoEDetonate {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    KafkaSpiritWhisper {
        chance_bp: u32,
        turns: u32,
        damage_ratio_bp: u32,
        sp_hit_milli: u32,
    },
    YanqingSummonSwords {
        speed_bonus_micros: u64,
        break_hp_loss_bp: u32,
    },
    YanqingCharge,
    XuanluSummonTwig {
        enemy_id: &'static str,
        delay_ratio_bp: u32,
    },
    XuanluDefenseLock {
        def_bonus_bp: u32,
        turns: u32,
    },
    XuanluFlamboyantGore {
        base_multiplier_bp: u32,
        per_minion_bonus_bp: u32,
        sp_hit_milli: u32,
    },
    HoolayDevastation {
        ally_delay_bp: u32,
        enemy_delay_bp: u32,
        ally_multiplier_bp: u32,
        enemy_multiplier_bp: u32,
    },
}

pub(in crate::battle::enemy) fn boss_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Luofu(super::Skill::Boss(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match ai {
        Ai::Kafka => select_kafka_boss(state, ctx),
        Ai::Yanqing => select_yanqing_boss(state, ctx),
        Ai::Xuanlu => select_xuanlu_boss(state, ctx),
        Ai::Hoolay => select_hoolay_boss(state),
    }
}

fn select_kafka_boss(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = if ctx.has_more_actions { 2 } else { 3 };
            Some(0) // Skill01 夜间喧嚣不止
        }
        2 => {
            state.ai_flag = 3;
            Some(3) // Skill05 言灵
        }
        3 => {
            state.ai_flag = 4;
            Some(1) // Skill02 月光摩挲连绵
        }
        4 => {
            state.ai_flag = 5;
            Some(0) // Skill01 夜间喧嚣不止
        }
        5 => {
            state.ai_flag = if ctx.has_more_actions { 6 } else { 1 };
            Some(1) // Skill02 月光摩挲连绵
        }
        _ => {
            state.ai_flag = if ctx.has_more_actions { 2 } else { 1 };
            Some(2) // Skill03 缄默厉声嘲笑
        }
    }
}
fn select_yanqing_boss(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match state.ai_flag {
        1 | 4 | 7 => {
            state.ai_flag = state.ai_flag.saturating_add(1);
            Some(0) // Skill01 快哉风
        }
        2 => {
            state.ai_flag = 3;
            if ctx.living_dark_team_count >= 3 {
                Some(2) // Skill03 三尺水
            } else {
                Some(1) // Skill02 燕归来
            }
        }
        3 | 5 => {
            state.ai_flag = state.ai_flag.saturating_add(1);
            Some(3) // Skill04 破阵歌
        }
        6 => {
            state.ai_flag = 7;
            Some(2) // Skill03 三尺水
        }
        8 => {
            state.ai_flag = 9;
            Some(4) // Skill05 剑气近
        }
        _ => {
            state.ai_flag = 1;
            Some(5) // Skill06 天河泻
        }
    }
}
fn select_xuanlu_boss(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    {
        if state.xuanlu_can_use_ultra {
            state.xuanlu_can_use_ultra = false;
            state.xuanlu_turn_flag = 3;
            state.ai_flag = 1;
            return Some(7); // Skill08 斑龙触
        }
        let turn_flag = state.xuanlu_turn_flag;
        if state.boss_phase <= 1 {
            match turn_flag {
                1 => {
                    if state.ai_flag == 1 {
                        state.ai_flag = 2;
                        if ctx.xuanlu_twig_counts[0] < 2 {
                            Some(0) // Skill01 衔枝•肃风
                        } else {
                            Some(5) // Skill06 绾风
                        }
                    } else {
                        state.xuanlu_turn_flag = 2;
                        state.ai_flag = 1;
                        Some(4) // Skill05 呦鸣
                    }
                }
                2 => {
                    if state.ai_flag == 1 {
                        state.ai_flag = 2;
                        if ctx.xuanlu_twig_counts[1] < 2 {
                            Some(1) // Skill02 衔枝•缃叶
                        } else {
                            Some(5) // Skill06 绾风
                        }
                    } else {
                        state.xuanlu_turn_flag = 3;
                        state.ai_flag = 1;
                        Some(4) // Skill05 呦鸣
                    }
                }
                _ => {
                    if state.ai_flag == 1 {
                        state.ai_flag = 2;
                        Some(4) // Skill05 呦鸣
                    } else {
                        state.xuanlu_turn_flag = 1;
                        state.ai_flag = 1;
                        Some(5) // Skill06 绾风
                    }
                }
            }
        } else {
            match turn_flag {
                1 => {
                    if state.ai_flag == 1 {
                        state.ai_flag = 2;
                        if ctx.xuanlu_twig_counts[3] < 1 {
                            Some(3) // Skill04 衔枝•嘉实
                        } else {
                            Some(4) // Skill05 呦鸣
                        }
                    } else {
                        state.xuanlu_turn_flag = 2;
                        state.ai_flag = 1;
                        if ctx.xuanlu_twig_counts[2] < 1 {
                            Some(2) // Skill03 衔枝•繁花
                        } else {
                            Some(4) // Skill05 呦鸣
                        }
                    }
                }
                2 => {
                    if state.ai_flag == 1 {
                        state.ai_flag = 2;
                        if ctx.xuanlu_twig_counts[0] < 1 {
                            Some(0) // Skill01 衔枝•肃风
                        } else {
                            Some(4) // Skill05 呦鸣
                        }
                    } else {
                        state.xuanlu_turn_flag = 3;
                        state.ai_flag = 1;
                        if ctx.xuanlu_twig_counts[1] < 1 {
                            Some(1) // Skill02 衔枝•缃叶
                        } else {
                            Some(4) // Skill05 呦鸣
                        }
                    }
                }
                _ => {
                    if state.ai_flag == 1 {
                        state.ai_flag = 2;
                        Some(5) // Skill06 绾风
                    } else {
                        state.xuanlu_turn_flag = 1;
                        state.ai_flag = 1;
                        Some(6) // Skill07 蕉覆
                    }
                }
            }
        }
    }
}
fn select_hoolay_boss(state: &mut EnemyRuntimeState) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 碎剑为牙
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 斩铁成爪
        }
        3 => {
            state.ai_flag = 4;
            Some(0) // Skill01 碎剑为牙
        }
        4 => {
            state.ai_flag = 1;
            Some(2) // Skill03 雷动风咆
        }
        5 => {
            state.ai_flag = 6;
            Some(3) // Skill04 裂地三舍，寸草不留
        }
        6 => {
            state.ai_flag = 7;
            Some(1) // Skill02 斩铁成爪
        }
        7 => {
            state.ai_flag = 8;
            Some(0) // Skill01 碎剑为牙
        }
        8 => {
            state.ai_flag = 9;
            Some(1) // Skill02 斩铁成爪
        }
        9 => {
            state.ai_flag = 10;
            Some(0) // Skill01 碎剑为牙
        }
        _ => {
            state.ai_flag = 5;
            Some(2) // Skill03 雷动风咆
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "2004010" => build_2004010(raw),
        "2004020" => build_2004020(raw),
        "2024010" => build_2024010(raw),
        "2034010" => build_2034010(raw),
        _ => Ok(None),
    }
}

fn build_2004010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "200401001")?; // params=[2.5, 1, 3, 0.75], spHit=10
    let s2 = find_skill(raw, "200401002")?; // params=[3, 2], spHit=10
    let s3 = find_skill(raw, "200401003")?; // params=[2.5], spHit=15
    let s5 = find_skill(raw, "200401004")?; // params=[2, 2, 1.5, 0.5, 1.2], spHit=15
    let s6 = find_skill(raw, "200401006")?; // params=[1, 1], spHit=10
    let shock_dot_bp = u16::try_from(param_bp(raw, s1, 3)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2004010 shock dot overflow".into()))?;
    let shock_turns = param_u32(raw, s1, 2)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: boss_action(Skill::KafkaSingleShock {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                shock_chance_bp: param_bp(raw, s1, 1)?,
                shock_turns,
                shock_dot_bp,
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: boss_action(Skill::KafkaBlastShockSpread {
                element: Element::Thunder,
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                shock_turns,
                shock_dot_bp,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: boss_action(Skill::KafkaAoEDetonate {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
            }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: boss_action(Skill::KafkaSpiritWhisper {
                chance_bp: param_bp(raw, s5, 4)?,
                turns: param_u32(raw, s5, 0)?,
                damage_ratio_bp: param_bp(raw, s5, 1)?,
                sp_hit_milli: sp_milli(raw, s5)?,
            }),
        },
    ];
    let max_triggers = u8::try_from(param_u32(raw, s6, 1)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2004010 pursuit overflow".into()))?;
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Boss(Ai::Kafka))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::KafkaPursuit {
            multiplier_bp: param_bp(raw, s6, 0)?,
            sp_hit_milli: sp_milli(raw, s6)?,
            max_triggers_per_turn: max_triggers,
        },
        skills,
    }))
}
fn build_2004020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "200402001")?; // params=[3.5], spHit=10
    let s2 = find_skill(raw, "200402002")?; // params=[50, 0.1], spHit=10
    let s3 = find_skill(raw, "200402003")?; // params=[4, 1, 1, 1.2], spHit=15
    let s4 = find_skill(raw, "200402004")?; // params=[4, 2.5], spHit=10
    let s5 = find_skill(raw, "200402005")?; // params=[]
    let s6 = find_skill(raw, "200402006")?; // params=[6.25], spHit=15
    let speed_bonus_micros = scaled_u64(
        *s2.params.first().unwrap_or(&50.0) * 1_000_000.0,
        "speedDelta",
        "2004020",
    )?;
    let break_hp_loss_bp = param_bp(raw, s2, 1)?;
    let freeze_dmg_bp = u16::try_from(param_bp(raw, s3, 3)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2004020 freeze dmg overflow".into()))?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleSplitAttack {
                element: Element::Ice,
                multiplier_bp: param_bp(raw, s1, 0)?,
                splits: &[5_000, 5_000],
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: boss_action(Skill::YanqingSummonSwords {
                speed_bonus_micros,
                break_hp_loss_bp,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::SingleSplitAttack {
                element: Element::Ice,
                multiplier_bp: param_bp(raw, s3, 0)?,
                splits: &[2_000, 2_000, 2_000, 2_000, 2_000],
                sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: Some(EnemyOnHit::Freeze {
                    base_chance_bp: param_bp(raw, s3, 1)?,
                    damage_multiplier_bp: freeze_dmg_bp,
                    turns: param_u32(raw, s3, 2)?,
                }),
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::BlastSplitAttack {
                element: Element::Ice,
                main_multiplier_bp: param_bp(raw, s4, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s4, 1)?,
                splits: &[3_000, 3_000, 4_000],
                sp_hit_milli: sp_milli(raw, s4)?,
                adjacent_sp_hit_milli: sp_milli(raw, s4)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: boss_action(Skill::YanqingCharge),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::AllSplitAttack {
                element: Element::Ice,
                multiplier_bp: param_bp(raw, s6, 0)?,
                splits: &[1_500, 1_500, 1_500, 1_500, 1_500, 2_500],
                sp_hit_milli: sp_milli(raw, s6)?,
                on_hit: None,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Boss(Ai::Yanqing))),
        actions_per_turn: 2,
        summon_specs: vec![
            "2002020".into(),
            "2002020".into(),
            "2002021".into(),
            "2002021".into(),
        ],
        passive: EnemyPassiveKind::YanqingSwordFormation {
            speed_bonus_micros,
            break_hp_loss_bp,
        },
        skills,
    }))
}
fn build_2024010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "202401001")?; // params=[0.5]
    let s2 = find_skill(raw, "202401002")?; // params=[0]
    let s3 = find_skill(raw, "202401003")?; // params=[1]
    let s4 = find_skill(raw, "202401004")?; // params=[0]
    let s5 = find_skill(raw, "202401005")?; // params=[3.5], spHit=20
    let s6 = find_skill(raw, "202401006")?; // params=[2.8], spHit=15
    let s7 = find_skill(raw, "202401007")?; // params=[2, 1]
    let s8 = find_skill(raw, "202401008")?; // params=[3.5, 0.25], spHit=20
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: boss_action(Skill::XuanluSummonTwig {
                enemy_id: "2022070",
                delay_ratio_bp: param_bp(raw, s1, 0)?,
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: boss_action(Skill::XuanluSummonTwig {
                enemy_id: "2022080",
                delay_ratio_bp: param_bp(raw, s2, 0)?,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: boss_action(Skill::XuanluSummonTwig {
                enemy_id: "2022090",
                delay_ratio_bp: param_bp(raw, s3, 0)?,
            }),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: boss_action(Skill::XuanluSummonTwig {
                enemy_id: "2022100",
                delay_ratio_bp: param_bp(raw, s4, 0)?,
            }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s6, 0)?,
                sp_hit_milli: sp_milli(raw, s6)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: boss_action(Skill::XuanluDefenseLock {
                def_bonus_bp: param_bp(raw, s7, 0)?,
                turns: param_u32(raw, s7, 1)?,
            }),
        },
        EnemySkillPlan {
            id: s8.id.clone(),
            action: boss_action(Skill::XuanluFlamboyantGore {
                base_multiplier_bp: param_bp(raw, s8, 0)?,
                per_minion_bonus_bp: param_bp(raw, s8, 1)?,
                sp_hit_milli: sp_milli(raw, s8)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Boss(Ai::Xuanlu))),
        actions_per_turn: 2,
        summon_specs: vec![
            "2022070".into(),
            "2022080".into(),
            "2022090".into(),
            "2022100".into(),
        ],
        passive: EnemyPassiveKind::Xuanlu,
        skills,
    }))
}
fn build_2034010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "203401001")?; // params=[2], spHit=10
    let s2 = find_skill(raw, "203401002")?; // params=[1.8, 1.5], spHit=15
    let s3 = find_skill(raw, "203401004")?; // params=[2], spHit=15
    let s4 = find_skill(raw, "203401003")?; // params=[0.2, 0.3, 0.5, 1000]
    let s5 = find_skill(raw, "203401005")?; // params=[5, 1, 60], spHit=15
    let sp1 = find_skill(raw, "203401006")?; // params=[0.4, 4, 6, 0.8]
    let sp2 = find_skill(raw, "203401007")?; // params=[8, 3, 180, 4, 0.25], spHit=10
    let sp3 = find_skill(raw, "203401008")?; // params=[0, 0.15, 0.33]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Thunder,
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                adjacent_sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: boss_action(Skill::HoolayDevastation {
                ally_delay_bp: param_bp(raw, s4, 0)?,
                enemy_delay_bp: param_bp(raw, s4, 1)?,
                ally_multiplier_bp: param_bp(raw, s4, 2)?,
                enemy_multiplier_bp: param_bp(raw, s4, 3)?,
            }),
        },
    ];
    let moon_rage_threshold = u8::try_from(param_u32(raw, sp1, 2)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2034010 threshold overflow".into()))?;
    let max_bloodlust = u8::try_from(param_u32(raw, sp2, 0)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2034010 max bloodlust overflow".into()))?;
    let start_bloodlust = u8::try_from(param_u32(raw, sp2, 1)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2034010 start bloodlust overflow".into()))?;
    let zero_bloodlust_toughness_damage = u16::try_from(param_u32(raw, sp2, 2)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2034010 stance dmg overflow".into()))?;
    let reset_bloodlust = u8::try_from(param_u32(raw, sp2, 3)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2034010 reset bloodlust overflow".into()))?;
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Boss(Ai::Hoolay))),
        actions_per_turn: 2,
        summon_specs: vec![
            "2032010".into(),
            "2032020".into(),
            "2032010".into(),
            "2032020".into(),
        ],
        passive: EnemyPassiveKind::HoolayWarhead {
            moon_rage_threshold,
            phase1_speed_bp: param_bp(raw, sp1, 0)?,
            phase2_speed_bp: param_bp(raw, sp1, 3)?,
            max_bloodlust,
            start_bloodlust,
            reset_bloodlust,
            zero_bloodlust_toughness_damage,
            zero_bloodlust_delay_bp: param_bp(raw, sp2, 4)?,
            lupine_chase_multiplier_bp: param_bp(raw, s5, 0)?,
            lupine_chase_sp_hit_milli: sp_milli(raw, s5)?,
            wolf_delay_bp: [param_bp(raw, sp3, 1)?, param_bp(raw, sp3, 2)?],
        },
        skills,
    }))
}
