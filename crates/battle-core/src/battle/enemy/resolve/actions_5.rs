//! Official enemy skill action resolution batch 5.

use super::super::super::Battle;
use super::super::super::Kit;
use super::super::super::support::percentage_of;
use super::super::EnemyOnHit;
use super::super::EnemyPassiveKind;
use super::super::{EnemySkillAction, EnemyTurnFlow, OfficialEnemyKit};
use crate::EventKind;
use crate::StatusKind;
use crate::fixture::Element;

impl Battle<'_> {
    pub(super) fn resolve_enemy_action_part_29(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::AquilaCrowAction {
                single_bp,
                sp_hit_milli,
                temp_add,
                thunder_add,
            } => Some({
                let owner_phase = self.units[actor]
                    .enemy_state
                    .summon_owner
                    .map_or(1, |owner| self.units[owner].enemy_state.boss_phase);
                if owner_phase <= 1 {
                    self.notify_active_ability(actor);
                    if let Some(owner) = self.units[actor].enemy_state.summon_owner {
                        self.aquila_add_temperature(owner, temp_add);
                    }
                    self.finish_enemy_action();
                } else {
                    if let Some(owner) = self.units[actor].enemy_state.summon_owner {
                        self.aquila_add_thunder(owner, thunder_add);
                    }
                    if let Some(target) = self.select_official_enemy_target(actor) {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Thunder,
                            single_bp,
                            sp_hit_milli,
                            None,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::FlameReaverVesselIdle => Some({
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_30(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::AntiCreatorPartAttack {
                element,
                mode,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                hate_gain_bp,
                delay_bp,
                sp_drain,
            } => Some({
                let on_hit = (delay_bp > 0).then_some(EnemyOnHit::ActionDelay {
                    base_chance_bp: 10_000,
                    delay_bp,
                });
                match mode {
                    0 => {
                        if let Some(target) = self.select_official_enemy_target(actor) {
                            self.resolve_official_enemy_single_hit(
                                actor,
                                target,
                                element,
                                main_multiplier_bp,
                                sp_hit_milli,
                                on_hit,
                            );
                        }
                    }
                    1 => {
                        if let Some(primary) = self.select_official_enemy_target(actor) {
                            let targets = self.blast_enemy_targets(
                                primary,
                                main_multiplier_bp,
                                adjacent_multiplier_bp,
                                sp_hit_milli,
                                sp_hit_milli,
                            );
                            self.resolve_official_enemy_multi_hit(
                                actor, primary, &targets, element, on_hit,
                            );
                        }
                    }
                    _ => {
                        let targets: Vec<_> = self
                            .party_units()
                            .filter(|&unit| self.can_enemy_target(unit))
                            .map(|unit| (unit, main_multiplier_bp, sp_hit_milli))
                            .collect();
                        if let Some(&(primary, _, _)) = targets.first() {
                            self.resolve_official_enemy_multi_hit(
                                actor, primary, &targets, element, on_hit,
                            );
                        }
                        if sp_drain > 0 && self.skill_points > 0 {
                            let next = self.skill_points.saturating_sub(sp_drain);
                            self.set_skill_points(actor, next);
                        }
                    }
                }
                if hate_gain_bp > 0
                    && let Some(owner) = self.units[actor].enemy_state.summon_owner
                    && self.units[owner].hp > 0
                {
                    self.anti_creator_add_hate(owner, hate_gain_bp);
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_31(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::AntiCreatorPartCharge {
                is_logos,
                lock_count,
            } => Some({
                if let Some(owner) = self.units[actor].enemy_state.summon_owner
                    && self.units[owner].hp > 0
                {
                    if is_logos {
                        self.units[owner].enemy_state.anti_creator_part01_charge = true;
                        self.units[actor].enemy_state.anti_creator_part01_charge = true;
                    } else {
                        self.units[owner].enemy_state.anti_creator_part00_charge = true;
                        self.units[actor].enemy_state.anti_creator_part00_charge = true;
                    }
                    if lock_count > 0 {
                        let mut candidates: Vec<usize> = self
                            .party_units()
                            .filter(|&unit| self.can_enemy_target(unit))
                            .collect();
                        let mut locked = Vec::new();
                        for _ in 0..usize::from(lock_count) {
                            if candidates.is_empty() {
                                break;
                            }
                            let idx = self.rng.below(candidates.len() as u64) as usize;
                            locked.push(candidates.remove(idx));
                        }
                        self.units[owner]
                            .enemy_state
                            .anti_creator_part_locked_targets = locked;
                    }
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AntiCreatorPartRecover => Some({
                self.units[actor].enemy_state.anti_creator_part_broken = false;
                let full_hp = self.effective_max_hp(actor).max(1);
                self.restore_hp_unmodified(actor, actor, full_hp);
                if let Some(owner) = self.units[actor].enemy_state.summon_owner
                    && self.units[owner].hp > 0
                {
                    self.anti_creator_refresh_damage_reduction(owner);
                }
                EnemyTurnFlow::EndTurn
            }),
            EnemySkillAction::PolluxArmBasic {
                multiplier_bp,
                sp_hit_milli,
            } => Some({
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Quantum,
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

    pub(super) fn resolve_enemy_action_part_32(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::PolluxArmEmpoweredBlast {
                main_multiplier_bp,
                adjacent_multiplier_bp,
                decay_max_hp_bp,
                hp_threshold_bp,
                sp_hit_milli,
            } => Some({
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let blast = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        sp_hit_milli,
                    );
                    let mut normal_targets = Vec::new();
                    let mut decay_targets = Vec::new();
                    for (unit, mult, sp) in blast {
                        let max_hp = self.effective_max_hp(unit).max(1);
                        if self.units[unit].hp > percentage_of(max_hp, hp_threshold_bp) {
                            decay_targets.push((unit, sp));
                        } else {
                            normal_targets.push((unit, mult, sp));
                        }
                    }
                    if let Some(&(first, _, _)) = normal_targets.first() {
                        self.resolve_official_enemy_multi_hit(
                            actor,
                            first,
                            &normal_targets,
                            Element::Quantum,
                            None,
                        );
                    }
                    if !decay_targets.is_empty() {
                        if normal_targets.is_empty() {
                            self.notify_active_ability(actor);
                        }
                        for (unit, sp) in decay_targets {
                            self.deal_pollux_decay_damage(actor, unit, decay_max_hp_bp, false);
                            if self.units[unit].hp > 0 && sp > 0 {
                                self.gain_energy(actor, unit, sp);
                            }
                            self.units[unit].pollux_thirst_blood = true;
                        }
                        if normal_targets.is_empty() {
                            self.finish_enemy_action();
                            self.resolve_follow_ups();
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_33(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::ApoliSproutStrike {
                element,
                multiplier_bp,
                sp_hit_milli,
                decay_threshold,
                phantom_turns,
                hp_drain_bp,
            } => Some({
                let target = self.units[actor]
                    .enemy_state
                    .locked_target
                    .filter(|&u| self.can_enemy_target(u))
                    .or_else(|| self.select_official_enemy_target(actor));
                if let Some(target) = target {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    let apoli_alive = self
                        .enemies()
                        .any(|u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "5034010"));
                    if self.units[target].hp > 0 {
                        self.apoli_apply_decay_stack(actor, target, decay_threshold, phantom_turns);
                        if apoli_alive && hp_drain_bp > 0 {
                            self.apply_prana_siphon(actor, target, hp_drain_bp, 2);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::ApoliSproutFeedforward {
                heal_ratio_bp,
                dmg_bonus_bp,
                dmg_turns,
                max_stacks,
            } => Some({
                let target_enemy = self
                    .enemies()
                    .find(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "5034010"))
                    .or_else(|| {
                        self.enemies()
                            .filter(|&u| self.units[u].hp > 0)
                            .min_by_key(|&u| self.units[u].hp)
                    });
                if let Some(ally_enemy) = target_enemy {
                    let heal = percentage_of(self.effective_max_hp(ally_enemy), heal_ratio_bp);
                    if heal > 0 {
                        self.restore_hp_unmodified(actor, ally_enemy, heal);
                    }
                    let expires = self.units[ally_enemy]
                        .normal_turns
                        .saturating_add(dmg_turns.max(1));
                    let state = &mut self.units[ally_enemy].enemy_state;
                    state.temp_damage_stacks =
                        state.temp_damage_stacks.saturating_add(1).min(max_stacks);
                    state.temp_damage_per_stack_bp = dmg_bonus_bp;
                    state.temp_damage_expires_after_turn =
                        state.temp_damage_expires_after_turn.max(expires);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(ally_enemy),
                    );
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_34(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::GuijiComedianStrike {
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
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsFeixiaoPartAttack {
                part_kind,
                element,
                normal_mult_bp,
                resonant_mult_bp,
                blast,
                sp_hit_milli,
            } => Some({
                self.as_feixiao_part_attack(
                    actor,
                    part_kind,
                    element,
                    normal_mult_bp,
                    resonant_mult_bp,
                    blast,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsInstigatorAbundanceDrain {
                energy_drain_milli,
                phase2,
            } => Some({
                self.as_instigator_abundance_lotus_act(actor, energy_drain_milli, phase2);
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsInstigatorDestructionPrana {
                prana_bp,
                prana_turns,
                base_chance_bp,
                sp_hit_milli,
            } => Some({
                self.as_instigator_destruction_lotus_act(
                    actor,
                    prana_bp,
                    prana_turns,
                    base_chance_bp,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::SparkleConOutputNodeAct { is_ally_node } => Some({
                self.sparkle_con_output_node_act(actor, is_ally_node);
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_35(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::EvilLotusBudBloom => Some({
                self.notify_active_ability(actor);
                let boss = self.enemies().find(|&unit| {
                    self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5024010")
                });
                if let Some(boss) = boss
                    && let Kit::OfficialEnemy(boss_kit) = &self.plan.units[boss].kit
                    && let EnemyPassiveKind::EvilLotusLaughStop {
                        smile_dmg_per_stack_bp,
                        smile_max_stacks,
                        ..
                    } = boss_kit.passive
                {
                    let state = &mut self.units[boss].enemy_state;
                    state.evil_lotus_smile_dmg_bp = smile_dmg_per_stack_bp;
                    state.evil_lotus_smile_stacks = state
                        .evil_lotus_smile_stacks
                        .saturating_add(1)
                        .min(smile_max_stacks);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(boss),
                    );
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsDoomsdayRightHandAttack {
                multiplier_bp,
                sp_hit_milli,
                enchant_count,
            } => Some({
                self.notify_active_ability(actor);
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
                        Element::Imaginary,
                        None,
                    );
                }
                if enchant_count > 0 {
                    for unit in allies.into_iter().take(usize::from(enchant_count)) {
                        if self.units[unit].hp > 0 {
                            self.as_doomsday_apply_enchant(actor, unit, false);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }),
            EnemySkillAction::AsDoomsdayLeftHandAttack {
                multiplier_bp,
                sp_hit_milli,
                inflict_enchant,
            } => Some({
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Quantum,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    if inflict_enchant && self.units[target].hp > 0 {
                        self.as_doomsday_apply_enchant(actor, target, true);
                    }
                }
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }
}
