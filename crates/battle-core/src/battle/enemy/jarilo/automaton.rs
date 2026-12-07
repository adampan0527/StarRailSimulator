//! Jarilo-VI Automaton enemy family: kit construction, AI selection, and skill resolution.
//! Does not contain non-Jarilo enemies or shared combat formulas.

use crate::{
    BattleError, EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{
            EliteAiKind, EnemyActionSelector, EnemyDotScale, EnemyOnHit, EnemyPassiveKind,
            EnemySkillAction, EnemySkillPlan, EnemyTurnFlow,
            catalog::{RawEnemy, scaled_u32},
            kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
            runtime::{EnemyRuntimeState, EnemySelectContext},
        },
    },
    fixture::Element,
    rng::Rng,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    AutomatonGrizzly,
    AutomatonDirewolf,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    DirewolfChainsaw {
        element: Element,
        hit_count: u8,
        per_hit_multiplier_bp: u32,
        per_hit_sp_milli: u32,
        on_hit: EnemyOnHit,
    },
    GrizzlyOverload {
        damage_bonus_bp: u32,
        turns: u32,
    },
    GrizzlySummon {
        count: u8,
    },
}

fn family_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Jarilo(super::Skill::Automaton(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::AutomatonGrizzly => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                state.extra_action_enabled = true;
                Some(0) // Skill01 破坏指令
            }
            2 => {
                state.ai_flag = 3;
                state.extra_action_enabled = true;
                Some(4) // Skill05 爆裂指令
            }
            3 => {
                state.ai_flag = 4;
                state.extra_action_enabled = false;
                Some(3) // Skill04 愤怒指令
            }
            4 => {
                state.ai_flag = 5;
                state.extra_action_enabled = false;
                Some(1) // Skill02 过载指令
            }
            _ => {
                state.ai_flag = 1;
                state.extra_action_enabled = true;
                Some(2) // Skill03 剿灭指令
            }
        },
        Ai::AutomatonDirewolf => {
            if state.aux_flag {
                state.aux_flag = false;
                return Some(3); // Skill11 解体拆除 (max HP ratio)
            }
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(2) // Skill09 解体指令
                }
                2 => {
                    if ctx.has_more_actions {
                        Some(2) // Skill09 if OneMore still active
                    } else {
                        state.ai_flag = 3;
                        Some(1) // Skill07 目标锁定 (disables extra action next turn)
                    }
                }
                _ => {
                    state.ai_flag = 1;
                    Some(0) // Skill06 砍伐指令 (chainsaw + unshielded Skill11 trigger)
                }
            }
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "1013010" => build_1013010(raw),
        "1013020" => build_1013020(raw),
        "1012020" => build_1012020(raw),
        _ => Ok(None),
    }
}

fn build_1013010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "101301009")?; // 破坏指令 params=[3], spHit=10 (5 hits * 0.2)
    let s2 = find_skill(raw, "101301003")?; // 过载指令 params=[0.5]
    let s3 = find_skill(raw, "101301004")?; // 剿灭指令 params=[4], spHit=20 (0.7 / 0.3)
    let s4 = find_skill(raw, "101301002")?; // 愤怒指令 params=[0.3, 2, 0.5]
    let s5 = find_skill(raw, "101301001")?; // 爆裂指令 params=[]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::RepeatedSingleAttack {
                element: Element::Physical,
                hit_count: 5,
                per_hit_multiplier_bp: param_bp(raw, s1, 0)? / 5,
                per_hit_sp_milli: sp_milli(raw, s1)? / 5,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: family_action(Skill::GrizzlyOverload {
                damage_bonus_bp: param_bp(raw, s2, 0)?,
                turns: 1,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::SplitAllAttack {
                element: Element::Physical,
                hit_count: 2,
                per_hit_split_bp: 7_000,
                final_hit_split_bp: 3_000,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                end_turn: true,
                clear_enhanced_after: false,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::AllTaunt {
                base_chance_bp: param_bp(raw, s4, 2)?,
                turns: param_turns(raw, s4, 1)?,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: family_action(Skill::GrizzlySummon { count: 2 }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Automaton(
            Ai::AutomatonGrizzly,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["1012020".into(), "1012020".into()],
        passive: EnemyPassiveKind::None,
        skills,
    }))
}
fn build_1013020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s6 = find_skill(raw, "101302001")?; // 砍伐指令 params=[0.5, 0.05, 4, 10], spHit=20 (10 hits * 0.1)
    let s7 = find_skill(raw, "101302002")?; // 目标锁定
    let s9 = find_skill(raw, "101302003")?; // 解体指令 params=[2.5], spHit=10
    let s11 = find_skill(raw, "101302004")?; // 解体拆除 params=[2.5], spHit=10
    let bleed_hp_bp = param_u16_bp(raw, s6, 1)?;
    let bleed_hit_chance_bp = param_bp(raw, s6, 0)?;
    let skills = vec![
        EnemySkillPlan {
            id: s6.id.clone(),
            action: family_action(Skill::DirewolfChainsaw {
                element: Element::Physical,
                hit_count: 10,
                per_hit_multiplier_bp: param_bp(raw, s6, 2)? / 10,
                per_hit_sp_milli: sp_milli(raw, s6)? / 10,
                on_hit: EnemyOnHit::Dot {
                    element: Element::Physical,
                    scale: EnemyDotScale::TargetMaxHp(bleed_hp_bp),
                    base_chance_bp: bleed_hit_chance_bp,
                    turns: 2,
                },
            }),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::LockSingleTarget {
                disable_extra_action: true,
                gusto_charges: 0,
                end_turn: false,
            },
        },
        EnemySkillPlan {
            id: s9.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s9, 0)?,
                sp_hit_milli: sp_milli(raw, s9)?,
                on_hit: Some(EnemyOnHit::Dot {
                    element: Element::Physical,
                    scale: EnemyDotScale::TargetMaxHp(bleed_hp_bp),
                    base_chance_bp: 10_000,
                    turns: 2,
                }),
            },
        },
        EnemySkillPlan {
            id: s11.id.clone(),
            action: EnemySkillAction::SingleAttackMaxHpRatio {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s11, 0)?,
                sp_hit_milli: sp_milli(raw, s11)?,
                on_hit: Some(EnemyOnHit::Dot {
                    element: Element::Physical,
                    scale: EnemyDotScale::TargetMaxHp(bleed_hp_bp),
                    base_chance_bp: 10_000,
                    turns: 2,
                }),
                restore_extra_action: true,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Automaton(
            Ai::AutomatonDirewolf,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    }))
}
fn build_1012020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "101202001")?; // 冲撞 params=[2], spHit=15
    let s2 = find_skill(raw, "101202002")?; // 定时模块 params=[]
    let s3 = find_skill(raw, "101202003")?; // 自爆模块 params=[5], spHit=15
    let sp = find_skill(raw, "101202004")?; // 毁灭连锁 params=[1.2, 60]
    let stance_raw = sp.params.get(1).copied().ok_or_else(|| {
        BattleError::InvalidInput(format!("enemy {} skill {} missing param[1]", raw.id, sp.id))
    })?;
    let toughness = u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id)))?;
    let s3_mult = param_bp(raw, s3, 0)?;
    let s3_sp = sp_milli(raw, s3)?;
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
            action: EnemySkillAction::ChargeSkill,
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::SelfDestructBlast {
                element: Element::Fire,
                main_multiplier_bp: s3_mult,
                adjacent_multiplier_bp: s3_mult,
                sp_hit_milli: s3_sp,
                adjacent_sp_hit_milli: s3_sp,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0, 1, 2]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DeathrattleExplodeAdjacent {
            element: Element::Fire,
            caster_max_hp_ratio_bp: param_bp(raw, sp, 0)?,
            toughness,
        },
        skills,
    }))
}

impl Battle<'_> {
    pub(in crate::battle::enemy::jarilo) fn resolve_automaton_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::DirewolfChainsaw {
                element,
                hit_count,
                per_hit_multiplier_bp,
                per_hit_sp_milli,
                on_hit,
            } => {
                let target = self.select_official_enemy_target(actor);
                if let Some(locked) = self.units[actor].enemy_state.locked_target.take() {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(locked),
                    );
                }
                let Some(target) = target else {
                    self.units[actor].enemy_state.extra_action_enabled = true;
                    return EnemyTurnFlow::Continue;
                };
                let was_shielded = self.shield_amount(target) > 0;
                self.resolve_official_enemy_repeated_single_hit(
                    actor,
                    target,
                    element,
                    hit_count,
                    per_hit_multiplier_bp,
                    per_hit_sp_milli,
                    Some(on_hit),
                );
                if !was_shielded {
                    self.units[actor].enemy_state.aux_flag = true;
                    EnemyTurnFlow::GrantExtra(1)
                } else {
                    self.units[actor].enemy_state.extra_action_enabled = true;
                    EnemyTurnFlow::Continue
                }
            }
            Skill::GrizzlyOverload {
                damage_bonus_bp,
                turns,
            } => {
                self.notify_active_ability(actor);
                let expires = self.units[actor].normal_turns.saturating_add(turns);
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.temp_damage_stacks = 1;
                state.temp_damage_per_stack_bp = damage_bonus_bp;
                state.temp_damage_expires_after_turn = expires;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::EndTurn
            }
            Skill::GrizzlySummon { count } => {
                self.notify_active_ability(actor);
                // 1013010 Skill05 checks AllTeamMember <= 3 (total living enemies <= 3).
                let total_living = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                if total_living <= 3 {
                    self.summon_official_enemies(actor, count, false, &[]);
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
        }
    }
}
