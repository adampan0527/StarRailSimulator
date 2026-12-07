//! Penacony Order enemy family: kit construction, AI selection, and skill resolution.
//! Does not contain non-Penacony enemies or shared combat formulas.

use crate::{
    Action, BattleError, EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{
            EliteAiKind, EnemyActionSelector, EnemyDotScale, EnemyDotSpec, EnemyPassiveKind,
            EnemySkillAction, EnemySkillPlan, EnemyTurnFlow,
            catalog::{RawEnemy, RawSkill},
            kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
            runtime::{EnemyRuntimeState, EnemySelectContext},
        },
    },
    fixture::Element,
    rng::Rng,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    PastConfinedAndCaged,
    TomorrowInHarmoniousChords,
    PresentInebriatedInRevelry,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    LockRandomTargetForSplit,
    SplitDamageMultiLocked {
        element: Element,
        total_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    DetonateAndClearAllAllyDots {
        ratio_bp: u16,
    },
}

fn family_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Penacony(super::Skill::Order(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::PastConfinedAndCaged => select_past_confined_and_caged(state, ctx),
        Ai::TomorrowInHarmoniousChords => select_tomorrow_in_harmonious_chords(state),
        Ai::PresentInebriatedInRevelry => select_present_inebriated_in_revelry(state, ctx),
    }
}

fn select_past_confined_and_caged(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 鞭伤除净恶
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill03 责打入人心
        }
        3 => {
            state.ai_flag = 4;
            Some(1) // Skill03 责打入人心
        }
        4 => {
            if ctx.has_more_actions {
                Some(1) // Skill03 while OneMore still active
            } else {
                state.ai_flag = 5;
                Some(2) // Skill04 使者带锁链
            }
        }
        5 => {
            state.ai_flag = 6;
            Some(3) // Skill05 笼中传福音
        }
        6 => {
            state.ai_flag = 1;
            Some(0) // Skill01 鞭伤除净恶
        }
        7 => {
            state.ai_flag = 6;
            Some(1) // Skill03 recovery after break
        }
        _ => {
            state.ai_flag = 2;
            Some(0)
        }
    }
}
fn select_tomorrow_in_harmonious_chords(state: &mut EnemyRuntimeState) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 光华射 (优先异梦目标)
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 万暗中 (优先非异梦目标)
        }
        3 => {
            state.ai_flag = 4;
            Some(2) // Skill03 救赎恩典 (优先异梦目标)
        }
        4 => {
            state.ai_flag = 5;
            Some(3) // Skill04 圣善夜 (蓄力)
        }
        5 => {
            state.ai_flag = 6;
            Some(4) // Skill05 静享天赐安眠 (全体异梦)
        }
        _ => {
            state.ai_flag = 1;
            Some(0) // Skill01 光华射 (优先异梦目标)
        }
    }
}
fn select_present_inebriated_in_revelry(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(1) // Skill02 为你摆设筵席
        }
        2 => {
            if ctx.has_more_actions {
                Some(1) // Skill02 while OneMore still active
            } else if ctx.any_ally_has_dot {
                state.ai_flag = 3;
                Some(2) // Skill04 使你福杯满溢
            } else {
                state.ai_flag = 1;
                Some(0) // Skill01 为你倾流宝血
            }
        }
        3 => {
            state.ai_flag = 4;
            Some(3) // Skill05 为你洗去一切罪
        }
        4 | 6 => {
            state.ai_flag = 1;
            Some(0) // Skill01 为你倾流宝血
        }
        7 => {
            state.ai_flag = 6;
            Some(1) // Skill02 recovery after break or cleanse
        }
        _ => {
            state.ai_flag = 2;
            Some(1)
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "3003030" => build_3003030(raw),
        "3003040" => build_3003040(raw),
        "3003050" => build_3003050(raw),
        _ => Ok(None),
    }
}

fn build_3003030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "300303001")?; // 鞭伤除净恶 params=[3.6, 0], spHit=10
    let s3 = find_skill(raw, "300303002")?; // 责打入人心 params=[3, 0], spHit=10
    let s4 = find_skill(raw, "300303003")?; // 使者带锁链 params=[]
    let s5 = find_skill(raw, "300303004")?; // 笼中传福音 params=[15], spHit=15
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
            id: s3.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Physical,
                main_multiplier_bp: param_bp(raw, s3, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                adjacent_sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: family_action(Skill::LockRandomTargetForSplit),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: family_action(Skill::SplitDamageMultiLocked {
                element: Element::Physical,
                total_multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::Order(
            Ai::PastConfinedAndCaged,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::ChainLockCounter {
            max_targets: 4,
            break_delay_bp: 5_000,
        },
        skills,
    }))
}
fn build_3003040(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "300304001")?; // 光华射 params=[3], spHit=5
    let s2 = find_skill(raw, "300304002")?; // 万暗中 params=[1.2, 2, 0.5, 0.35], spHit=10
    let s3 = find_skill(raw, "300304003")?; // 救赎恩典 params=[4.2], spHit=15
    let s4 = find_skill(raw, "300304004")?; // 圣善夜 params=[]
    let s5 = find_skill(raw, "300304005")?; // 静享天赐安眠 params=[0.5, 0.5, 2], spHit=15
    let vuln_bp = param_bp(raw, s2, 2)?;
    let heal_ratio_bp = param_u16_bp(raw, s2, 3)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttackPreferAlienDream {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::InflictAlienDream {
                aoe: false,
                base_chance_bp: param_bp(raw, s2, 0)?,
                turns: param_turns(raw, s2, 1)?,
                vuln_bp,
                heal_ratio_bp,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::SingleAttackPreferAlienDream {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::ChargeSkill,
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::InflictAlienDream {
                aoe: true,
                base_chance_bp: param_bp(raw, s5, 1)?,
                turns: param_turns(raw, s5, 2)?,
                vuln_bp,
                heal_ratio_bp,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::Order(
            Ai::TomorrowInHarmoniousChords,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    }))
}
fn build_3003050(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "300305001")?; // 为你倾流宝血 params=[1, 2, 1.2, 3, 3]
    let s2 = find_skill(raw, "300305002")?; // 为你摆设筵席 params=[1, 2, 1.2]
    let s4 = find_skill(raw, "300305004")?; // 使你福杯满溢 params=[1, 2, 1.2]
    let s5 = find_skill(raw, "300305005")?; // 为你洗去一切罪 params=[1.25]
    let wind_max_stacks = u8::try_from(param_turns(raw, s1, 3)?).unwrap_or(3);
    let shock_max_stacks = u8::try_from(param_turns(raw, s1, 4)?).unwrap_or(3);
    let make_dots = |skill: &RawSkill| -> Result<(EnemyDotSpec, EnemyDotSpec), BattleError> {
        let chance = param_bp(raw, skill, 0)?;
        let turns = param_turns(raw, skill, 1)?;
        let dmg = param_u16_bp(raw, skill, 2)?;
        Ok((
            EnemyDotSpec {
                element: Element::Wind,
                scale: EnemyDotScale::Attack(dmg),
                base_chance_bp: chance,
                turns,
                max_stacks: wind_max_stacks,
            },
            EnemyDotSpec {
                element: Element::Thunder,
                scale: EnemyDotScale::Attack(dmg),
                base_chance_bp: chance,
                turns,
                max_stacks: shock_max_stacks,
            },
        ))
    };
    let (s1_wind, s1_shock) = make_dots(s1)?;
    let (s2_wind, s2_shock) = make_dots(s2)?;
    let (s4_wind, s4_shock) = make_dots(s4)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::InflictRandomDot {
                single_target: true,
                dot_a: s1_wind,
                dot_b: s1_shock,
                apply_both: false,
                enter_dot_charge: false,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::InflictRandomDot {
                single_target: false,
                dot_a: s2_wind,
                dot_b: s2_shock,
                apply_both: false,
                enter_dot_charge: false,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::InflictRandomDot {
                single_target: false,
                dot_a: s4_wind,
                dot_b: s4_shock,
                apply_both: true,
                enter_dot_charge: true,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: family_action(Skill::DetonateAndClearAllAllyDots {
                ratio_bp: param_u16_bp(raw, s5, 0)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::Order(
            Ai::PresentInebriatedInRevelry,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DotChargeMonitor,
        skills,
    }))
}

impl Battle<'_> {
    pub(in crate::battle::enemy::penacony) fn resolve_order_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::LockRandomTargetForSplit | Skill::SplitDamageMultiLocked { .. } => {
                self.resolve_order_skill_a(actor, skill)
            }
            Skill::DetonateAndClearAllAllyDots { .. } => self.resolve_order_skill_b(actor, skill),
        }
    }

    fn resolve_order_skill_a(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::LockRandomTargetForSplit => {
                self.notify_active_ability(actor);
                let candidates: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if !candidates.is_empty() {
                    let chosen = candidates[self.random_index(candidates.len())];
                    let state = &mut self.units[actor].enemy_state;
                    state.multi_locked_targets = vec![chosen];
                    let was_enhanced = state.enhanced_state;
                    state.enhanced_state = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(actor),
                        Some(chosen),
                    );
                    if !was_enhanced {
                        self.emit(
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::SplitDamageMultiLocked {
                element,
                total_multiplier_bp,
                sp_hit_milli,
            } => {
                let locked =
                    std::mem::take(&mut self.units[actor].enemy_state.multi_locked_targets);
                let was_enhanced =
                    std::mem::replace(&mut self.units[actor].enemy_state.enhanced_state, false);
                let mut living: Vec<_> = locked
                    .iter()
                    .copied()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if living.is_empty() {
                    let candidates: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect();
                    if !candidates.is_empty() {
                        living.push(candidates[self.random_index(candidates.len())]);
                    }
                }
                if let Some(&primary) = living.first() {
                    let count = u32::try_from(living.len()).unwrap_or(1).max(1);
                    let per_target_bp = total_multiplier_bp / count;
                    let targets: Vec<_> = living
                        .iter()
                        .copied()
                        .map(|unit| (unit, per_target_bp, sp_hit_milli))
                        .collect();
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                } else {
                    self.notify_active_ability(actor);
                    self.finish_enemy_action();
                }
                for unit in locked {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(unit),
                    );
                }
                if was_enhanced {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_order_skill_b(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::DetonateAndClearAllAllyDots { ratio_bp } => {
                self.notify_active_ability(actor);
                let locked =
                    std::mem::take(&mut self.units[actor].enemy_state.multi_locked_targets);
                let was_enhanced =
                    std::mem::replace(&mut self.units[actor].enemy_state.enhanced_state, false);
                let dot_targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit) && self.has_any_dot(unit))
                    .collect();
                for &unit in &dot_targets {
                    if self.units[unit].hp > 0 {
                        self.detonate_all_dots(actor, unit, ratio_bp, Action::Basic);
                    }
                }
                let all_allies: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for unit in all_allies {
                    self.clear_all_dots(unit);
                }
                for unit in locked {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(unit),
                    );
                }
                if was_enhanced {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
