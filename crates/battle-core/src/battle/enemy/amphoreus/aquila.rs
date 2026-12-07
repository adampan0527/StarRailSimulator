//! Amphoreus boss: Aquila (至高，至阳，天空的化身) kit and AI.

mod resolve;

use crate::{BattleError, rng::Rng};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
    catalog::{RawEnemy, scaled_u32},
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Aquila,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    AquilaP1SweepAttack {
        base_bp: u32,
        temp_scale_bp: u32,
        temp_add: u32,
        sp_hit_milli: u32,
    },
    AquilaP1AoeAttack {
        base_bp: u32,
        temp_scale_bp: u32,
        temp_add: u32,
        delay_bp: u16,
        repair_both: bool,
        sp_hit_milli: u32,
    },
    AquilaP1ChargeHelium {
        initial_helium: u8,
    },
    AquilaP1UnleashHelium {
        base_bp: u32,
        sp_hit_milli: u32,
    },
    AquilaP2SweepAttack {
        base_bp: u32,
        thunder_add: u8,
        sp_hit_milli: u32,
    },
    AquilaP2AoeAttack {
        base_bp: u32,
        thunder_add: u8,
        repair_both: bool,
        sp_hit_milli: u32,
    },
    AquilaP2ChargeIonized {
        thunder_add: u8,
    },
    AquilaP2UnleashThunder {
        base_bp: u32,
        max_consume: u8,
        sp_hit_milli: u32,
    },
    AquilaP3SingleCorrupt {
        base_bp: u32,
        corruption: u32,
        sp_hit_milli: u32,
    },
    AquilaP3SharedAoe {
        base_bp: u32,
        sp_hit_milli: u32,
    },
    AquilaP3ChargeDarkTide,
    AquilaP3UnleashDarkTide {
        base_bp: u32,
        corruption: u32,
        sp_hit_milli: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "4015011" => build_4015011(raw),
        _ => Ok(None),
    }
}

fn build_4015011(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let sp01 = find_skill(raw, "401501111")?;
    let sp02 = find_skill(raw, "401501112")?;
    let sp04 = find_skill(raw, "401501114")?;
    let part_break_toughness = u16::try_from(scaled_u32(
        sp01.params.get(5).copied().unwrap_or(120.0) / 3.0,
        "part_break_toughness",
        "4015011",
    )?)
    .unwrap_or(40);
    let mut skills = build_4015011_p1_skills(raw)?;
    skills.extend(build_4015011_p2_p3_skills(raw)?);
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::Aquila(Ai::Aquila))),
        actions_per_turn: 2,
        summon_specs: vec![
            "4012090".into(),
            "4012091".into(),
            "4012080".into(),
            "4012080".into(),
        ],
        passive: EnemyPassiveKind::AquilaBoss {
            part_break_toughness,
            temp_dmg_bonus_per_deg_bp: param_bp(raw, sp04, 2)?,
            temp_dot_atk_bp: param_bp(raw, sp04, 0)?,
            thunder_self_dmg_bp: param_bp(raw, sp02, 1)?,
            thunder_kill_shift: u8::try_from(param_turns(raw, sp02, 4)?).unwrap_or(5),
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
        Ai::Aquila => select_aquila(state, ctx, rng),
    }
}

fn select_aquila(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01P1
            }
            2 => {
                state.ai_flag = if ctx.has_more_actions { 7 } else { 3 };
                Some(1) // Skill02P1
            }
            7 => {
                state.ai_flag = 3;
                Some(0) // Skill01P1
            }
            3 => {
                state.ai_flag = 4;
                Some(2) // Skill03P1
            }
            4 => {
                if ctx.has_more_actions {
                    state.ai_flag = 8;
                    Some(2) // Skill03P1
                } else {
                    state.ai_flag = 5;
                    Some(3) // Skill04P1
                }
            }
            8 => {
                state.ai_flag = 5;
                Some(3) // Skill04P1
            }
            _ => {
                state.ai_flag = 1;
                Some(4) // Skill05P1
            }
        }
    } else if state.boss_phase == 2 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(5) // Skill01P2
            }
            2 => {
                state.ai_flag = if ctx.has_more_actions { 7 } else { 3 };
                Some(6) // Skill02P2
            }
            7 => {
                state.ai_flag = 3;
                Some(5) // Skill01P2
            }
            3 => {
                state.ai_flag = 4;
                Some(7) // Skill03P2
            }
            4 => {
                if ctx.has_more_actions {
                    state.ai_flag = 8;
                    Some(7) // Skill03P2
                } else {
                    state.ai_flag = 5;
                    Some(8) // Skill04P2
                }
            }
            8 => {
                state.ai_flag = 5;
                Some(8) // Skill04P2
            }
            _ => {
                state.ai_flag = 1;
                Some(9) // Skill05P2
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                if ctx.has_more_actions {
                    state.ai_flag = 2;
                    Some(11) // Skill02P3
                } else {
                    state.ai_flag = 1;
                    Some(10) // Skill01P3
                }
            }
            2 => {
                state.ai_flag = 3;
                Some(10) // Skill01P3
            }
            3 => {
                state.ai_flag = 4;
                Some(11) // Skill02P3
            }
            4 => {
                state.ai_flag = 5;
                Some(12) // Skill03P3
            }
            _ => {
                state.ai_flag = 1;
                Some(13) // Skill04P3
            }
        }
    }
}

fn build_4015011_p1_skills(raw: &RawEnemy) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s1p1 = find_skill(raw, "401501101")?;
    let s2p1 = find_skill(raw, "401501102")?;
    let s3p1 = find_skill(raw, "401501103")?;
    let s4p1 = find_skill(raw, "401501104")?;
    let s5p1 = find_skill(raw, "401501105")?;
    Ok(vec![
        EnemySkillPlan {
            id: s1p1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(Skill::AquilaP1SweepAttack {
                base_bp: param_bp(raw, s1p1, 0)?,
                temp_scale_bp: param_bp(raw, s1p1, 1)?,
                temp_add: param_turns(raw, s1p1, 2)?,
                sp_hit_milli: sp_milli(raw, s1p1)?,
            })),
        },
        EnemySkillPlan {
            id: s2p1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(Skill::AquilaP1AoeAttack {
                base_bp: param_bp(raw, s2p1, 0)?,
                temp_scale_bp: param_bp(raw, s2p1, 1)?,
                temp_add: param_turns(raw, s2p1, 2)?,
                delay_bp: 0,
                repair_both: false,
                sp_hit_milli: sp_milli(raw, s2p1)?,
            })),
        },
        EnemySkillPlan {
            id: s3p1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(Skill::AquilaP1AoeAttack {
                base_bp: param_bp(raw, s3p1, 0)?,
                temp_scale_bp: param_bp(raw, s3p1, 1)?,
                temp_add: param_turns(raw, s3p1, 3)?,
                delay_bp: u16::try_from(param_bp(raw, s3p1, 2)?).unwrap_or(500),
                repair_both: true,
                sp_hit_milli: sp_milli(raw, s3p1)?,
            })),
        },
        EnemySkillPlan {
            id: s4p1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(
                Skill::AquilaP1ChargeHelium {
                    initial_helium: u8::try_from(param_turns(raw, s4p1, 0)?).unwrap_or(40),
                },
            )),
        },
        EnemySkillPlan {
            id: s5p1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(
                Skill::AquilaP1UnleashHelium {
                    base_bp: param_bp(raw, s5p1, 0)?,
                    sp_hit_milli: sp_milli(raw, s5p1)?,
                },
            )),
        },
    ])
}

fn build_4015011_p2_p3_skills(raw: &RawEnemy) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s1p2 = find_skill(raw, "401501106")?;
    let s2p2 = find_skill(raw, "401501107")?;
    let s3p2 = find_skill(raw, "401501108")?;
    let s4p2 = find_skill(raw, "401501109")?;
    let s5p2 = find_skill(raw, "401501110")?;
    let s1p3 = find_skill(raw, "401501116")?;
    let s2p3 = find_skill(raw, "401501117")?;
    let s3p3 = find_skill(raw, "401501118")?;
    let s4p3 = find_skill(raw, "401501119")?;
    Ok(vec![
        EnemySkillPlan {
            id: s1p2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(Skill::AquilaP2SweepAttack {
                base_bp: param_bp(raw, s1p2, 0)?,
                thunder_add: u8::try_from(param_turns(raw, s1p2, 1)?).unwrap_or(5),
                sp_hit_milli: sp_milli(raw, s1p2)?,
            })),
        },
        EnemySkillPlan {
            id: s2p2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(Skill::AquilaP2AoeAttack {
                base_bp: param_bp(raw, s2p2, 0)?,
                thunder_add: u8::try_from(param_turns(raw, s2p2, 1)?).unwrap_or(5),
                repair_both: false,
                sp_hit_milli: sp_milli(raw, s2p2)?,
            })),
        },
        EnemySkillPlan {
            id: s3p2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(Skill::AquilaP2AoeAttack {
                base_bp: param_bp(raw, s3p2, 0)?,
                thunder_add: u8::try_from(param_turns(raw, s3p2, 1)?).unwrap_or(5),
                repair_both: true,
                sp_hit_milli: sp_milli(raw, s3p2)?,
            })),
        },
        EnemySkillPlan {
            id: s4p2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(
                Skill::AquilaP2ChargeIonized {
                    thunder_add: u8::try_from(param_turns(raw, s4p2, 0)?).unwrap_or(20),
                },
            )),
        },
        EnemySkillPlan {
            id: s5p2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(
                Skill::AquilaP2UnleashThunder {
                    base_bp: param_bp(raw, s5p2, 0)?,
                    max_consume: u8::try_from(param_turns(raw, s5p2, 1)?).unwrap_or(20),
                    sp_hit_milli: sp_milli(raw, s5p2)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s1p3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(
                Skill::AquilaP3SingleCorrupt {
                    base_bp: param_bp(raw, s1p3, 0)?,
                    corruption: param_turns(raw, s1p3, 2)?,
                    sp_hit_milli: sp_milli(raw, s1p3)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s2p3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(Skill::AquilaP3SharedAoe {
                base_bp: param_bp(raw, s2p3, 0)?,
                sp_hit_milli: sp_milli(raw, s2p3)?,
            })),
        },
        EnemySkillPlan {
            id: s3p3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(
                Skill::AquilaP3ChargeDarkTide,
            )),
        },
        EnemySkillPlan {
            id: s4p3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Aquila(
                Skill::AquilaP3UnleashDarkTide {
                    base_bp: param_bp(raw, s4p3, 0)?,
                    corruption: param_turns(raw, s1p3, 1)?,
                    sp_hit_milli: sp_milli(raw, s4p3)?,
                },
            )),
        },
    ])
}
