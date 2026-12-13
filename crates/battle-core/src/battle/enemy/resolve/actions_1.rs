//! Official enemy skill action resolution batch 1.

use super::super::super::Battle;
use super::super::super::resolve::DamageScale;
use super::super::super::resolve::Hit;
use super::super::super::support::percentage_of;
use super::super::{EnemySkillAction, EnemyTurnFlow, OfficialEnemyKit};
use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;

impl Battle<'_> {
    pub(super) fn resolve_enemy_action_part_1(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::HertaStation(skill) => {
                Some(self.resolve_herta_station_skill(actor, skill))
            }
            EnemySkillAction::SingleAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
            } => Some({
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &[target]);
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::RepeatedSingleAttack {
                element,
                hit_count,
                per_hit_multiplier_bp,
                per_hit_sp_milli,
                on_hit,
            } => Some({
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &[target]);
                    self.resolve_official_enemy_repeated_single_hit(
                        actor,
                        target,
                        element,
                        hit_count,
                        per_hit_multiplier_bp,
                        per_hit_sp_milli,
                        on_hit,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_2(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::SingleAttackPreferFrozen {
                element,
                multiplier_bp,
                frozen_bonus_bp,
                sp_hit_milli,
            } => Some({
                let enhanced = self.units[actor].enemy_state.enhanced_state;
                let frozen_target = if enhanced {
                    self.party_units()
                        .find(|&unit| self.can_enemy_target(unit) && self.is_frozen(unit))
                } else {
                    None
                };
                if let Some(target) =
                    frozen_target.or_else(|| self.select_official_enemy_target(actor))
                {
                    let was_frozen = enhanced && self.is_frozen(target);
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    if was_frozen && self.units[target].hp > 0 && frozen_bonus_bp > 0 {
                        self.strike(
                            actor,
                            target,
                            DamageKind::Additional,
                            Hit {
                                element,
                                multiplier_bp: frozen_bonus_bp,
                                toughness: 0,
                                origin: None,
                                scale: DamageScale::Attack,
                            },
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::SelfBarrierAndSingleAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => Some({
                if !self.units[actor].enemy_state.barrier_active {
                    self.units[actor].enemy_state.barrier_active = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::Barrier),
                        Some(actor),
                        Some(actor),
                    );
                }
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_3(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::BlastAttack {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
                on_hit,
            } => Some({
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    );
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit(
                        actor, primary, &targets, element, on_hit,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::BlastAttackPreferDot {
                element,
                preferred_dot,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                on_hit,
                clear_aux_flag,
            } => Some({
                let preferred = self.party_units().find(|&unit| {
                    self.can_enemy_target(unit) && self.has_elemental_dot(unit, preferred_dot)
                });
                if let Some(primary) =
                    preferred.or_else(|| self.select_official_enemy_target(actor))
                {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        sp_hit_milli,
                    );
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit(
                        actor, primary, &targets, element, on_hit,
                    );
                    if clear_aux_flag {
                        self.units[actor].enemy_state.aux_flag = false;
                    }
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AllAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
            } => Some({
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit(
                        actor, primary, &targets, element, on_hit,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_4(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::AllAttackDetonateDot {
                element,
                dot_element,
                multiplier_bp,
                bonus_multiplier_bp,
                sp_hit_milli,
                bonus_sp_hit_milli,
            } => Some({
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_targets: Vec<_> = target_ids
                        .iter()
                        .copied()
                        .filter(|&unit| self.has_elemental_dot(unit, dot_element))
                        .collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    for unit in dot_targets {
                        if self.units[unit].hp > 0 && bonus_multiplier_bp > 0 {
                            self.strike(
                                actor,
                                unit,
                                DamageKind::Additional,
                                Hit {
                                    element,
                                    multiplier_bp: bonus_multiplier_bp,
                                    toughness: 0,
                                    origin: None,
                                    scale: DamageScale::Attack,
                                },
                            );
                            let recipient = self.memosprite_owner(unit).unwrap_or(unit);
                            if self.units[recipient].hp > 0 && bonus_sp_hit_milli > 0 {
                                self.gain_energy(actor, recipient, bonus_sp_hit_milli);
                            }
                            self.remove_elemental_dots(unit, dot_element);
                        }
                    }
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::BounceAttack {
                element,
                primary_multiplier_bp,
                primary_sp_hit_milli,
                bounce_count,
                bounce_multiplier_bp,
                bounce_sp_hit_milli,
                on_hit,
            } => Some({
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_bounce(
                        actor,
                        primary,
                        element,
                        primary_multiplier_bp,
                        primary_sp_hit_milli,
                        bounce_count,
                        bounce_multiplier_bp,
                        bounce_sp_hit_milli,
                        on_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_5(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::HealAllEnemies { max_hp_ratio_bp } => Some({
                self.notify_active_ability(actor);
                let enemies: Vec<_> = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for ally_enemy in enemies {
                    let amount = percentage_of(self.effective_max_hp(ally_enemy), max_hp_ratio_bp);
                    self.heal_unit(actor, ally_enemy, amount);
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::EnterEnhancedState {
                target_phase,
                next_flag,
            } => Some({
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.ai_phase = target_phase;
                state.ai_flag = next_flag;
                if !state.enhanced_state {
                    state.enhanced_state = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::SelfAttackBuff { attack_bonus_bp } => Some({
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.attack_bonus_bp = self.units[actor]
                    .enemy_state
                    .attack_bonus_bp
                    .saturating_add(attack_bonus_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::LockSingleTarget {
                disable_extra_action,
                gusto_charges,
                end_turn,
            } => Some({
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let state = &mut self.units[actor].enemy_state;
                    state.locked_target = Some(target);
                    if disable_extra_action {
                        state.extra_action_enabled = false;
                    }
                    if gusto_charges > 0 {
                        state.aux_counter = gusto_charges;
                    }
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(actor),
                        Some(target),
                    );
                }
                self.finish_enemy_action();
                if end_turn {
                    EnemyTurnFlow::EndTurn
                } else {
                    EnemyTurnFlow::Continue
                }
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_6(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::ClearLockAndSingleAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
            } => Some({
                let target = self.select_official_enemy_target(actor);
                if let Some(locked) = self.units[actor].enemy_state.locked_target.take() {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(locked),
                    );
                }
                if let Some(target) = target {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::EnterCounterStance { counter } => Some({
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.counter_stance = true;
                state.counter_attack = Some(counter);
                self.emit(
                    EventKind::StatusApplied(StatusKind::CounterStance),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::ClearCounterAndSingleAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => Some({
                if self.units[actor].enemy_state.counter_stance {
                    self.units[actor].enemy_state.counter_stance = false;
                    self.units[actor].enemy_state.counter_attack = None;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::CounterStance),
                        Some(actor),
                        Some(actor),
                    );
                }
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_7(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::SingleAttackMaxHpRatio {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
                restore_extra_action,
            } => Some({
                let target = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .max_by(|&left, &right| {
                        let lhs = u64::from(self.units[left].hp)
                            * u64::from(self.effective_max_hp(right).max(1));
                        let rhs = u64::from(self.units[right].hp)
                            * u64::from(self.effective_max_hp(left).max(1));
                        lhs.cmp(&rhs).then_with(|| right.cmp(&left))
                    });
                if let Some(target) = target {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                if restore_extra_action {
                    self.units[actor].enemy_state.extra_action_enabled = true;
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::LockAllWithDot {
                dot_element,
                disable_extra_action,
            } => Some({
                self.notify_active_ability(actor);
                let locked: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.can_enemy_target(unit) && self.has_elemental_dot(unit, dot_element)
                    })
                    .collect();
                let state = &mut self.units[actor].enemy_state;
                state.multi_locked_targets = locked.clone();
                if disable_extra_action {
                    state.extra_action_enabled = false;
                }
                for unit in locked {
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(actor),
                        Some(unit),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }
}
