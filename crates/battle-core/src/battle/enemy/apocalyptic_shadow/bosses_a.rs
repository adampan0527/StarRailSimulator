//! Apocalyptic Shadow bosses (Doomsday, Starcrusher, Cocolia, Kafka): kit and AI.

mod resolve;

use crate::{BattleError, fixture::Element, rng::Rng};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
    catalog::{RawEnemy, scaled_u32},
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, param_u32, sp_milli},
    luofu,
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    DoomsdayCore,
    Starcrusher,
    Cocolia,
    Kafka,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    DoomsdayCoreRecover,
    StarcrusherRadiantVenom {
        multiplier_bp: u32,
        sp_hit_milli: u32,
        entangle_delay_bp: u16,
        entangle_dot_bp: u16,
    },
    StarcrusherCannibalism {
        growth_atk_bp: u32,
    },
    StarcrusherNestCharge {
        eggs_gain: u8,
        next_turn_delay_ratio_bp: u32,
    },
    StarcrusherCollapseAoe {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    CocoliaSingleWithExtra {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        freeze_chance_bp: u32,
        freeze_turns: u32,
        freeze_dot_bp: u16,
        imprison_chance_bp: u32,
        imprison_delay_bp: u16,
        imprison_slow_bp: u16,
    },
    CocoliaSummonIceEdges,
    CocoliaUltimateAoe {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    CocoliaCharge {
        damage_bonus_bp: u32,
    },
    CocoliaShatterBlast {
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    KafkaWhisperOfDead {
        element: Element,
        single_multiplier_bp: u32,
        shocked_aoe_multiplier_bp: u32,
        sp_hit_milli: u32,
        shock_chance_bp: u32,
        shock_turns: u32,
        shock_dot_bp: u16,
    },
    KafkaPsychSuggestion {
        turns: u32,
        damage_ratio_bp: u32,
        chance_bp: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "8015012" => build_8015012(raw),
        "8025011" => build_8025011(raw),
        "1004014" => build_1004014(raw),
        "2004014" => build_2004014(raw),
        _ => Ok(None),
    }
}

fn build_8015012(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let ex1 = find_skill(raw, "801501202")?; // params=[0.5, 1, 1.5, 0.5, 1, 1.5]
    let ex4 = find_skill(raw, "801501205")?; // params=[0.2, 0.05]
    let sp1 = find_skill(raw, "801501201")?; // params=[1, 1.5, 0.5, 0.6, 1, 15]
    let skills = vec![EnemySkillPlan {
        id: sp1.id.clone(),
        action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
            Skill::DoomsdayCoreRecover,
        )),
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::BossesA(
            Ai::DoomsdayCore,
        ))),
        actions_per_turn: 1,
        summon_specs: vec!["8012146".into(), "8013145".into(), "8012147".into()],
        passive: EnemyPassiveKind::AsDoomsdayCore {
            unbroken_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            broken_delay_bp: param_bp(raw, ex1, 2)?,
            tenacity_base_dr_bp: param_bp(raw, ex4, 0)?,
            tenacity_per_weak_bp: param_bp(raw, ex4, 1)?,
            collision_mult_bp: 12_000,
            collision_delay_bp: param_u16_bp(raw, sp1, 2)?,
            collision_dot_bp: param_u16_bp(raw, sp1, 3)?,
        },
        skills,
    }))
}

fn build_8025011(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "802501101")?; // 王虫炮 params=[3.5], spHit=10
    let s2 = find_skill(raw, "802501102")?; // 辐裂蛰毒 params=[3, 0.5, 0.6, 1, 0], spHit=15
    let s3 = find_skill(raw, "802501103")?; // 热解死光 params=[4.5, 3.5, ...], spHit=10
    let s7 = find_skill(raw, "802501104")?; // 同类相食 params=[0.4]
    let s4 = find_skill(raw, "802501105")?; // params=[0, 3, 0.1, 3, 10, 60]
    let s6 = find_skill(raw, "802501106")?; // 坍星之卵 params=[6], spHit=20
    let s5 = find_skill(raw, "802501107")?; // 筑巢育卵 params=[0, 0.05], delayRatio=1.25
    let s8 = find_skill(raw, "802501108")?; // Phase2 HP ratio params=[1]
    let sp = find_skill(raw, "802501109")?; // PassiveSkill01 params=[0.15, 1, 0.1, 3, 10, 60]
    let ex1 = find_skill(raw, "802501111")?; // 破竹之势 params=[0.5, 1, 1.5]
    let sp2 = find_skill(raw, "802501116")?; // 无限繁殖 params=[3, 0, 0, 7, 3, 150]
    let s3_sp = sp_milli(raw, s3)?;
    let break_vuln_stacks = u8::try_from(param_turns(raw, s4, 1)?).unwrap_or(3);
    let break_vuln_max_stacks = u8::try_from(param_turns(raw, s4, 4)?).unwrap_or(10);
    let deathrattle_toughness =
        u16::try_from(scaled_u32(sp.params[5] / 3.0, "toughness", &raw.id)?).map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id))
        })?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::StarcrusherRadiantVenom {
                    multiplier_bp: param_bp(raw, s2, 0)?,
                    sp_hit_milli: sp_milli(raw, s2)?,
                    entangle_delay_bp: param_u16_bp(raw, s2, 1)?,
                    entangle_dot_bp: param_u16_bp(raw, s2, 2)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Quantum,
                main_multiplier_bp: param_bp(raw, s3, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s3, 1)?,
                sp_hit_milli: s3_sp,
                adjacent_sp_hit_milli: s3_sp,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::StarcrusherCannibalism {
                    growth_atk_bp: param_bp(raw, s7, 0)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::StarcrusherNestCharge {
                    eggs_gain: u8::try_from(param_turns(raw, sp2, 0)?).unwrap_or(3),
                    next_turn_delay_ratio_bp: 12_500,
                },
            )),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::StarcrusherCollapseAoe {
                    multiplier_bp: param_bp(raw, s6, 0)?,
                    sp_hit_milli: sp_milli(raw, s6)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::BossesA(
            Ai::Starcrusher,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "8022031".into(),
            "8022031".into(),
            "8022031".into(),
            "8022031".into(),
            "8022021".into(),
            "8022021".into(),
            "8022021".into(),
            "8022021".into(),
        ],
        passive: EnemyPassiveKind::AsStarcrusherBoss {
            phase2_max_hp_ratio_bp: param_bp(raw, s8, 0)?,
            stance_layers: 3,
            unbroken_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            broken_delay_bp: param_bp(raw, ex1, 2)?,
            turn_end_eggs: u8::try_from(param_turns(raw, sp2, 0)?).unwrap_or(3),
            max_eggs: u8::try_from(param_turns(raw, sp2, 3)?).unwrap_or(7),
            break_vuln_stacks,
            break_vuln_per_stack_bp: param_bp(raw, s4, 2)?,
            break_vuln_max_stacks,
            break_vuln_turns: param_turns(raw, s4, 3)?,
            deathrattle_max_hp_ratio_bp: param_bp(raw, sp, 0)?,
            deathrattle_toughness,
            deathrattle_vuln_stacks: u8::try_from(param_turns(raw, sp, 1)?).unwrap_or(1),
            deathrattle_vuln_per_stack_bp: param_bp(raw, sp, 2)?,
            deathrattle_vuln_max_stacks: u8::try_from(param_turns(raw, sp, 4)?).unwrap_or(10),
            deathrattle_vuln_turns: param_turns(raw, sp, 3)?,
        },
        skills,
    }))
}

fn build_1004014_skills(raw: &RawEnemy) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s1 = find_skill(raw, "100401401")?;
    let s2 = find_skill(raw, "100401402")?;
    let s3 = find_skill(raw, "100401403")?;
    let s4 = find_skill(raw, "100401404")?;
    let s5 = find_skill(raw, "100401405")?;
    let s7 = find_skill(raw, "100401406")?;
    Ok(vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::CocoliaSingleWithExtra {
                    element: Element::Ice,
                    multiplier_bp: param_bp(raw, s1, 0)?,
                    sp_hit_milli: sp_milli(raw, s1)?,
                    freeze_chance_bp: 0,
                    freeze_turns: 0,
                    freeze_dot_bp: 0,
                    imprison_chance_bp: 0,
                    imprison_delay_bp: 0,
                    imprison_slow_bp: 0,
                },
            )),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::CocoliaSummonIceEdges,
            )),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::CocoliaUltimateAoe {
                    element: Element::Ice,
                    multiplier_bp: param_bp(raw, s3, 0)?,
                    sp_hit_milli: sp_milli(raw, s3)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::CocoliaSingleWithExtra {
                    element: Element::Ice,
                    multiplier_bp: param_bp(raw, s4, 0)?,
                    sp_hit_milli: sp_milli(raw, s4)?,
                    freeze_chance_bp: 10_000,
                    freeze_turns: param_turns(raw, s4, 2)?,
                    freeze_dot_bp: param_u16_bp(raw, s4, 1)?,
                    imprison_chance_bp: 0,
                    imprison_delay_bp: 0,
                    imprison_slow_bp: 0,
                },
            )),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::CocoliaCharge {
                    damage_bonus_bp: param_bp(raw, s5, 0)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::CocoliaShatterBlast {
                    main_multiplier_bp: param_bp(raw, s7, 0)?,
                    adjacent_multiplier_bp: param_bp(raw, s7, 1)?,
                    sp_hit_milli: sp_milli(raw, s7)?,
                },
            )),
        },
        // Phase 2 skills (from 1005014 无望冽风的幻灭者•虚妄之母: 创世和弦 & 创世绝响)
        EnemySkillPlan {
            id: "100501407".into(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::CocoliaSingleWithExtra {
                    element: Element::Imaginary,
                    multiplier_bp: 20_000,
                    sp_hit_milli: 10_000,
                    freeze_chance_bp: 0,
                    freeze_turns: 0,
                    freeze_dot_bp: 0,
                    imprison_chance_bp: 10_000,
                    imprison_delay_bp: 3_000,
                    imprison_slow_bp: 1_000,
                },
            )),
        },
        EnemySkillPlan {
            id: "100501409".into(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::CocoliaUltimateAoe {
                    element: Element::Imaginary,
                    multiplier_bp: 50_000,
                    sp_hit_milli: 20_000,
                },
            )),
        },
    ])
}

fn build_1004014(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let sp1 = find_skill(raw, "100401407")?;
    let ex1 = find_skill(raw, "100401410")?;
    let ex2 = find_skill(raw, "100401411")?;
    let ex4 = find_skill(raw, "100401413")?;
    let ice_edge_death_toughness =
        u16::try_from(scaled_u32(ex2.params[2] / 3.0, "toughness", &raw.id)?).map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id))
        })?;
    let skills = build_1004014_skills(raw)?;
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::BossesA(
            Ai::Cocolia,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["1004026".into(), "1002015".into(), "1002016".into()],
        passive: EnemyPassiveKind::AsCocoliaBoss {
            unbroken_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            broken_delay_bp: param_bp(raw, ex1, 2)?,
            ice_edge_death_toughness,
            tenacity_base_dr_bp: param_bp(raw, ex4, 0)?,
            tenacity_per_weak_bp: param_bp(raw, ex4, 1)?,
            freeze_dmg_bonus_bp: param_bp(raw, sp1, 5)?,
        },
        skills,
    }))
}

fn build_2004014(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "200401401")?; // params=[2.5, 1, 3, 0.5], spHit=10
    let s2 = find_skill(raw, "200401402")?; // params=[2.5, 1.75], spHit=10
    let s3 = find_skill(raw, "200401403")?; // params=[3], spHit=15
    let s5 = find_skill(raw, "200401404")?; // params=[1, 2.5, 1.5, 0.5, 1.2], spHit=15
    let s4 = find_skill(raw, "200401405")?; // params=[2.5, 1.2], spHit=10
    let s7 = find_skill(raw, "200401406")?; // params=[1.5, 1, 1.2]
    let s6 = find_skill(raw, "200401408")?; // params=[1], spHit=10
    let ex1 = find_skill(raw, "200401410")?; // params=[0.5, 1, 1.5, 0, 0, 0]
    let ex2 = find_skill(raw, "200401411")?; // params=[240, 0, 1, 0.5, 0.5, 0]
    let ex3 = find_skill(raw, "200401412")?; // params=[0.25]
    let shock_dot_bp = u16::try_from(param_bp(raw, s1, 3)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2004014 shock dot overflow".into()))?;
    let shock_turns = param_u32(raw, s1, 2)?;
    let steadfast_break_delay_bp = u16::try_from(param_bp(raw, ex1, 2)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2004014 break delay overflow".into()))?;
    let summon_death_toughness_dmg = u16::try_from(param_u32(raw, ex2, 0)?).map_err(|_| {
        BattleError::InvalidInput("enemy 2004014 summon toughness dmg overflow".into())
    })?;
    let summon_break_delay_bp = u16::try_from(param_bp(raw, ex2, 3)?).map_err(|_| {
        BattleError::InvalidInput("enemy 2004014 summon break delay overflow".into())
    })?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: luofu::bosses::boss_action(luofu::bosses::Skill::KafkaSingleShock {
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
            action: luofu::bosses::boss_action(luofu::bosses::Skill::KafkaBlastShockSpread {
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
            action: luofu::bosses::boss_action(luofu::bosses::Skill::KafkaAoEDetonate {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
            }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: luofu::bosses::boss_action(luofu::bosses::Skill::KafkaSpiritWhisper {
                chance_bp: param_bp(raw, s5, 4)?,
                turns: param_u32(raw, s5, 0)?,
                damage_ratio_bp: param_bp(raw, s5, 1)?,
                sp_hit_milli: sp_milli(raw, s5)?,
            }),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::KafkaWhisperOfDead {
                    element: Element::Thunder,
                    single_multiplier_bp: param_bp(raw, s4, 0)?,
                    shocked_aoe_multiplier_bp: param_bp(raw, s4, 1)?,
                    sp_hit_milli: sp_milli(raw, s4)?,
                    shock_chance_bp: param_bp(raw, s1, 1)?,
                    shock_turns,
                    shock_dot_bp,
                },
            )),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesA(
                Skill::KafkaPsychSuggestion {
                    turns: param_u32(raw, s7, 1)?,
                    damage_ratio_bp: param_bp(raw, s7, 0)?,
                    chance_bp: param_bp(raw, s7, 2)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::BossesA(
            Ai::Kafka,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "8003020".into(),
            "8003010".into(),
            "3003010".into(),
            "3013010".into(),
        ],
        passive: EnemyPassiveKind::AsKafkaDominator {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            steadfast_broken_vuln_bp: param_bp(raw, ex1, 1)?,
            steadfast_break_delay_bp,
            pursuit_multiplier_bp: param_bp(raw, s6, 0)?,
            pursuit_sp_hit_milli: sp_milli(raw, s6)?,
            per_summon_dr_bp: param_bp(raw, ex3, 0)?,
            summon_death_toughness_dmg,
            summon_break_delay_bp,
            bloodshot_vuln_bp: param_bp(raw, ex2, 3)?,
            bloodshot_speed_bp: param_bp(raw, ex2, 4)?,
        },
        skills,
    }))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::DoomsdayCore => select_doomsday_core(state, ctx, rng),
        Ai::Starcrusher => select_starcrusher(state, ctx, rng),
        Ai::Cocolia => select_cocolia(state, ctx, rng),
        Ai::Kafka => select_kafka(state, ctx, rng),
    }
}

fn select_doomsday_core(
    _state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    Some(0)
}

fn select_starcrusher(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    let has_eggs = state.as_starcrusher_eggs > 0;
    if state.boss_phase >= 2 {
        match state.ai_flag {
            1 => {
                if has_eggs {
                    state.ai_flag = 2;
                    Some(3)
                } else {
                    state.ai_flag = 3;
                    Some(0)
                }
            }
            2 => {
                state.ai_flag = 3;
                Some(0)
            }
            3 => {
                state.ai_flag = 4;
                Some(1)
            }
            4 => {
                if has_eggs {
                    state.ai_flag = 5;
                    Some(3)
                } else {
                    state.ai_flag = 6;
                    Some(2)
                }
            }
            5 => {
                state.ai_flag = 6;
                Some(2)
            }
            6 => {
                if ctx.has_more_actions {
                    if has_eggs {
                        state.ai_flag = 5;
                        Some(3)
                    } else {
                        state.ai_flag = 6;
                        Some(2)
                    }
                } else {
                    state.ai_flag = 7;
                    Some(4) // Skill05 筑巢育卵
                }
            }
            7 if has_eggs => {
                state.ai_flag = 8;
                Some(3)
            }
            _ => {
                state.ai_flag = 1;
                Some(5) // Skill06 坍星之卵
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                if has_eggs {
                    state.ai_flag = 2;
                    Some(3)
                } else {
                    state.ai_flag = 3;
                    Some(0)
                }
            }
            2 => {
                state.ai_flag = 3;
                Some(0)
            }
            3 => {
                state.ai_flag = 4;
                Some(1)
            }
            4 => {
                if has_eggs {
                    state.ai_flag = 5;
                    Some(3)
                } else {
                    state.ai_flag = 6;
                    Some(2)
                }
            }
            5 => {
                state.ai_flag = 6;
                Some(2)
            }
            _ => {
                state.ai_flag = 1;
                Some(1)
            }
        }
    }
}

fn select_cocolia(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    let flag = state.ai_flag;
    let p2 = state.boss_phase >= 2;
    match flag {
        1 => {
            state.ai_flag = 2;
            if ctx.as_cocolia_living_ice_edges < 2 {
                Some(1) // Skill02 漫长冰期的预兆
            } else if p2 {
                Some(6) // 创世和弦
            } else {
                Some(3) // Skill04 永囚于此的白霜
            }
        }
        2 => {
            state.ai_flag = 3;
            Some(0) // Skill01 刺骨凝血的寒芒
        }
        3 => {
            state.ai_flag = 4;
            if p2 { Some(6) } else { Some(3) }
        }
        4 => {
            state.ai_flag = 5;
            Some(0) // Skill01
        }
        5 => {
            state.ai_flag = 6;
            if !p2 && ctx.as_cocolia_any_ally_frozen {
                Some(5) // Skill07 碎冰震荡
            } else if p2 {
                Some(6)
            } else {
                Some(3)
            }
        }
        6 => {
            if ctx.has_more_actions {
                Some(if p2 { 6 } else { 3 })
            } else {
                state.ai_flag = 7;
                Some(4) // Skill05 蓄力
            }
        }
        7 => {
            state.ai_flag = 8;
            Some(if p2 { 7 } else { 2 }) // Skill03 / P2 创世绝响
        }
        _ => {
            state.ai_flag = 1;
            Some(0)
        }
    }
}

fn select_kafka(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if ctx.living_teammates == 0 {
        if state.as_kafka_ai_flag_wait <= 1 {
            state.as_kafka_ai_flag_wait = 2;
            Some(2) // Skill03 缄默厉声嘲笑
        } else {
            state.as_kafka_ai_flag_wait = 1;
            Some(1) // Skill02 月光摩挲连绵
        }
    } else if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 夜间喧嚣不止
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 月光摩挲连绵
            }
            _ => {
                state.ai_flag = 1;
                Some(3) // Skill05 言灵
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(4) // Skill04 亡者切齿呢喃
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 月光摩挲连绵
            }
            3 => {
                state.ai_flag = 4;
                Some(5) // Skill07 心理暗示
            }
            _ => {
                state.ai_flag = 1;
                Some(1) // Skill02 月光摩挲连绵
            }
        }
    }
}
