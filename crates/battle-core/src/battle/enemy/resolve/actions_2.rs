//! Official enemy skill action resolution batch 2.

use super::super::super::Battle;
use super::super::super::resolve::DamageScale;
use super::super::super::resolve::Hit;
use super::super::EnemyBuffKind;
use super::super::{EnemySkillAction, EnemyTurnFlow, OfficialEnemyKit};
use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;

impl Battle<'_> {
    pub(super) fn resolve_enemy_action_part_8(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::AttackMultiLocked {
                element,
                dot_element,
                multiplier_bp,
                sp_hit_milli,
                restore_extra_action,
            } => Some({
                let locked =
                    std::mem::take(&mut self.units[actor].enemy_state.multi_locked_targets);
                for &unit in &locked {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(unit),
                    );
                }
                let targets: Vec<_> = locked
                    .into_iter()
                    .filter(|&unit| {
                        self.can_enemy_target(unit) && self.has_elemental_dot(unit, dot_element)
                    })
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                } else {
                    self.notify_active_ability(actor);
                    self.finish_enemy_action();
                }
                if restore_extra_action {
                    self.units[actor].enemy_state.extra_action_enabled = true;
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::SingleAttackPreferNonStrongReverberation {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
            } => Some({
                let preferred = self.party_units().find(|&unit| {
                    self.can_enemy_target(unit) && !self.has_strong_reverberation(unit)
                });
                if let Some(target) = preferred.or_else(|| self.select_official_enemy_target(actor))
                {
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
            EnemySkillAction::SelfTempDamageBuff {
                damage_bonus_bp,
                max_stacks,
                turns,
            } => Some({
                self.notify_active_ability(actor);
                let expires = self.units[actor].normal_turns.saturating_add(turns);
                self.units[actor].enemy_state.add_temp_damage_stack(
                    damage_bonus_bp,
                    max_stacks,
                    expires,
                );
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_9(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::ClearWeakState => Some({
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.aux_flag = false;
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AllAttackRandomDebuff {
                element,
                multiplier_bp,
                sp_hit_milli,
                debuff,
                max_targets_gt2,
                max_targets_le2,
            } => Some({
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit_with_random_debuff(
                        actor,
                        primary,
                        &targets,
                        element,
                        None,
                        Some((debuff, max_targets_gt2, max_targets_le2)),
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::SingleAttackScaledByAuxStacks {
                element,
                base_multiplier_bp,
                per_stack_multiplier_bp,
                sp_hit_milli,
            } => Some({
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let stacks = u32::from(self.units[actor].enemy_state.aux_counter);
                    let multiplier_bp = base_multiplier_bp
                        .saturating_add(per_stack_multiplier_bp.saturating_mul(stacks));
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &[target]);
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::ApplyEdict { rule } => Some({
                self.notify_active_ability(actor);
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.is_targetable(unit))
                    .collect();
                for target in allies {
                    self.apply_edict(actor, target, rule, 1);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_10(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::ChargeSkill => Some({
                self.notify_active_ability(actor);
                if !self.units[actor].enemy_state.enhanced_state {
                    self.units[actor].enemy_state.enhanced_state = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::BlastAttackBonusVsFear {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                fear_bonus_multiplier_bp,
                main_sp_hit_milli,
                adjacent_sp_hit_milli,
            } => Some({
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        main_sp_hit_milli,
                        adjacent_sp_hit_milli,
                    );
                    let feared_targets: Vec<_> = targets
                        .iter()
                        .map(|&(unit, _, _)| unit)
                        .filter(|&unit| self.has_terrified_or_fear(unit))
                        .collect();
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    for unit in feared_targets {
                        if self.units[unit].hp > 0 && fear_bonus_multiplier_bp > 0 {
                            self.strike(
                                actor,
                                unit,
                                DamageKind::Additional,
                                Hit {
                                    element,
                                    multiplier_bp: fear_bonus_multiplier_bp,
                                    toughness: 0,
                                    origin: None,
                                    scale: DamageScale::Attack,
                                },
                            );
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_11(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::AllAttackExitEnhanced {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
                restore_extra_action,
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
                let state = &mut self.units[actor].enemy_state;
                let was_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.aux_counter = 0;
                if restore_extra_action {
                    state.extra_action_enabled = true;
                }
                if was_enhanced {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::EndTurn
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_12(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::InflictRandomDot {
                single_target,
                dot_a,
                dot_b,
                apply_both,
                enter_dot_charge,
            } => Some({
                self.notify_active_ability(actor);
                let targets: Vec<_> = if single_target {
                    self.select_official_enemy_target(actor)
                        .into_iter()
                        .collect()
                } else {
                    self.party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect()
                };
                for target in targets {
                    if apply_both {
                        self.apply_enemy_dot_spec(actor, target, dot_a);
                        self.apply_enemy_dot_spec(actor, target, dot_b);
                    } else if self.random_index(2) == 0 {
                        self.apply_enemy_dot_spec(actor, target, dot_a);
                    } else {
                        self.apply_enemy_dot_spec(actor, target, dot_b);
                    }
                }
                if enter_dot_charge {
                    let marked: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit) && self.has_any_dot(unit))
                        .collect();
                    let state = &mut self.units[actor].enemy_state;
                    state.multi_locked_targets = marked.clone();
                    let was_enhanced = state.enhanced_state;
                    state.enhanced_state = true;
                    for unit in marked {
                        self.emit(
                            EventKind::StatusApplied(StatusKind::TargetLock),
                            Some(actor),
                            Some(unit),
                        );
                    }
                    if !was_enhanced {
                        self.emit(
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_13(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::SingleAttackGainStack {
                element,
                multiplier_bp,
                sp_hit_milli,
                stack_gain,
                max_stacks,
            } => Some({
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
                if self.units[actor].hp > 0 {
                    let state = &mut self.units[actor].enemy_state;
                    state.aux_counter =
                        state.aux_counter.saturating_add(stack_gain).min(max_stacks);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AllAttackGainStack {
                element,
                multiplier_bp,
                sp_hit_milli,
                stack_gain,
                max_stacks,
            } => Some({
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                if self.units[actor].hp > 0 {
                    let state = &mut self.units[actor].enemy_state;
                    state.aux_counter =
                        state.aux_counter.saturating_add(stack_gain).min(max_stacks);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::SelfGainStack {
                stack_gain,
                max_stacks,
            } => Some({
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.aux_counter = state.aux_counter.saturating_add(stack_gain).min(max_stacks);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_14(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::StackScaledBounceAttack {
                element,
                base_hits,
                multiplier_bp,
                sp_hit_milli,
            } => Some({
                let total_hits =
                    base_hits.saturating_add(self.units[actor].enemy_state.aux_counter);
                if total_hits > 0
                    && let Some(primary) = self.select_official_enemy_target(actor)
                {
                    self.resolve_official_enemy_non_repeating_bounce(
                        actor,
                        primary,
                        element,
                        total_hits,
                        multiplier_bp,
                        sp_hit_milli,
                    );
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::InspireTeammate {
                attack_bonus_bp,
                turns,
            } => Some({
                self.notify_active_ability(actor);
                let candidates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && !self.is_official_enemy_id(unit, "1002020")
                            && !self.units[unit].enemy_state.has_vagrant_inspire()
                    })
                    .collect();
                if let Some(&chosen) = candidates.get(self.random_index(candidates.len())) {
                    let expires_after_turn = self.units[chosen].normal_turns.saturating_add(turns);
                    self.units[chosen].enemy_state.dispellable_buffs.push(
                        EnemyBuffKind::VagrantInspire {
                            attack_bp: attack_bonus_bp,
                            expires_after_turn,
                        },
                    );
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(chosen),
                    );
                    self.shift_gauge(actor, chosen, 0, true);
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::LinkSupportingFire => Some({
                self.notify_active_ability(actor);
                self.link_supporting_fire(actor);
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }
}
