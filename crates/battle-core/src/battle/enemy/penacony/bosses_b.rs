//! Penacony bosses (Sam, Sam Swarm, and Sunday): kit construction and AI selection.
//! Skill resolution lives in bosses_b/resolve.rs.

mod resolve;

use crate::{BattleError, fixture::Element, rng::Rng};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
    catalog::{RawEnemy, scaled_u32},
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Sam,
    SamSwarm,
    Sunday,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    SamEnterSecondaryCombustion,
    SamCombustionBlastAttack {
        element: Element,
        normal_main_bp: u32,
        normal_adj_bp: u32,
        enhanced_main_bp: u32,
        enhanced_adj_bp: u32,
        sp_hit_milli: u32,
    },
    SamSupernovaOverload {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        burn_multiplier_bp: u16,
        burn_turns: u32,
        burn_chance_bp: u32,
    },
    SamSingleAttack {
        element: Element,
        multiplier_bp: u32,
        extra_per_sting_bp: u32,
        sp_hit_milli: u32,
    },
    SamBlastAttack {
        element: Element,
        main_multiplier_bp: u32,
        adj_multiplier_bp: u32,
        extra_per_sting_bp: u32,
        sp_hit_milli: u32,
    },
    SamGeneReplication {
        speed_ratio_bp: u32,
        predator_break_bp: u32,
        summon_count: u8,
        predator_turns: u32,
    },
    SamSwarmApocalypse {
        element: Element,
        multiplier_bp: u32,
        extra_per_sting_bp: u32,
        sp_hit_milli: u32,
    },
    SamPrimalHunger {
        speed_flat_micros: u64,
        turns: u32,
    },
    SundayCharge {
        next_is_phase2: bool,
    },
    SundayChorusDance {
        echo_multiplier_bp: u32,
        failed: bool,
    },
    SundayTempest {
        main_multiplier_bp: u32,
        echo_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    SundayInTheLight {
        shield_max_hp_bp: u32,
        dmg_bonus_bp: u32,
        dr_bp: u32,
    },
    SundayWordCharge,
    SundayWordUnleash {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
}

fn boss_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Penacony(super::Skill::BossesB(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::Sam => select_sam(state),
        Ai::SamSwarm => select_sam_swarm(state),
        Ai::Sunday => select_sunday(state, ctx),
    }
}

fn select_sam(state: &mut EnemyRuntimeState) -> Option<usize> {
    {
        if !state.enhanced_state {
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(1) // Skill02 BHF-天火
                }
                _ => {
                    state.ai_flag = 0;
                    Some(3) // Skill04 DHGDR-次级燃烧
                }
            }
        } else {
            match state.ai_flag {
                0 => {
                    state.ai_flag = 3;
                    Some(1) // Skill02 BHF-天火 (强化)
                }
                1 => {
                    state.ai_flag = 2;
                    Some(2) // Skill03 BBHF-焦土作战
                }
                2 => {
                    state.ai_flag = 3;
                    Some(1) // Skill02 BHF-天火 (强化)
                }
                3 => {
                    state.ai_flag = 4;
                    Some(0) // Skill01 BHF-轰炎推进
                }
                _ => {
                    state.ai_flag = 1;
                    Some(4) // Skill05 DHGDR-超新星过载
                }
            }
        }
    }
}
fn select_sam_swarm(state: &mut EnemyRuntimeState) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01Pre
        }
        2 => {
            state.ai_flag = 3;
            Some(4) // Skill04 分裂，腐化，吞吃
        }
        3 => {
            state.ai_flag = 4;
            Some(3) // Skill03 侵掠，撕碎，进食
        }
        4 => {
            state.ai_flag = 5;
            Some(6) // Skill06 原始饥饿
        }
        5 => {
            state.ai_flag = 6;
            Some(1) // Skill01 恶变鞘翅
        }
        6 => {
            state.ai_flag = 3;
            Some(2) // Skill02 饕虐外肢
        }
        7 => {
            state.ai_flag = 5;
            Some(5) // Skill05 荒潮到临，蝗灾示死
        }
        _ => {
            state.ai_flag = 2;
            Some(0)
        }
    }
}
fn select_sunday(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    {
        if state.boss_phase <= 1 {
            match state.ai_flag {
                1 | 5 => {
                    state.ai_flag = state.ai_flag.saturating_add(1);
                    Some(0) // Skill01 幽雅的
                }
                2 => {
                    state.ai_flag = 3;
                    Some(3) // Skill04 渐快
                }
                3 => {
                    state.ai_flag = 4;
                    if ctx.sunday_active_echoes >= 1 {
                        Some(5) // Skill05 翩翩起舞的
                    } else {
                        Some(6) // Skill052 施放失败
                    }
                }
                4 => {
                    state.ai_flag = 5;
                    Some(1) // Skill02 庄严的
                }
                6 => {
                    state.ai_flag = 1;
                    Some(2) // Skill03 在梦中的
                }
                _ => {
                    state.ai_flag = 2;
                    Some(0)
                }
            }
        } else if state.boss_phase == 2 {
            match state.ai_flag {
                1 | 8 => {
                    state.ai_flag = state.ai_flag.saturating_add(1);
                    Some(0) // Skill01 幽雅的
                }
                2 => {
                    state.ai_flag = 3;
                    Some(8) // Skill07 渐宽广
                }
                9 => {
                    state.ai_flag = 5;
                    Some(8) // Skill07 渐宽广
                }
                3 | 5 => {
                    state.ai_flag = state.ai_flag.saturating_add(1);
                    Some(1) // Skill02 庄严的
                }
                4 => {
                    state.ai_flag = 5;
                    Some(2) // Skill03 在梦中的
                }
                6 => {
                    if ctx.has_more_actions {
                        state.ai_flag = 6;
                        Some(1) // Skill02 庄严的 (OneMore)
                    } else {
                        state.ai_flag = 7;
                        Some(4) // Skill042 渐强
                    }
                }
                7 => {
                    state.ai_flag = 1;
                    Some(7) // Skill06 暴风骤雨的
                }
                _ => {
                    state.ai_flag = 2;
                    Some(0)
                }
            }
        } else if !state.sunday_time_pause_active || state.sunday_time_pause_counter >= 1 {
            Some(9) // Skill09 太初有道
        } else {
            state.ai_flag = 1;
            Some(10) // Skill10 太初有为
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "3024020" => build_3024020(raw),
        "3024030" => build_3024030(raw),
        "3025010" => build_3025010(raw),
        _ => Ok(None),
    }
}

fn build_3024020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "302402001")?;
    let s2 = find_skill(raw, "302402002")?;
    let s3 = find_skill(raw, "302402003")?;
    let s4 = find_skill(raw, "302402004")?;
    let s5 = find_skill(raw, "302402005")?;
    let sp = find_skill(raw, "302402006")?;
    let exit_toughness_damage = u16::try_from(scaled_u32(
        s4.params.get(2).copied().ok_or_else(|| {
            BattleError::UnsupportedData("enemy 3024020 missing exit toughness".into())
        })? / 3.0,
        "exit_toughness",
        "3024020",
    )?)
    .map_err(|_| BattleError::UnsupportedData("enemy 3024020 exit toughness overflow".into()))?;
    let molten_energy_max = u8::try_from(param_turns(raw, s4, 5)?)
        .map_err(|_| BattleError::UnsupportedData("enemy 3024020 molten energy overflow".into()))?;
    let burn_multiplier_bp = u16::try_from(param_bp(raw, s5, 1)?).map_err(|_| {
        BattleError::UnsupportedData("enemy 3024020 burn multiplier overflow".into())
    })?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: boss_action(Skill::SamCombustionBlastAttack {
                element: Element::Fire,
                normal_main_bp: param_bp(raw, s2, 0)?,
                normal_adj_bp: param_bp(raw, s2, 1)?,
                enhanced_main_bp: param_bp(raw, s2, 2)?,
                enhanced_adj_bp: param_bp(raw, s2, 3)?,
                sp_hit_milli: sp_milli(raw, s2)?,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: boss_action(Skill::SamEnterSecondaryCombustion),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: boss_action(Skill::SamSupernovaOverload {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
                burn_multiplier_bp,
                burn_turns: param_turns(raw, s5, 2)?,
                burn_chance_bp: param_bp(raw, s5, 3)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::BossesB(Ai::Sam))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::SamSecondaryCombustion {
            speed_bonus_bp: param_bp(raw, s4, 0)?,
            self_hp_cost_bp: param_bp(raw, s4, 1)?,
            exit_toughness_damage,
            enhanced_dmg_bonus_bp: param_bp(raw, s4, 3)?,
            exit_vuln_bp: param_bp(raw, s4, 4)?,
            molten_energy_max,
            burning_sp_hp_floor_bp: param_bp(raw, sp, 0)?,
            burning_sp_bonus_fire_bp: param_bp(raw, sp, 2)?,
            burning_sp_hp_cost_atk_bp: param_bp(raw, sp, 3)?,
            heal_reduction_bp: param_bp(raw, sp, 4)?,
        },
        skills,
    }))
}
fn build_3024030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "302403001")?; // 恶变鞘翅 params=[2.4, 0.3], spHit=10
    let s2 = find_skill(raw, "302403002")?; // 饕虐外肢 params=[2.4, 1.8, 0.3], spHit=10
    let s3 = find_skill(raw, "302403003")?; // 侵掠，撕碎，进食 params=[3, 0.4], spHit=10
    let s4 = find_skill(raw, "302403004")?; // 分裂，腐化，吞吃 params=[0.5, 0.5, 2, 2]
    let s5 = find_skill(raw, "302403005")?; // 荒潮到临，蝗灾示死 params=[3, 0.5], spHit=10
    let s6 = find_skill(raw, "302403006")?; // 原始饥饿 params=[20, 2]
    let sp1 = find_skill(raw, "302403007")?; // 旋覆甲壳 params=[0.01, 0.1, 0.15]
    let sp3 = find_skill(raw, "302403009")?; // 诸界噩兆，蚀生虫鸣 params=[1, 5, 0.75, 0.25]
    let s1_pre = find_skill(raw, "302403010")?; // Skill01Pre spHit=10
    let summon_count = u8::try_from(param_turns(raw, s4, 2)?).unwrap_or(2);
    let instinct_per_hit = u8::try_from(param_turns(raw, sp3, 0)?).unwrap_or(1);
    let instinct_threshold = u8::try_from(param_turns(raw, sp3, 1)?).unwrap_or(5);
    let speed_flat_micros = u64::from(scaled_u32(
        s6.params.first().copied().unwrap_or(20.0) * 1_000_000.0,
        "speed",
        &raw.id,
    )?);
    let skills = vec![
        EnemySkillPlan {
            id: s1_pre.id.clone(),
            action: boss_action(Skill::SamSingleAttack {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s1, 0)?,
                extra_per_sting_bp: 0,
                sp_hit_milli: sp_milli(raw, s1_pre)?,
            }),
        },
        EnemySkillPlan {
            id: s1.id.clone(),
            action: boss_action(Skill::SamSingleAttack {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s1, 0)?,
                extra_per_sting_bp: param_bp(raw, s1, 1)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: boss_action(Skill::SamBlastAttack {
                element: Element::Fire,
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adj_multiplier_bp: param_bp(raw, s2, 1)?,
                extra_per_sting_bp: param_bp(raw, s2, 2)?,
                sp_hit_milli: sp_milli(raw, s2)?,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: boss_action(Skill::SamSingleAttack {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s3, 0)?,
                extra_per_sting_bp: param_bp(raw, s3, 1)?,
                sp_hit_milli: sp_milli(raw, s3)?,
            }),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: boss_action(Skill::SamGeneReplication {
                speed_ratio_bp: param_bp(raw, s4, 0)?,
                predator_break_bp: param_bp(raw, s4, 1)?,
                summon_count,
                predator_turns: param_turns(raw, s4, 3)?,
            }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: boss_action(Skill::SamSwarmApocalypse {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s5, 0)?,
                extra_per_sting_bp: param_bp(raw, s5, 1)?,
                sp_hit_milli: sp_milli(raw, s5)?,
            }),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: boss_action(Skill::SamPrimalHunger {
                speed_flat_micros,
                turns: param_turns(raw, s6, 1)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::BossesB(
            Ai::SamSwarm,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "8022012".into(),
            "8022012".into(),
            "8022012".into(),
            "8022012".into(),
        ],
        passive: EnemyPassiveKind::SamSwarmBoss {
            erosion_ratio_bp: param_bp(raw, sp1, 2)?,
            instinct_per_hit,
            instinct_threshold,
            exit_vuln_bp: param_bp(raw, sp3, 3)?,
        },
        skills,
    }))
}
fn build_3025010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "302501001")?; // 幽雅的 params=[3], spHit=10
    let s2 = find_skill(raw, "302501002")?; // 庄严的 params=[4], spHit=10
    let s3 = find_skill(raw, "302501003")?; // 在梦中的 params=[2, 2]
    let s4 = find_skill(raw, "302501004")?; // 渐快
    let s42 = find_skill(raw, "302501005")?; // 渐强
    let s5 = find_skill(raw, "302501006")?; // 翩翩起舞的 params=[2.4]
    let s52 = find_skill(raw, "302501007")?; // 翩翩起舞的(失败)
    let s6 = find_skill(raw, "302501008")?; // 暴风骤雨的 params=[5, 3, 0.75], spHit=15
    let s7 = find_skill(raw, "302501009")?; // 渐宽广 params=[0.125, 0.3, 0.75]
    let s9 = find_skill(raw, "302501011")?; // 太初有道
    let s10 = find_skill(raw, "302501012")?; // 太初有为 params=[7.5], spHit=15
    let sp1 = find_skill(raw, "302501013")?; // 造物的工 params=[0.3, 0.6, 9, 0.5]
    let sp2 = find_skill(raw, "302501014")?; // 有如大梦 params=[0.75, 0.5, 1, 4, 2]
    let p3_layers = u8::try_from(param_turns(raw, sp1, 2)?).unwrap_or(9);
    let p3_break_delay_bp = u16::try_from(param_bp(raw, sp1, 0)?).unwrap_or(3_000);
    let echo_break_delay_bp = u16::try_from(param_bp(raw, sp2, 1)?).unwrap_or(5_000);
    let light_dr_bp = 10_000_u32.saturating_sub(param_bp(raw, s7, 2)?);
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::InflictAlienDream {
                aoe: false,
                base_chance_bp: 10_000,
                turns: param_turns(raw, s3, 1)?,
                vuln_bp: 5_000,
                heal_ratio_bp: 1_000,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: boss_action(Skill::SundayCharge {
                next_is_phase2: false,
            }),
        },
        EnemySkillPlan {
            id: s42.id.clone(),
            action: boss_action(Skill::SundayCharge {
                next_is_phase2: true,
            }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: boss_action(Skill::SundayChorusDance {
                echo_multiplier_bp: param_bp(raw, s5, 0)?,
                failed: false,
            }),
        },
        EnemySkillPlan {
            id: s52.id.clone(),
            action: boss_action(Skill::SundayChorusDance {
                echo_multiplier_bp: 0,
                failed: true,
            }),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: boss_action(Skill::SundayTempest {
                main_multiplier_bp: param_bp(raw, s6, 0)?,
                echo_multiplier_bp: param_bp(raw, s6, 1)?,
                sp_hit_milli: sp_milli(raw, s6)?,
            }),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: boss_action(Skill::SundayInTheLight {
                shield_max_hp_bp: param_bp(raw, s7, 0)?,
                dmg_bonus_bp: param_bp(raw, s7, 1)?,
                dr_bp: light_dr_bp,
            }),
        },
        EnemySkillPlan {
            id: s9.id.clone(),
            action: boss_action(Skill::SundayWordCharge),
        },
        EnemySkillPlan {
            id: s10.id.clone(),
            action: boss_action(Skill::SundayWordUnleash {
                multiplier_bp: param_bp(raw, s10, 0)?,
                sp_hit_milli: sp_milli(raw, s10)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::BossesB(Ai::Sunday))),
        actions_per_turn: 2,
        summon_specs: vec![
            "3022010".into(),
            "3022010".into(),
            "3022010".into(),
            "3022010".into(),
        ],
        passive: EnemyPassiveKind::SundayChoir {
            p12_layers: 3,
            p3_layers,
            p3_hp_ratio_bp: param_bp(raw, sp1, 3)?,
            p3_stance_ratio_bp: param_bp(raw, sp1, 1)?,
            p3_break_delay_bp,
            echo_break_delay_bp,
            shield_ratio_bp: param_bp(raw, sp2, 1)?,
        },
        skills,
    }))
}
