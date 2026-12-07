//! Xianzhou Luofu Borisin enemy family: kit construction, AI selection, and skill resolution.
//! Does not contain non-Luofu enemies or shared combat formulas.

use crate::{
    BattleError,
    battle::{
        Battle,
        enemy::{
            EliteAiKind, EnemyActionSelector, EnemyDotScale, EnemyOnHit, EnemyPassiveKind,
            EnemySkillAction, EnemySkillPlan, EnemyTurnFlow, OfficialEnemyKit,
            catalog::RawEnemy,
            kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
            runtime::{EnemyRuntimeState, EnemySelectContext},
        },
    },
    fixture::Element,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    HowlingCasket,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    BlastAttackMoonRageDot {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        moon_rage_on_hit: EnemyOnHit,
    },
}

fn family_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Luofu(super::Skill::Borisin(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
) -> Option<usize> {
    match ai {
        Ai::HowlingCasket => select_howling_casket(state),
    }
}

fn select_howling_casket(state: &mut EnemyRuntimeState) -> Option<usize> {
    {
        if state.ai_phase == 2 {
            match state.ai_flag {
                4 => {
                    state.ai_flag = 5;
                    Some(2) // Skill04 合成狼毒 (AoE + Terrified)
                }
                _ => {
                    state.ai_flag = 4;
                    Some(3) // Skill05 杀戮算法 (Blast + bonus vs Fear/Terrified)
                }
            }
        } else {
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(0) // Skill01 仿生利爪
                }
                _ => {
                    state.ai_flag = 1;
                    Some(1) // Skill02 电震咆哮
                }
            }
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "2033010" => build_2033010(raw),
        "2032010" => build_2032010(raw),
        "2032020" => build_2032020(raw),
        _ => Ok(None),
    }
}

fn build_2033010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "203301001")?; // 仿生利爪 params=[3.2], spHit=10
    let s2 = find_skill(raw, "203301002")?; // 电震咆哮 params=[2.6, 1.8], spHit=10
    let sr = find_skill(raw, "203301003")?; // 拟态月狂 params=[0.3, 4]
    let s4 = find_skill(raw, "203301004")?; // 合成狼毒 params=[1, 0, 0, 1.2], spHit=20
    let s5 = find_skill(raw, "203301005")?; // 杀戮算法 params=[3.2, 1.8, 1.8], spHit=15
    let sp = find_skill(raw, "203301006")?; // 步离本能 params=[6, 2]
    let base_threshold = param_turns(raw, sp, 0)?;
    let reduction = param_turns(raw, sp, 1)?;
    let threshold = u8::try_from(base_threshold.saturating_sub(reduction).max(1))
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} invalid bloodlust", raw.id)))?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Physical,
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                adjacent_sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s4, 3)?,
                sp_hit_milli: sp_milli(raw, s4)?,
                on_hit: Some(EnemyOnHit::Terrified {
                    base_chance_bp: param_bp(raw, s4, 0)?,
                }),
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::BlastAttackBonusVsFear {
                element: Element::Physical,
                main_multiplier_bp: param_bp(raw, s5, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s5, 1)?,
                fear_bonus_multiplier_bp: param_bp(raw, s5, 2)?,
                main_sp_hit_milli: sp_milli(raw, s5)?,
                adjacent_sp_hit_milli: sp_milli(raw, s5)?,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Borisin(
            Ai::HowlingCasket,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::HowlingCasketBloodlust {
            threshold,
            moon_rage_speed_bp: param_bp(raw, sr, 0)?,
        },
        skills,
    }))
}
fn build_2032010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "203201001")?; // 厮杀 params=[1.8], spHit=10
    let s2 = find_skill(raw, "203201002")?; // 狼吞 params=[0.3, 1, 2, 6, 0.3, 3]
    let threshold = u8::try_from(param_turns(raw, s2, 3)?).unwrap_or(6);
    let mult = param_bp(raw, s1, 0)?;
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: family_action(Skill::BlastAttackMoonRageDot {
            element: Element::Physical,
            main_multiplier_bp: mult,
            adjacent_multiplier_bp: mult,
            sp_hit_milli: sp_milli(raw, s1)?,
            moon_rage_on_hit: EnemyOnHit::Dot {
                element: Element::Physical,
                scale: EnemyDotScale::TargetMaxHpCapped {
                    hp_bp: param_u16_bp(raw, s2, 4)?,
                    attack_cap_bp: 50_000,
                },
                base_chance_bp: param_bp(raw, s2, 1)?,
                turns: param_turns(raw, s2, 2)?,
            },
        }),
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::MoonRage {
            threshold,
            speed_bonus_bp: param_bp(raw, s2, 0)?,
            after_attack_heal_max_hp_bp: 0,
        },
        skills,
    }))
}
fn build_2032020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "203202001")?; // 啃噬 params=[2.8], spHit=10
    let s2 = find_skill(raw, "203202002")?; // 狼吞 params=[0.3, 0.4, 6, 3]
    let threshold = u8::try_from(param_turns(raw, s2, 2)?).unwrap_or(6);
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SingleAttack {
            element: Element::Physical,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            on_hit: None,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::MoonRage {
            threshold,
            speed_bonus_bp: param_bp(raw, s2, 0)?,
            after_attack_heal_max_hp_bp: param_bp(raw, s2, 1)?,
        },
        skills,
    }))
}

impl Battle<'_> {
    pub(in crate::battle::enemy::luofu) fn resolve_borisin_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::BlastAttackMoonRageDot {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                moon_rage_on_hit,
            } => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        sp_hit_milli,
                    );
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    let on_hit = self.units[actor]
                        .enemy_state
                        .moon_rage
                        .then_some(moon_rage_on_hit);
                    self.resolve_official_enemy_multi_hit(
                        actor, primary, &targets, element, on_hit,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }
        }
    }
}
