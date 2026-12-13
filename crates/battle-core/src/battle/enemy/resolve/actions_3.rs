//! Official enemy skill action resolution batch 3.

use super::super::super::Battle;
use super::super::super::combat_status::DebuffKind;
use super::super::super::support::percentage_of;
use super::super::EnemyBuffKind;
use super::super::{EnemySkillAction, EnemyTurnFlow, OfficialEnemyKit};
use crate::EventKind;
use crate::StatusKind;

impl Battle<'_> {
    pub(super) fn resolve_enemy_action_part_15(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::SelfDestructBlast {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
            } => Some({
                // Remove Initiate deathrattle before ForceKill so Self-Destruct does not trigger Chain Explosion.
                self.units[actor].enemy_state.deathrattle_triggered = true;
                self.units[actor].enemy_state.enhanced_state = false;
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    );
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                if self.units[actor].hp > 0 {
                    self.confirm_defeat(actor, actor);
                }
                EnemyTurnFlow::EndTurn
            }),
            EnemySkillAction::BuffAllEnemiesAttack {
                attack_bonus_bp,
                turns,
            } => Some({
                self.notify_active_ability(actor);
                let mates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for mate in mates {
                    let expires_after_turn = self.units[mate].normal_turns.saturating_add(turns);
                    let buffs = &mut self.units[mate].enemy_state.dispellable_buffs;
                    let updated = EnemyBuffKind::MaskFocusAttack {
                        source: actor,
                        attack_bp: attack_bonus_bp,
                        expires_after_turn,
                    };
                    if let Some(slot) = buffs.iter_mut().find(|buff| {
                        matches!(buff, EnemyBuffKind::MaskFocusAttack { source, .. } if *source == actor)
                    }) {
                        *slot = updated;
                    } else {
                        buffs.push(updated);
                    }
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(mate),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::SplitSingleAttackPostDot {
                element,
                hit_multipliers_bp,
                hit_sp_milli,
                hit_count,
                post_dot,
            } => Some({
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_split_single_hit(
                        actor,
                        target,
                        element,
                        hit_multipliers_bp,
                        hit_sp_milli,
                        hit_count,
                        post_dot,
                    );
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_16(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::BlastAttackGainEnhancedDamage {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
                damage_bonus_bp,
            } => Some({
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    );
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    if self.units[actor].hp > 0 {
                        let state = &mut self.units[actor].enemy_state;
                        state.enhanced_state = true;
                        state.enhanced_damage_bonus_bp = damage_bonus_bp;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::SplitSingleAttack {
                element,
                splits_bp,
                multiplier_bp,
                sp_hit_milli,
                clear_enhanced_after,
                set_overheat_after,
                on_final_hit,
            } => Some({
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_split_single(
                        actor,
                        target,
                        element,
                        &splits_bp,
                        multiplier_bp,
                        sp_hit_milli,
                        clear_enhanced_after,
                        set_overheat_after,
                        on_final_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::SplitBlastAttack {
                element,
                splits_bp,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
            } => Some({
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    );
                    self.resolve_official_enemy_split_blast(
                        actor, primary, &targets, element, &splits_bp,
                    );
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_17(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::LockTeamTarget { vulnerability_bp } => Some({
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.apply_team_target_lock(actor, target, vulnerability_bp);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::ClearTeamLockAndSingleAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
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
                    self.clear_team_target_lock_from(actor, Some(target));
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::ClearOverheat => Some({
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.aux_flag = false;
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::FrigidStorm {
                element,
                hit_ratios_bp,
                total_multiplier_bp,
                total_sp_hit_milli,
                on_hit,
            } => Some({
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        primary,
                        &targets,
                        element,
                        &hit_ratios_bp,
                        total_multiplier_bp,
                        total_sp_hit_milli,
                        Some(on_hit),
                    );
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_18(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::DevourSummonAndLock { attack_bonus_bp } => Some({
                self.notify_active_ability(actor);
                let own_summons: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                if !own_summons.is_empty() {
                    let chosen = own_summons[self.random_index(own_summons.len())];
                    self.units[chosen].hp = 0;
                    self.units[chosen].departed = true;
                    self.units[chosen].enemy_state.summon_owner = None;
                    self.clear_defeated_effects(chosen);
                    self.emit(EventKind::UnitDefeated, Some(actor), Some(chosen));
                }
                self.units[actor].enemy_state.attack_bonus_bp = attack_bonus_bp;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.units[actor].enemy_state.locked_target = Some(target);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(actor),
                        Some(target),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::DevourFailedSelfDefDown { defense_down_bp } => Some({
                self.notify_active_ability(actor);
                self.apply_guaranteed_debuff(
                    actor,
                    actor,
                    DebuffKind::DefenseDown,
                    defense_down_bp,
                    1,
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_19(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::FrigidCrush {
                element,
                hit_count,
                per_hit_multiplier_bp,
                per_hit_sp_milli,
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
                    let ratios = vec![10_000_u16; usize::from(hit_count)];
                    self.resolve_official_enemy_ratio_split_single(
                        actor,
                        target,
                        element,
                        &ratios,
                        per_hit_multiplier_bp,
                        per_hit_sp_milli,
                        Some(on_hit),
                    );
                }
                if self.units[actor].enemy_state.attack_bonus_bp > 0 {
                    self.units[actor].enemy_state.attack_bonus_bp = 0;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::ChargeWithToughnessLock => Some({
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                let was_enhanced = state.enhanced_state;
                state.enhanced_state = true;
                state.toughness_locked = true;
                if !was_enhanced {
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::SingleAttackPreferAlienDream {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => Some({
                let preferred = self
                    .party_units()
                    .find(|&unit| self.can_enemy_target(unit) && self.has_alien_dream(unit));
                if let Some(target) = preferred.or_else(|| self.select_official_enemy_target(actor))
                {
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

    pub(super) fn resolve_enemy_action_part_20(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::InflictAlienDream {
                aoe,
                base_chance_bp,
                turns,
                vuln_bp,
                heal_ratio_bp,
            } => Some({
                self.notify_active_ability(actor);
                if aoe {
                    if self.units[actor].enemy_state.enhanced_state {
                        self.units[actor].enemy_state.enhanced_state = false;
                        self.emit(
                            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                            Some(actor),
                            Some(actor),
                        );
                    }
                    let targets: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect();
                    for target in targets {
                        if self.roll_status(actor, target, base_chance_bp, true) {
                            self.apply_alien_dream(actor, target, vuln_bp, heal_ratio_bp, turns);
                        }
                    }
                } else {
                    let preferred = self
                        .party_units()
                        .find(|&unit| self.can_enemy_target(unit) && !self.has_alien_dream(unit));
                    if let Some(target) =
                        preferred.or_else(|| self.select_official_enemy_target(actor))
                        && self.roll_status(actor, target, base_chance_bp, true)
                    {
                        self.apply_alien_dream(actor, target, vuln_bp, heal_ratio_bp, turns);
                    }
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::GrantSingleAllyEnergyRatio {
                max_energy_ratio_bp,
            } => Some({
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let recipient = self.memosprite_owner(target).unwrap_or(target);
                    if self.units[recipient].hp > 0 {
                        let max_energy = self.plan.units[recipient].kit.max_energy_milli();
                        let gain = percentage_of(max_energy, max_energy_ratio_bp);
                        self.gain_energy(actor, recipient, gain);
                    }
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_21(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::AllAttackDrainEnergyRatio {
                element,
                multiplier_bp,
                sp_hit_milli,
                drain_max_energy_ratio_bp,
            } => Some({
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for ally in allies {
                    let max_energy = self.plan.units[ally].kit.max_energy_milli();
                    if max_energy > 0 {
                        let drain = percentage_of(max_energy, drain_max_energy_ratio_bp);
                        let after = self.units[ally].energy_milli.saturating_sub(drain);
                        self.set_energy(actor, ally, after);
                    }
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::NoOp => Some({
                self.notify_active_ability(actor);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AllTaunt {
                base_chance_bp,
                turns,
            } => Some({
                self.notify_active_ability(actor);
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for target in targets {
                    if self.roll_status(actor, target, base_chance_bp, true) {
                        self.apply_debuff(actor, target, DebuffKind::Taunt, 0, turns);
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::SplitSingleTailAttack {
                element,
                hit_count,
                per_hit_split_bp,
                final_hit_split_bp,
                multiplier_bp,
                sp_hit_milli,
            } => Some({
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_split_single_tail(
                        actor,
                        target,
                        element,
                        hit_count,
                        per_hit_split_bp,
                        final_hit_split_bp,
                        multiplier_bp,
                        sp_hit_milli,
                    );
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }
}
