//! Herta Space Station Fragmentum enemies: Ice Out of Space, Blaze Out of Space, Imaginary Weaver.
//! Handles kit construction, AI selection, and Weakness Break state transitions.

use crate::{BattleError, fixture::Element};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyDotScale, EnemyOnHit, EnemyPassiveKind,
    EnemySkillAction, EnemySkillPlan,
    catalog::{RawEnemy, scaled_u32},
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
    runtime::EnemyRuntimeState,
};

const ICE_OUT_OF_SPACE_ID: &str = "8003010";
const BLAZE_OUT_OF_SPACE_ID: &str = "8003020";
const IMAGINARY_WEAVER_ID: &str = "8002010";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    IceOutOfSpace,
    BlazeOutOfSpace,
    ImaginaryWeaver,
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        ICE_OUT_OF_SPACE_ID => build_ice_out_of_space(raw).map(Some),
        BLAZE_OUT_OF_SPACE_ID => build_blaze_out_of_space(raw).map(Some),
        IMAGINARY_WEAVER_ID => build_imaginary_weaver(raw).map(Some),
        _ => Ok(None),
    }
}

pub(super) fn select_skill(ai: Ai, state: &mut EnemyRuntimeState) -> Option<usize> {
    match ai {
        Ai::IceOutOfSpace => match (state.ai_phase, state.ai_flag) {
            (1, 1) => {
                state.ai_flag = 2;
                Some(0) // Skill01 叹息之寒
            }
            (1, _) => {
                state.ai_flag = 3;
                Some(1) // Skill02 汲取霜晶 (sets phase=2)
            }
            (_, 3) => {
                state.ai_flag = 1;
                Some(2) // Skill03 永冬之雨
            }
            _ => {
                state.ai_flag = 3;
                Some(0) // Skill01 叹息之寒 (enhanced, prefers frozen)
            }
        },
        Ai::BlazeOutOfSpace => match (state.ai_phase, state.ai_flag) {
            (1, 1) => {
                state.ai_flag = 2;
                Some(0) // Skill01 咆哮之火
            }
            (1, _) => {
                state.ai_flag = 1;
                Some(1) // Skill03 汲取炎华 (sets phase=2)
            }
            (_, 1) => {
                state.ai_flag = 2;
                Some(2) // Skill05 净炎之雨
            }
            _ => {
                state.ai_flag = 1;
                Some(3) // Skill07 熔聚
            }
        },
        Ai::ImaginaryWeaver => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(2) // Skill03 颂歌震荡 (Blast + 后手 +100% DMG)
            }
            _ => {
                state.ai_flag = 1;
                if state.enhanced_state {
                    Some(1) // Skill02 颂歌爆发 (3-hit boosted Single, clears 后手)
                } else {
                    Some(0) // Skill01 颂歌光束 (unboosted fallback)
                }
            }
        },
    }
}

pub(super) fn on_weakness_broken(ai: Ai, state: &mut EnemyRuntimeState) -> Option<bool> {
    match ai {
        Ai::ImaginaryWeaver => {
            // XP_Minion02_00_Attack (后手) has OnBeingBreak -> RemoveSelfModifier; AIFlag persists.
            let had_enhanced = state.enhanced_state || state.enhanced_damage_bonus_bp > 0;
            state.enhanced_state = false;
            state.enhanced_damage_bonus_bp = 0;
            Some(had_enhanced)
        }
        Ai::IceOutOfSpace | Ai::BlazeOutOfSpace => None,
    }
}

fn build_ice_out_of_space(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "800301001")?;
    let s2 = find_skill(raw, "800301002")?;
    let s3 = find_skill(raw, "800301003")?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttackPreferFrozen {
                element: Element::Ice,
                multiplier_bp: param_bp(raw, s1, 0)?,
                frozen_bonus_bp: param_bp(raw, s1, 4)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::EnterEnhancedState {
                target_phase: 2,
                next_flag: 3,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Ice,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: Some(EnemyOnHit::Freeze {
                    base_chance_bp: param_bp(raw, s3, 2)?,
                    damage_multiplier_bp: param_u16_bp(raw, s3, 3)?,
                    turns: param_turns(raw, s3, 4)?,
                }),
            },
        },
    ];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::HertaStation(super::Ai::Fragmentum(
            Ai::IceOutOfSpace,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    })
}

fn build_blaze_out_of_space(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "800302001")?;
    let s3 = find_skill(raw, "800302002")?;
    let s5 = find_skill(raw, "800302003")?;
    let s7 = find_skill(raw, "800302004")?;
    let total_hits = scaled_u32(
        s5.params.get(4).copied().unwrap_or(5.0),
        "bounceHits",
        &raw.id,
    )?;
    let bounce_count = u8::try_from(total_hits.saturating_sub(1))
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} invalid bounce count", raw.id)))?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: Some(EnemyOnHit::Dot {
                    element: Element::Fire,
                    scale: EnemyDotScale::Attack(param_u16_bp(raw, s1, 3)?),
                    base_chance_bp: param_bp(raw, s1, 1)?,
                    turns: param_turns(raw, s1, 2)?,
                }),
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::EnterEnhancedState {
                target_phase: 2,
                next_flag: 1,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::BounceAttack {
                element: Element::Fire,
                primary_multiplier_bp: param_bp(raw, s5, 0)?,
                primary_sp_hit_milli: sp_milli(raw, s5)?,
                bounce_count,
                bounce_multiplier_bp: param_bp(raw, s5, 0)?,
                bounce_sp_hit_milli: sp_milli(raw, s5)?,
                on_hit: Some(EnemyOnHit::Dot {
                    element: Element::Fire,
                    scale: EnemyDotScale::Attack(param_u16_bp(raw, s5, 3)?),
                    base_chance_bp: param_bp(raw, s5, 1)?,
                    turns: param_turns(raw, s5, 2)?,
                }),
            },
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::SelfAttackBuff {
                attack_bonus_bp: param_bp(raw, s7, 0)?,
            },
        },
    ];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::HertaStation(super::Ai::Fragmentum(
            Ai::BlazeOutOfSpace,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    })
}

fn build_imaginary_weaver(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "800201001")?; // 颂歌光束 params=[2.5], spHit=15
    let s2 = find_skill(raw, "800201002")?; // 颂歌爆发 params=[2.5], spHit=15 (3 hits: 0.3/0.3/0.4)
    let s3 = find_skill(raw, "800201003")?; // 颂歌震荡 params=[2.5, 1], spHit=10
    let _sp = find_skill(raw, "800201004")?; // 虚数护甲 params=[0]
    let s3_mult = param_bp(raw, s3, 0)?;
    let s3_sp = sp_milli(raw, s3)?;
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
            action: EnemySkillAction::SplitSingleAttack {
                element: Element::Imaginary,
                splits_bp: [3_000, 3_000, 4_000],
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                clear_enhanced_after: true,
                set_overheat_after: false,
                on_final_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::BlastAttackGainEnhancedDamage {
                element: Element::Imaginary,
                main_multiplier_bp: s3_mult,
                adjacent_multiplier_bp: s3_mult,
                sp_hit_milli: s3_sp,
                adjacent_sp_hit_milli: s3_sp,
                damage_bonus_bp: param_bp(raw, s3, 1)?,
            },
        },
    ];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::HertaStation(super::Ai::Fragmentum(
            Ai::ImaginaryWeaver,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    })
}
