//! Official enemy skill action resolution batch 6.

use super::super::super::Battle;
use super::super::super::support::percentage_of;
use super::super::EnemyOnHit;
use super::super::{EnemyCounterSpec, EnemySkillAction, EnemyTurnFlow, OfficialEnemyKit};
use crate::EventKind;
use crate::StatusKind;
use crate::fixture::Element;

impl Battle<'_> {
    pub(super) fn resolve_enemy_action_part_36(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::AsDoomsdayEngineBuff {
                target_right,
                target_left,
            } => Some({
                self.notify_active_ability(actor);
                let candidates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && ((target_right && self.is_official_enemy_id(unit, "8012146"))
                                || (target_left && self.is_official_enemy_id(unit, "8012147")))
                    })
                    .collect();
                for unit in candidates {
                    let lv = &mut self.units[unit].enemy_state.as_doomsday_enhance_level;
                    *lv = (*lv).saturating_add(1).min(2);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(unit),
                    );
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsDoomsdayEngineCurse => Some({
                self.notify_active_ability(actor);
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for unit in allies {
                    if self.units[unit].hp > 0 {
                        let quantum = self.rng.below(2) == 0;
                        self.as_doomsday_apply_enchant(actor, unit, quantum);
                    }
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsDoomsdayEngineSingle {
                multiplier_bp,
                sp_hit_milli,
            } => Some({
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let half = multiplier_bp / 2;
                    let half_sp = sp_hit_milli / 2;
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Quantum,
                        half,
                        half_sp,
                        None,
                    );
                    if self.units[target].hp > 0 {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Imaginary,
                            multiplier_bp - half,
                            sp_hit_milli - half_sp,
                            None,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsDoomsdayEngineCharge => Some({
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.as_doomsday_charged = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_37(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::AsDoomsdayEngineAoe {
                multiplier_bp,
                sp_hit_milli,
                inflict_curse,
            } => Some({
                self.notify_active_ability(actor);
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let half = multiplier_bp / 2;
                let half_sp = sp_hit_milli / 2;
                let q_targets: Vec<_> = allies.iter().map(|&u| (u, half, half_sp)).collect();
                if let Some(&(primary, _, _)) = q_targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &q_targets,
                        Element::Quantum,
                        None,
                    );
                }
                let i_targets: Vec<_> = allies
                    .iter()
                    .filter(|&&u| self.units[u].hp > 0)
                    .map(|&u| (u, multiplier_bp - half, sp_hit_milli - half_sp))
                    .collect();
                if let Some(&(primary, _, _)) = i_targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &i_targets,
                        Element::Imaginary,
                        None,
                    );
                }
                if inflict_curse {
                    for unit in allies {
                        if self.units[unit].hp > 0 {
                            let quantum = self.rng.below(2) == 0;
                            self.as_doomsday_apply_enchant(actor, unit, quantum);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_38(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::AsStarcrusherGnawAttack {
                multiplier_bp,
                sp_hit_milli,
                entangle_delay_bp,
                entangle_dot_bp,
            } => Some({
                self.notify_active_ability(actor);
                let target = self
                    .random_party_target_matching(|battle, unit| {
                        battle.units[unit].entanglement.is_some()
                    })
                    .or_else(|| self.select_official_enemy_target(actor));
                if let Some(target) = target {
                    let already_entangled = self.units[target].entanglement.is_some();
                    let growth_maxed =
                        self.units[actor].enemy_state.as_starcrusher_growth_stacks >= 3;
                    let on_hit = if !already_entangled && growth_maxed {
                        Some(EnemyOnHit::Entanglement {
                            base_chance_bp: 10_000,
                            delay_bp: entangle_delay_bp,
                            damage_multiplier_bp: entangle_dot_bp,
                        })
                    } else {
                        None
                    };
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Quantum,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsStarcrusherLesserCharge => Some({
                self.notify_active_ability(actor);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsStarcrusherLesserDetonate {
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                outrage_turns,
            } => Some({
                self.notify_active_ability(actor);
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let mut targets = vec![(primary, main_multiplier_bp, sp_hit_milli)];
                    for adj in self.as_adjacent_allies(primary) {
                        targets.push((adj, adjacent_multiplier_bp, sp_hit_milli));
                    }
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Wind,
                        Some(EnemyOnHit::Outrage {
                            base_chance_bp: 10_000,
                            turns: outrage_turns,
                        }),
                    );
                }
                if self.units[actor].hp > 0 {
                    self.units[actor].hp = 0;
                    self.confirm_defeat(actor, actor);
                }
                EnemyTurnFlow::EndTurn
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_39(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::AsCocoliaGepardGuard { shield_ratio_bp } => Some({
                self.notify_active_ability(actor);
                let shield_amount = percentage_of(self.effective_max_hp(actor), shield_ratio_bp);
                let mates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0 && !self.units[unit].departed)
                    .collect();
                self.units[actor].enemy_state.as_cocolia_gepard_guard_active = true;
                for mate in mates {
                    if shield_amount > 0 {
                        self.apply_official_shield(actor, mate, shield_amount, 2, None);
                    }
                    if mate != actor {
                        self.units[mate].enemy_state.toughness_locked = true;
                    }
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsCocoliaGepardCounter {
                multiplier_bp,
                sp_hit_milli,
            } => Some({
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.counter_stance = true;
                state.counter_attack = Some(EnemyCounterSpec {
                    element: Element::Ice,
                    multiplier_bp,
                    sp_hit_milli,
                });
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsCocoliaIceEdgeAoe {
                multiplier_bp,
                sp_hit_milli,
            } => Some({
                self.notify_active_ability(actor);
                let bonus_bp = self.as_cocolia_freeze_dmg_bonus_bp(actor);
                let prev_bonus = self.units[actor].enemy_state.enhanced_damage_bonus_bp;
                self.units[actor].enemy_state.enhanced_damage_bonus_bp =
                    prev_bonus.saturating_add(bonus_bp);
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let targets: Vec<_> = allies
                    .iter()
                    .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Ice,
                        None,
                    );
                }
                self.units[actor].enemy_state.enhanced_damage_bonus_bp = prev_bonus;
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }
}
