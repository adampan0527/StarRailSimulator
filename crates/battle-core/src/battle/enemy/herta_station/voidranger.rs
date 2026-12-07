//! Herta Space Station Antimatter Legion Voidranger family: Trampler, Reaver, Distorter, Eliminator.
//! Handles kit construction, AI selection, and Weakness Break preservation rules.

use crate::{BattleError, fixture::Element};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyOnHit, EnemyPassiveKind, EnemySkillAction,
    EnemySkillPlan,
    catalog::RawEnemy,
    kit::{CooldownDecision, EliteKitSpec, find_skill, param_bp, param_u16_bp, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

const TRAMPLER_ID: &str = "8013010";
const REAVER_ID: &str = "8012010";
const DISTORTER_ID: &str = "8012020";
const ELIMINATOR_ID: &str = "8012030";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Trampler,
    Distorter,
    Eliminator,
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        TRAMPLER_ID => build_trampler(raw).map(Some),
        REAVER_ID => build_reaver(raw).map(Some),
        DISTORTER_ID => build_distorter(raw).map(Some),
        ELIMINATOR_ID => build_eliminator(raw).map(Some),
        _ => Ok(None),
    }
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match ai {
        Ai::Trampler => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(1) // Skill02 侵略的铁蹄
            }
            2 => {
                state.ai_flag = 3;
                Some(3) // Skill04 螺旋的弓矢 (lock)
            }
            3 => {
                state.ai_flag = 4;
                if state.locked_target.is_some() {
                    Some(4) // Skill05 强弩的终结
                } else {
                    Some(1) // Skill02 fallback if broken before firing
                }
            }
            4 => {
                state.ai_flag = 5;
                Some(2) // Skill03 战争的践踏 (blast)
            }
            5 => {
                state.ai_flag = 6;
                Some(0) // Skill01 虚实的投影
            }
            _ => {
                state.ai_flag = 1;
                Some(2) // Skill03 战争的践踏 (blast)
            }
        },
        Ai::Distorter => {
            if ctx.living_teammates >= 1 && ctx.living_allies > 1 && !ctx.any_ally_team_locked {
                Some(0) // Skill01 虚无命意 (team TargetLock + 10% Vulnerability)
            } else {
                Some(1) // Skill02 无影虚击 (500% Quantum Single, clears own lock)
            }
        }
        Ai::Eliminator => {
            if state.aux_flag {
                Some(1) // Skill02 热障阻塞 (clears Overheat)
            } else {
                Some(0) // Skill01 虚灼炮攻 (3-hit 400% Imaginary + DetonateMark + Overheat)
            }
        }
    }
}

pub(super) fn on_weakness_broken(ai: Ai) -> Option<bool> {
    match ai {
        Ai::Distorter | Ai::Eliminator => {
            // Neither MMonster_AML_Minion03_00_Target nor MMonster_AML_Minion04_00_Overheat clears on Break.
            Some(false)
        }
        Ai::Trampler => None,
    }
}

fn build_trampler(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "801301001")?;
    let s2 = find_skill(raw, "801301002")?;
    let s3 = find_skill(raw, "801301003")?;
    let s4 = find_skill(raw, "801301004")?;
    let s5 = find_skill(raw, "801301005")?;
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
            action: EnemySkillAction::SingleAttack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Quantum,
                main_multiplier_bp: param_bp(raw, s3, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                adjacent_sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::LockSingleTarget {
                disable_extra_action: false,
                gusto_charges: 0,
                end_turn: false,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::ClearLockAndSingleAttack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
                on_hit: Some(EnemyOnHit::Entanglement {
                    base_chance_bp: 10_000,
                    delay_bp: param_u16_bp(raw, s5, 1)?,
                    damage_multiplier_bp: param_u16_bp(raw, s5, 2)?,
                }),
            },
        },
    ];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::HertaStation(super::Ai::Voidranger(
            Ai::Trampler,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    })
}

fn build_reaver(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "801201001")?; // 狩猎之刃 params=[2.5], spHit=10 (0.25/0.25/0.50)
    let s2 = find_skill(raw, "801201002")?; // 涡旋跃袭 params=[1.5], spHit=5 (0.2/0.2/0.2/0.4 Blast)
    let _sp = find_skill(raw, "801201003")?; // PassiveSkill01 (visual only in 4.7.0)
    let s2_mult = param_bp(raw, s2, 0)?;
    let s2_sp = sp_milli(raw, s2)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SplitSingleAttack {
                element: Element::Imaginary,
                splits_bp: [2_500, 2_500, 5_000],
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                clear_enhanced_after: false,
                set_overheat_after: false,
                on_final_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::SplitBlastAttack {
                element: Element::Imaginary,
                splits_bp: [2_000, 2_000, 2_000, 4_000],
                main_multiplier_bp: s2_mult,
                adjacent_multiplier_bp: s2_mult,
                sp_hit_milli: s2_sp,
                adjacent_sp_hit_milli: s2_sp,
            },
        },
    ];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::CooldownWeighted(vec![
            CooldownDecision {
                skill_index: 0,
                weight_bp: 1_000,
                initial_cd: 0,
                cd: 0,
            },
            CooldownDecision {
                skill_index: 1,
                weight_bp: 2_000,
                initial_cd: 1,
                cd: 1,
            },
        ]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    })
}

fn build_distorter(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "801202001")?; // 虚无命意 params=[1, 0.1]
    let s2 = find_skill(raw, "801202002")?; // 无影虚击 params=[5], spHit=15
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::LockTeamTarget {
                vulnerability_bp: param_bp(raw, s1, 1)?,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::ClearTeamLockAndSingleAttack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
            },
        },
    ];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::HertaStation(super::Ai::Voidranger(
            Ai::Distorter,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    })
}

fn build_eliminator(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError> {
    let s1 = find_skill(raw, "801203001")?; // 虚灼炮攻 params=[4, 0.75, 0.4], spHit=15
    let s2 = find_skill(raw, "801203002")?; // 热障阻塞 params=[]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SplitSingleAttack {
                element: Element::Imaginary,
                splits_bp: [3_300, 3_300, 3_400],
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                clear_enhanced_after: false,
                set_overheat_after: true,
                on_final_hit: Some(EnemyOnHit::DetonateMark {
                    base_chance_bp: 10_000,
                    multiplier_bp: param_bp(raw, s1, 1)?,
                    charges: 4,
                    turns: 2,
                }),
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::ClearOverheat,
        },
    ];
    Ok(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::HertaStation(super::Ai::Voidranger(
            Ai::Eliminator,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    })
}
