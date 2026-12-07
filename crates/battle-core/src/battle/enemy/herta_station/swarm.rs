//! Herta Space Station Swarm family: True Sting, Starcrusher Swarm King, Juvenile/Lesser/Gnaw Stings.
//! Handles kit construction, AI selection, Weakness Break transitions, and Swarm skill resolution.

mod resolve;

use crate::{BattleError, fixture::Element};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyDotScale, EnemyOnHit, EnemyPassiveKind,
    EnemySkillAction, EnemySkillPlan,
    catalog::{RawEnemy, scaled_u32},
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

const TRUE_STING_ID: &str = "8024011";
const STARCRUSHER_ID: &str = "8025010";
const JUVENILE_STING_ID: &str = "8022010";
const LESSER_STING_ID: &str = "8022020";
const GNAW_STING_ID: &str = "8022030";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    LesserSting,
    TrueStingBoss,
    StarcrusherSwarmKing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    StingHornAttack {
        element: Element,
        hit_count: u8,
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
    },
    BlastSelfDestructOutrage {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
        outrage_chance_bp: u32,
        outrage_turns: u32,
    },
    TrueStingDetonateWindShear {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    TrueStingBreed,
    TrueStingSwarmOnslaught {
        main_multiplier_bp: u32,
        sp_hit_milli: u32,
        wind_shear_bp: u16,
        wind_shear_turns: u32,
        wind_shear_max_stacks: u8,
        minion_multiplier_bp: u32,
        minion_sp_hit_milli: u32,
        rally_minions: bool,
    },
    StarcrusherRadiantVenom {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        entangle_chance_bp: u32,
        entangle_delay_bp: u16,
        entangle_dot_bp: u16,
    },
    StarcrusherCarapace {
        is_phase2: bool,
        dr_bp: u32,
        next_turn_delay_ratio_bp: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        TRUE_STING_ID => build_true_sting(raw).map(Some),
        STARCRUSHER_ID => build_starcrusher(raw).map(Some),
        JUVENILE_STING_ID => build_juvenile_sting(raw).map(Some),
        LESSER_STING_ID => build_lesser_sting(raw).map(Some),
        GNAW_STING_ID => build_gnaw_sting(raw).map(Some),
        _ => Ok(None),
    }
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match ai {
        Ai::LesserSting => match state.ai_flag {
            2 => {
                state.ai_flag = 1;
                Some(1) // Skill02 引爆扩散
            }
            _ => {
                state.ai_flag = 2;
                Some(0) // Skill01 预备兵器
            }
        },
        Ai::TrueStingBoss => select_true_sting_skill(state, ctx),
        Ai::StarcrusherSwarmKing => select_starcrusher_skill(state, ctx),
    }
}

pub(super) fn on_weakness_broken(ai: Ai, state: &mut EnemyRuntimeState) -> Option<bool> {
    match ai {
        Ai::LesserSting => {
            let had_enhanced = state.enhanced_state;
            state.enhanced_state = false;
            state.ai_flag = 1;
            Some(had_enhanced)
        }
        Ai::TrueStingBoss => {
            let mut had_enhanced = false;
            if state.enhanced_state {
                had_enhanced = true;
                state.enhanced_state = false;
                if state.ai_flag == 5 {
                    state.ai_flag = 6;
                }
            }
            Some(had_enhanced)
        }
        Ai::StarcrusherSwarmKing => {
            // Carapace break splash, Vulnerability, and Phase 2 charge cancellation are handled in passive break hooks.
            Some(false)
        }
    }
}

fn select_true_sting_skill(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                if ctx.living_dark_team_count < 5 {
                    Some(3) // Skill04 繁殖
                } else {
                    Some(2) // Skill03 飓风
                }
            }
            2 => {
                state.ai_flag = 3;
                Some(0) // Skill01 作战时刻
            }
            3 => {
                state.ai_flag = 4;
                Some(2) // Skill03 飓风
            }
            4 => {
                state.ai_flag = 5;
                Some(0) // Skill01 作战时刻
            }
            5 => {
                state.ai_flag = 6;
                Some(1) // Skill02 战争兵器
            }
            _ => {
                state.ai_flag = 1;
                Some(2) // Skill03 飓风
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                if ctx.living_dark_team_count < 5 {
                    Some(3) // Skill04 繁殖
                } else {
                    Some(2) // Skill03 飓风
                }
            }
            2 => {
                state.ai_flag = 3;
                Some(0) // Skill01 作战时刻
            }
            3 => {
                state.ai_flag = 4;
                Some(2) // Skill03 飓风
            }
            4 => {
                if ctx.has_more_actions {
                    state.ai_flag = 4;
                    Some(0) // Skill01 作战时刻
                } else if ctx.living_dark_team_count < 3 {
                    state.ai_flag = 7;
                    Some(1) // Skill02 战争兵器
                } else {
                    state.ai_flag = 5;
                    Some(4) // Skill05 指挥准备
                }
            }
            5 => {
                state.ai_flag = 6;
                if ctx.living_swarm_teammates < 1 {
                    Some(6) // Skill07 虫群突袭 (solo)
                } else {
                    Some(5) // Skill06 虫群突袭 (swarm)
                }
            }
            6 => {
                state.ai_flag = 1;
                Some(1) // Skill02 战争兵器
            }
            _ => {
                state.ai_flag = 1;
                Some(0) // Skill01 作战时刻
            }
        }
    }
}

fn select_starcrusher_skill(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 王虫炮
            }
            2 => {
                state.ai_flag = 3;
                Some(2) // Skill03 热解死光
            }
            3 => {
                state.ai_flag = 4;
                Some(1) // Skill02 辐裂蛰毒
            }
            4 => {
                if ctx.has_more_actions {
                    state.ai_flag = 4;
                    Some(1) // Skill02 辐裂蛰毒
                } else {
                    state.ai_flag = 5;
                    Some(3) // Skill04 孳孽虫甲
                }
            }
            5 => {
                state.ai_flag = 6;
                Some(2) // Skill03 热解死光
            }
            _ => {
                state.ai_flag = 1;
                Some(0) // Skill01 王虫炮
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(1) // Skill02 辐裂蛰毒
            }
            2 => {
                if ctx.has_more_actions {
                    state.ai_flag = 2;
                    Some(1) // Skill02 辐裂蛰毒
                } else {
                    state.ai_flag = 3;
                    Some(4) // Skill05 孕灾虫甲
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(5) // Skill06 坍星之卵
            }
            _ => {
                state.ai_flag = 1;
                Some(0) // Skill01 王虫炮
            }
        }
    }
}

fn swarm_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::HertaStation(super::Skill::Swarm(skill))
}

fn deathrattle_toughness(
    raw: &RawEnemy,
    sp: &super::super::catalog::RawSkill,
) -> Result<u16, BattleError> {
    let stance_raw = sp.params.get(5).copied().ok_or_else(|| {
        BattleError::InvalidInput(format!("enemy {} skill {} missing param[5]", raw.id, sp.id))
    })?;
    u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id)))
}

fn build_true_sting(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "802401101")?;
    let s2 = find_skill(raw, "802401102")?;
    let s3 = find_skill(raw, "802401103")?;
    let s4 = find_skill(raw, "802401104")?;
    let s5 = find_skill(raw, "802401105")?;
    let s6 = find_skill(raw, "802401106")?;
    let s7 = find_skill(raw, "802401107")?;
    let sp1 = find_skill(raw, "802401108")?;
    let sp2 = find_skill(raw, "802401109")?;
    let s1_stacks = u8::try_from(param_turns(raw, s1, 1)?).unwrap_or(2);
    let ws_dmg_bp = param_u16_bp(raw, s1, 2)?;
    let ws_turns = param_turns(raw, s1, 3)?;
    let ws_max_stacks = u8::try_from(param_turns(raw, s1, 4)?).unwrap_or(5);
    let s6_main_bp = param_bp(raw, s6, 0)?;
    let s6_sp = sp_milli(raw, s6)?;
    let s7_sp = sp_milli(raw, s7)?;
    let dr_toughness = deathrattle_toughness(raw, sp2)?;
    let deathrattle_vuln_stacks = u8::try_from(param_turns(raw, sp2, 1)?).unwrap_or(2);
    let deathrattle_vuln_max_stacks = u8::try_from(param_turns(raw, sp2, 4)?).unwrap_or(10);
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: Some(EnemyOnHit::WindShearStacks {
                    stacks: s1_stacks,
                    scale: EnemyDotScale::Attack(ws_dmg_bp),
                    base_chance_bp: 10_000,
                    turns: ws_turns,
                    max_stacks: ws_max_stacks,
                }),
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: swarm_action(Skill::TrueStingDetonateWindShear {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: Some(EnemyOnHit::Dot {
                    element: Element::Wind,
                    scale: EnemyDotScale::Attack(ws_dmg_bp),
                    base_chance_bp: 10_000,
                    turns: ws_turns,
                }),
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: swarm_action(Skill::TrueStingBreed),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::ChargeSkill,
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: swarm_action(Skill::TrueStingSwarmOnslaught {
                main_multiplier_bp: s6_main_bp,
                sp_hit_milli: s6_sp,
                wind_shear_bp: ws_dmg_bp,
                wind_shear_turns: ws_turns,
                wind_shear_max_stacks: ws_max_stacks,
                minion_multiplier_bp: 20_000,
                minion_sp_hit_milli: 10_000,
                rally_minions: true,
            }),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: swarm_action(Skill::TrueStingSwarmOnslaught {
                main_multiplier_bp: s6_main_bp,
                sp_hit_milli: s7_sp,
                wind_shear_bp: ws_dmg_bp,
                wind_shear_turns: ws_turns,
                wind_shear_max_stacks: ws_max_stacks,
                minion_multiplier_bp: 20_000,
                minion_sp_hit_milli: 10_000,
                rally_minions: false,
            }),
        },
    ];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::HertaStation(super::Ai::Swarm(
            Ai::TrueStingBoss,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            JUVENILE_STING_ID.into(),
            JUVENILE_STING_ID.into(),
            JUVENILE_STING_ID.into(),
            JUVENILE_STING_ID.into(),
            LESSER_STING_ID.into(),
            LESSER_STING_ID.into(),
            LESSER_STING_ID.into(),
            LESSER_STING_ID.into(),
        ],
        passive: EnemyPassiveKind::TrueStingSwarm {
            pheromone_dmg_per_stack_bp: param_bp(raw, sp1, 0)?,
            deathrattle_element: Element::Wind,
            deathrattle_max_hp_ratio_bp: param_bp(raw, sp2, 0)?,
            deathrattle_toughness: dr_toughness,
            deathrattle_vuln_stacks,
            deathrattle_vuln_per_stack_bp: param_bp(raw, sp2, 2)?,
            deathrattle_vuln_max_stacks,
            deathrattle_vuln_turns: param_turns(raw, sp2, 3)?,
        },
        skills,
    })
}

fn build_starcrusher(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "802501001")?;
    let s2 = find_skill(raw, "802501002")?;
    let s3 = find_skill(raw, "802501003")?;
    let s4 = find_skill(raw, "802501005")?;
    let s5 = find_skill(raw, "802501007")?;
    let s6 = find_skill(raw, "802501006")?;
    let s8 = find_skill(raw, "802501008")?;
    let sp = find_skill(raw, "802501009")?;
    let s3_sp = sp_milli(raw, s3)?;
    let carapace_dr_bp = param_bp(raw, s4, 5)?;
    let break_vuln_stacks = u8::try_from(param_turns(raw, s4, 1)?).unwrap_or(5);
    let break_vuln_max_stacks = u8::try_from(param_turns(raw, s4, 4)?).unwrap_or(10);
    let dr_toughness = deathrattle_toughness(raw, sp)?;
    let deathrattle_vuln_stacks = u8::try_from(param_turns(raw, sp, 1)?).unwrap_or(1);
    let deathrattle_vuln_max_stacks = u8::try_from(param_turns(raw, sp, 4)?).unwrap_or(10);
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
            action: swarm_action(Skill::StarcrusherRadiantVenom {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                entangle_chance_bp: 10_000,
                entangle_delay_bp: param_u16_bp(raw, s2, 1)?,
                entangle_dot_bp: param_u16_bp(raw, s2, 2)?,
            }),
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
            id: s4.id.clone(),
            action: swarm_action(Skill::StarcrusherCarapace {
                is_phase2: false,
                dr_bp: carapace_dr_bp,
                next_turn_delay_ratio_bp: 15_000,
            }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: swarm_action(Skill::StarcrusherCarapace {
                is_phase2: true,
                dr_bp: carapace_dr_bp,
                next_turn_delay_ratio_bp: 12_500,
            }),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s6, 0)?,
                sp_hit_milli: sp_milli(raw, s6)?,
                on_hit: None,
            },
        },
    ];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::HertaStation(super::Ai::Swarm(
            Ai::StarcrusherSwarmKing,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            GNAW_STING_ID.into(),
            GNAW_STING_ID.into(),
            GNAW_STING_ID.into(),
            GNAW_STING_ID.into(),
            LESSER_STING_ID.into(),
            LESSER_STING_ID.into(),
            LESSER_STING_ID.into(),
            LESSER_STING_ID.into(),
        ],
        passive: EnemyPassiveKind::StarcrusherCarapace {
            phase2_max_hp_ratio_bp: param_bp(raw, s8, 0)?,
            carapace_dr_bp,
            break_vuln_stacks,
            break_vuln_per_stack_bp: param_bp(raw, s4, 2)?,
            break_vuln_max_stacks,
            break_vuln_turns: param_turns(raw, s4, 3)?,
            deathrattle_max_hp_ratio_bp: param_bp(raw, sp, 0)?,
            deathrattle_toughness: dr_toughness,
            deathrattle_vuln_stacks,
            deathrattle_vuln_per_stack_bp: param_bp(raw, sp, 2)?,
            deathrattle_vuln_max_stacks,
            deathrattle_vuln_turns: param_turns(raw, sp, 3)?,
        },
        skills,
    })
}

fn build_juvenile_sting(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "802201001")?;
    let sp = find_skill(raw, "802201004")?;
    let toughness = deathrattle_toughness(raw, sp)?;
    let vuln_stacks_added = u8::try_from(param_turns(raw, sp, 1)?).unwrap_or(1);
    let vuln_max_stacks = u8::try_from(param_turns(raw, sp, 4)?).unwrap_or(10);
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SingleAttack {
            element: Element::Wind,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            on_hit: Some(EnemyOnHit::Dot {
                element: Element::Wind,
                scale: EnemyDotScale::Attack(param_u16_bp(raw, s1, 2)?),
                base_chance_bp: 10_000,
                turns: param_turns(raw, s1, 3)?,
            }),
        },
    }];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: vec![
            JUVENILE_STING_ID.into(),
            JUVENILE_STING_ID.into(),
            JUVENILE_STING_ID.into(),
            JUVENILE_STING_ID.into(),
        ],
        passive: EnemyPassiveKind::JuvenileStingSplit {
            element: Element::Wind,
            caster_max_hp_ratio_bp: param_bp(raw, sp, 0)?,
            toughness,
            vuln_stacks_added,
            vuln_per_stack_bp: param_bp(raw, sp, 2)?,
            vuln_max_stacks,
            vuln_turns: param_turns(raw, sp, 3)?,
            split_delay_ratio_bp: 5_000,
        },
        skills,
    })
}

fn build_lesser_sting(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "802202001")?;
    let s2 = find_skill(raw, "802202002")?;
    let sp = find_skill(raw, "802202004")?;
    let toughness = deathrattle_toughness(raw, sp)?;
    let vuln_stacks_added = u8::try_from(param_turns(raw, sp, 1)?).unwrap_or(2);
    let vuln_max_stacks = u8::try_from(param_turns(raw, sp, 4)?).unwrap_or(10);
    let s2_sp = sp_milli(raw, s2)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::ChargeSkill,
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: swarm_action(Skill::BlastSelfDestructOutrage {
                element: Element::Wind,
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: s2_sp,
                adjacent_sp_hit_milli: s2_sp,
                outrage_chance_bp: 10_000,
                outrage_turns: param_turns(raw, s2, 2)?,
            }),
        },
    ];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::HertaStation(super::Ai::Swarm(
            Ai::LesserSting,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DeathrattleStingBurst {
            element: Element::Wind,
            caster_max_hp_ratio_bp: param_bp(raw, sp, 0)?,
            toughness,
            vuln_stacks_added,
            vuln_per_stack_bp: param_bp(raw, sp, 2)?,
            vuln_max_stacks,
            vuln_turns: param_turns(raw, sp, 3)?,
        },
        skills,
    })
}

fn build_gnaw_sting(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "802203001")?;
    let sp = find_skill(raw, "802203002")?;
    let toughness = deathrattle_toughness(raw, sp)?;
    let vuln_max_stacks = u8::try_from(param_turns(raw, sp, 4)?).unwrap_or(10);
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: swarm_action(Skill::StingHornAttack {
            element: Element::Quantum,
            hit_count: 2,
            total_multiplier_bp: param_bp(raw, s1, 0)?,
            total_sp_hit_milli: sp_milli(raw, s1)?,
        }),
    }];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DeathrattleStingBurst {
            element: Element::Quantum,
            caster_max_hp_ratio_bp: param_bp(raw, sp, 0)?,
            toughness,
            vuln_stacks_added: 1,
            vuln_per_stack_bp: param_bp(raw, sp, 2)?,
            vuln_max_stacks,
            vuln_turns: param_turns(raw, sp, 3)?,
        },
        skills,
    })
}
