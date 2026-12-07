//! Amphoreus black-tide bosses skill resolution.

use crate::{
    Element, EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{EnemyBuffKind, EnemyPassiveKind, EnemyTurnFlow, OfficialEnemyKit},
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::amphoreus) fn resolve_black_tide_bosses_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::FlameReaverSummonBlast { .. } => {
                self.resolve_flame_reaver_summons(actor, kit, skill)
            }
            Skill::FlameReaverSummonAoe { .. } => {
                self.resolve_flame_reaver_summons(actor, kit, skill)
            }
            Skill::FlameReaverPrepareCoSacrifice => {
                self.resolve_flame_reaver_summons(actor, kit, skill)
            }
            Skill::FlameReaverCoSacrificeAbsorb { .. } => {
                self.resolve_flame_reaver_summons(actor, kit, skill)
            }
            Skill::FlameReaverP1Finisher { .. } => {
                self.resolve_flame_reaver_finishers(actor, kit, skill)
            }
            Skill::FlameReaverP2Charge { .. } => {
                self.resolve_flame_reaver_finishers(actor, kit, skill)
            }
            Skill::FlameReaverP2Finisher { .. } => {
                self.resolve_flame_reaver_finishers(actor, kit, skill)
            }
            Skill::AntiCreatorAttack { .. } => self.resolve_anti_creator_attack(actor, skill),
            Skill::AntiCreatorSkill07Charge
            | Skill::AntiCreatorSkill08Unleash { .. }
            | Skill::IrontombFallOfErudition => self.resolve_anti_creator_unleash(actor, skill),
            Skill::ZandarPotentialRealize { .. }
            | Skill::ZandarAntinomy { .. }
            | Skill::ZandarSwitchToPhase2 => self.resolve_zandar_phase1(actor, skill),
            Skill::ZandarDefragOptimize { .. } | Skill::ZandarFirstCause { .. } => {
                self.resolve_zandar_phase2(actor, skill)
            }
        }
    }

    fn resolve_flame_reaver_summons(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::FlameReaverSummonBlast {
                main_bp,
                adj_bp,
                hp_cost_bp,
                sp_hit_milli,
            } => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_bp,
                        adj_bp,
                        sp_hit_milli,
                        sp_hit_milli,
                    );
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Physical,
                        None,
                    );
                }
                self.flame_reaver_summon_vessels(actor, 2, 1, hp_cost_bp);
                EnemyTurnFlow::Continue
            }
            Skill::FlameReaverSummonAoe {
                multiplier_bp,
                hp_cost_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Physical,
                        None,
                    );
                }
                self.flame_reaver_summon_vessels(actor, 2, 2, hp_cost_bp);
                EnemyTurnFlow::Continue
            }
            Skill::FlameReaverPrepareCoSacrifice => {
                self.notify_active_ability(actor);
                let vessels: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.is_official_enemy_id(unit, "4032020")
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                for vessel in vessels {
                    self.units[vessel].enemy_state.flame_reaver_co_sacrifice = true;
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::FlameReaverCoSacrificeAbsorb { sp_hit_milli } => {
                let vessels: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.is_official_enemy_id(unit, "4032020")
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                for &vessel in &vessels {
                    let skill_tag = self.units[vessel].enemy_state.flame_reaver_vessel_skill;
                    if skill_tag == 1 {
                        if let Some(primary) = self.select_official_enemy_target(vessel) {
                            let targets = self.blast_enemy_targets(
                                primary,
                                5_000,
                                2_500,
                                sp_hit_milli / 2,
                                sp_hit_milli / 2,
                            );
                            self.resolve_official_enemy_multi_hit(
                                vessel,
                                primary,
                                &targets,
                                Element::Physical,
                                None,
                            );
                        }
                    } else {
                        let targets: Vec<_> = self
                            .party_units()
                            .filter(|&unit| self.can_enemy_target(unit))
                            .map(|unit| (unit, 5_000, sp_hit_milli / 2))
                            .collect();
                        if let Some(&(primary, _, _)) = targets.first() {
                            self.resolve_official_enemy_multi_hit(
                                vessel,
                                primary,
                                &targets,
                                Element::Physical,
                                None,
                            );
                        }
                    }
                }
                self.flame_reaver_absorb_vessels(actor, true);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_flame_reaver_finishers(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::FlameReaverP1Finisher {
                final_bp,
                per_stack_bp,
                sp_hit_milli,
            } => {
                let stacks =
                    std::mem::take(&mut self.units[actor].enemy_state.flame_reaver_calamity_stacks);
                for _ in 0..stacks {
                    let targets: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .map(|unit| (unit, per_stack_bp, 0))
                        .collect();
                    if let Some(&(primary, _, _)) = targets.first() {
                        self.resolve_official_enemy_multi_hit(
                            actor,
                            primary,
                            &targets,
                            Element::Physical,
                            None,
                        );
                    }
                }
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, final_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Physical,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::FlameReaverP2Charge {
                calamity_gain,
                hp_cost_bp,
            } => {
                self.notify_active_ability(actor);
                let max_calamity = match kit.passive {
                    EnemyPassiveKind::FlameReaverBoss { max_calamity, .. } => max_calamity,
                    _ => 16,
                };
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.enhanced_state = true;
                    state.flame_reaver_calamity_stacks = state
                        .flame_reaver_calamity_stacks
                        .saturating_add(calamity_gain)
                        .min(max_calamity);
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.flame_reaver_summon_vessels(actor, 4, 2, hp_cost_bp);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::FlameReaverP2Finisher {
                base_bp,
                per_stack_bp,
                sp_hit_milli,
            } => {
                self.flame_reaver_absorb_vessels(actor, false);
                let stacks =
                    std::mem::take(&mut self.units[actor].enemy_state.flame_reaver_calamity_stacks);
                self.units[actor].enemy_state.enhanced_state = false;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, base_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Physical,
                        None,
                    );
                }
                for _ in 0..stacks {
                    let extra: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .map(|unit| (unit, per_stack_bp, 0))
                        .collect();
                    if let Some(&(primary, _, _)) = extra.first() {
                        self.resolve_official_enemy_multi_hit(
                            actor,
                            primary,
                            &extra,
                            Element::Physical,
                            None,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_anti_creator_attack(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::AntiCreatorAttack {
                element,
                aoe,
                use_part_locked,
                multiplier_bp,
                sp_hit_milli,
                hate_gain_bp,
                energy_drain_ratio_bp,
                time_lock_value,
                time_lock_advance_step,
                clear_part_charge,
            } => {
                if clear_part_charge == 1 {
                    self.units[actor].enemy_state.anti_creator_part00_charge = false;
                } else if clear_part_charge == 2 {
                    self.units[actor].enemy_state.anti_creator_part01_charge = false;
                }
                let locked = if use_part_locked {
                    std::mem::take(
                        &mut self.units[actor]
                            .enemy_state
                            .anti_creator_part_locked_targets,
                    )
                } else {
                    Vec::new()
                };
                let targets: Vec<usize> = if aoe {
                    self.party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect()
                } else if use_part_locked {
                    let valid: Vec<usize> = locked
                        .into_iter()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect();
                    if valid.is_empty() {
                        self.select_official_enemy_target(actor)
                            .into_iter()
                            .collect()
                    } else {
                        valid
                    }
                } else {
                    self.select_official_enemy_target(actor)
                        .into_iter()
                        .collect()
                };
                if let Some(&primary) = targets.first() {
                    if targets.len() == 1 {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            primary,
                            element,
                            multiplier_bp,
                            sp_hit_milli,
                            None,
                        );
                    } else {
                        let multi: Vec<_> = targets
                            .iter()
                            .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                            .collect();
                        self.resolve_official_enemy_multi_hit(
                            actor, primary, &multi, element, None,
                        );
                    }
                    for &target in &targets {
                        if self.units[target].hp == 0 {
                            continue;
                        }
                        if energy_drain_ratio_bp > 0 {
                            self.anti_creator_drain_ally_energy(
                                actor,
                                target,
                                energy_drain_ratio_bp,
                            );
                        }
                        if time_lock_value > 0 {
                            self.anti_creator_apply_time_lock(
                                actor,
                                target,
                                time_lock_value,
                                time_lock_advance_step,
                            );
                        }
                    }
                }
                if hate_gain_bp > 0 {
                    self.anti_creator_add_hate(actor, hate_gain_bp);
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_anti_creator_unleash(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::AntiCreatorSkill07Charge => {
                self.units[actor].enemy_state.anti_creator_skill07_charging = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.anti_creator_restore_all_parts(actor);
                EnemyTurnFlow::Continue
            }
            Skill::AntiCreatorSkill08Unleash {
                multiplier_bp,
                sp_hit_milli,
                hate_gain_bp,
                energy_drain_ratio_bp,
                time_lock_value,
                time_lock_advance_step,
            } => {
                self.units[actor].enemy_state.anti_creator_skill07_charging = false;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                let mythos_active = self.anti_creator_is_part_active(actor, "4032060");
                let logos_active = self.anti_creator_is_part_active(actor, "4032070");
                let targets: Vec<usize> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    let multi: Vec<_> = targets
                        .iter()
                        .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                        .collect();
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &multi,
                        Element::Physical,
                        None,
                    );
                    if mythos_active {
                        let living_allies: Vec<usize> = targets
                            .iter()
                            .copied()
                            .filter(|&u| self.units[u].hp > 0)
                            .collect();
                        if !living_allies.is_empty() {
                            let pick = self.rng.below(living_allies.len() as u64) as usize;
                            self.anti_creator_apply_time_lock(
                                actor,
                                living_allies[pick],
                                time_lock_value,
                                time_lock_advance_step,
                            );
                        }
                    }
                    if logos_active {
                        for &target in &targets {
                            if self.units[target].hp > 0 {
                                self.anti_creator_drain_ally_energy(
                                    actor,
                                    target,
                                    energy_drain_ratio_bp,
                                );
                            }
                        }
                    }
                }
                if hate_gain_bp > 0 {
                    self.anti_creator_add_hate(actor, hate_gain_bp);
                }
                EnemyTurnFlow::Continue
            }
            Skill::IrontombFallOfErudition => {
                let tier = self.units[actor]
                    .enemy_state
                    .irontomb_chaos_tier
                    .saturating_add(1)
                    .min(4);
                self.units[actor].enemy_state.irontomb_chaos_tier = tier;
                self.irontomb_apply_black_blood_tier(actor, tier);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_zandar_phase1(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::ZandarPotentialRealize { damage_bp, heal_bp } => {
                self.notify_active_ability(actor);
                let target = self
                    .enemies()
                    .find(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && !self.units[unit]
                                .enemy_state
                                .dispellable_buffs
                                .iter()
                                .any(|b| matches!(b, EnemyBuffKind::ZandarPotentialRealized { .. }))
                    })
                    .or_else(|| {
                        self.enemies()
                            .find(|&unit| unit != actor && self.units[unit].hp > 0)
                    });
                if let Some(ally_enemy) = target {
                    let buffs = &mut self.units[ally_enemy].enemy_state.dispellable_buffs;
                    if !buffs
                        .iter()
                        .any(|b| matches!(b, EnemyBuffKind::ZandarPotentialRealized { .. }))
                    {
                        buffs.push(EnemyBuffKind::ZandarPotentialRealized {
                            damage_bp,
                            turn_start_heal_bp: heal_bp,
                        });
                    }
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(ally_enemy),
                    );
                    self.advance_ally_immediate(actor, ally_enemy);
                }
                EnemyTurnFlow::Continue
            }
            Skill::ZandarAntinomy {
                element,
                multiplier_bp,
                sp_hit_milli,
                target_count,
                duration_turns,
                ult_hp_loss_bp,
            } => {
                let mut candidates: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let mut chosen = Vec::new();
                for _ in 0..usize::from(target_count) {
                    if candidates.is_empty() {
                        break;
                    }
                    let idx = self.rng.below(candidates.len() as u64) as usize;
                    chosen.push(candidates.swap_remove(idx));
                }
                if !chosen.is_empty() {
                    let targets: Vec<_> = chosen
                        .iter()
                        .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                        .collect();
                    let primary = chosen[0];
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    for unit in chosen {
                        if self.units[unit].hp == 0 {
                            continue;
                        }
                        self.zandar_cleanse_ally_control(actor, unit);
                        let max_energy = self.plan.units[unit].kit.max_energy_milli();
                        if max_energy > 0 {
                            let saved = self.units[unit].energy_milli;
                            self.units[unit].zandar_antinomy_saved_energy_milli = saved;
                            self.units[unit].zandar_antinomy_turns = duration_turns.max(1);
                            self.units[unit].zandar_antinomy_hp_loss_bp = ult_hp_loss_bp;
                            if saved < max_energy {
                                self.gain_energy(actor, unit, max_energy - saved);
                            }
                        }
                        self.advance_ally_immediate(actor, unit);
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::ZandarSwitchToPhase2 => {
                self.zandar_switch_to_phase2(actor);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_zandar_phase2(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::ZandarDefragOptimize { law_hp_loss_bp } => {
                self.notify_active_ability(actor);
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                    .collect();
                for mate in teammates {
                    let state = &mut self.units[mate].enemy_state;
                    if !state
                        .dispellable_buffs
                        .iter()
                        .any(|b| matches!(b, EnemyBuffKind::ZandarPermanentFastAction))
                    {
                        state
                            .dispellable_buffs
                            .push(EnemyBuffKind::ZandarPermanentFastAction);
                    }
                    state.zandar_law_punishment_bp = law_hp_loss_bp;
                    state.zandar_law_source = Some(actor);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(mate),
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::ZandarFirstCause {
                element,
                base_total_multiplier_bp,
                per_stack_bonus_bp,
                sp_hit_milli,
                entangle_chance_bp,
                entangle_delay_bp,
                entangle_dmg_bp,
                entangle_turns,
            } => {
                self.zandar_cast_first_cause(
                    actor,
                    element,
                    base_total_multiplier_bp,
                    per_stack_bonus_bp,
                    sp_hit_milli,
                    entangle_chance_bp,
                    entangle_delay_bp,
                    entangle_dmg_bp,
                    entangle_turns,
                );
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
