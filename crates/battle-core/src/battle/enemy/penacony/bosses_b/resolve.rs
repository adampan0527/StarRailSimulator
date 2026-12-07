//! Battle skill resolution for Penacony bosses (Sam, Sam Swarm, and Sunday).
//! Split into per-boss helpers to stay under the function length limit.

use crate::{
    EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{EnemyDotScale, EnemyOnHit, EnemyPassiveKind, EnemyTurnFlow, OfficialEnemyKit},
        support::percentage_of,
    },
    fixture::Element,
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::penacony) fn resolve_bosses_b_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::SamEnterSecondaryCombustion
            | Skill::SamCombustionBlastAttack { .. }
            | Skill::SamSupernovaOverload { .. } => self.resolve_sam_skill(actor, kit, skill),
            Skill::SamSingleAttack { .. }
            | Skill::SamBlastAttack { .. }
            | Skill::SamGeneReplication { .. } => self.resolve_sam_swarm_a(actor, skill),
            Skill::SamSwarmApocalypse { .. } | Skill::SamPrimalHunger { .. } => {
                self.resolve_sam_swarm_b(actor, skill)
            }
            Skill::SundayCharge { .. }
            | Skill::SundayChorusDance { .. }
            | Skill::SundayTempest { .. } => self.resolve_sunday_a(actor, skill),
            Skill::SundayInTheLight { .. }
            | Skill::SundayWordCharge
            | Skill::SundayWordUnleash { .. } => self.resolve_sunday_b(actor, skill),
        }
    }

    fn resolve_sam_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::SamEnterSecondaryCombustion => {
                self.notify_active_ability(actor);
                if let EnemyPassiveKind::SamSecondaryCombustion {
                    speed_bonus_bp,
                    self_hp_cost_bp,
                    enhanced_dmg_bonus_bp,
                    molten_energy_max,
                    ..
                } = kit.passive
                {
                    self.apply_sam_self_hp_cost(actor, self_hp_cost_bp);
                    let had_vuln = self.units[actor].enemy_state.sam_exit_vuln_bp > 0;
                    let state = &mut self.units[actor].enemy_state;
                    state.enhanced_state = true;
                    state.toughness_locked = false;
                    state.extra_action_enabled = true;
                    state.speed_ratio_bonus_bp = speed_bonus_bp;
                    state.enhanced_damage_bonus_bp = enhanced_dmg_bonus_bp;
                    state.sam_molten_energy = molten_energy_max;
                    state.sam_exit_vuln_bp = 0;
                    if had_vuln {
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Vulnerability),
                            Some(actor),
                            Some(actor),
                        );
                    }
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::EndTurn
            }
            Skill::SamCombustionBlastAttack {
                element,
                normal_main_bp,
                normal_adj_bp,
                enhanced_main_bp,
                enhanced_adj_bp,
                sp_hit_milli,
            } => {
                let enhanced = self.units[actor].enemy_state.enhanced_state;
                let (main_bp, adj_bp) = if enhanced {
                    (enhanced_main_bp, enhanced_adj_bp)
                } else {
                    (normal_main_bp, normal_adj_bp)
                };
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_bp,
                        adj_bp,
                        sp_hit_milli,
                        sp_hit_milli,
                    );
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                if enhanced
                    && let EnemyPassiveKind::SamSecondaryCombustion {
                        self_hp_cost_bp, ..
                    } = kit.passive
                {
                    self.apply_sam_self_hp_cost(actor, self_hp_cost_bp);
                }
                EnemyTurnFlow::Continue
            }
            Skill::SamSupernovaOverload {
                element,
                multiplier_bp,
                sp_hit_milli,
                burn_multiplier_bp,
                burn_turns,
                burn_chance_bp,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let on_hit = Some(EnemyOnHit::Dot {
                        element: Element::Fire,
                        scale: EnemyDotScale::Attack(burn_multiplier_bp),
                        base_chance_bp: burn_chance_bp,
                        turns: burn_turns,
                    });
                    self.resolve_official_enemy_multi_hit(
                        actor, primary, &targets, element, on_hit,
                    );
                }
                if self.units[actor].enemy_state.enhanced_state
                    && let EnemyPassiveKind::SamSecondaryCombustion {
                        self_hp_cost_bp, ..
                    } = kit.passive
                {
                    self.apply_sam_self_hp_cost(actor, self_hp_cost_bp);
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_sam_swarm_a(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::SamSingleAttack {
                element,
                multiplier_bp,
                extra_per_sting_bp,
                sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let bonus_bp =
                        if self.units[actor].enemy_state.enhanced_state && extra_per_sting_bp > 0 {
                            let stings = self.count_living_sam_stings(actor);
                            extra_per_sting_bp.saturating_mul(u32::from(stings))
                        } else {
                            0
                        };
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp.saturating_add(bonus_bp),
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::SamBlastAttack {
                element,
                main_multiplier_bp,
                adj_multiplier_bp,
                extra_per_sting_bp,
                sp_hit_milli,
            } => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let bonus_bp =
                        if self.units[actor].enemy_state.enhanced_state && extra_per_sting_bp > 0 {
                            let stings = self.count_living_sam_stings(actor);
                            extra_per_sting_bp.saturating_mul(u32::from(stings))
                        } else {
                            0
                        };
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp.saturating_add(bonus_bp),
                        adj_multiplier_bp.saturating_add(bonus_bp),
                        sp_hit_milli,
                        sp_hit_milli,
                    );
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                EnemyTurnFlow::Continue
            }
            Skill::SamGeneReplication {
                speed_ratio_bp,
                predator_break_bp,
                summon_count,
                predator_turns,
            } => {
                self.notify_active_ability(actor);
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.enhanced_state = true;
                    state.speed_ratio_bonus_bp = speed_ratio_bp;
                    state.aux_counter = 0;
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                for _ in 0..summon_count {
                    self.summon_specific_enemy(actor, "8022012", None);
                }
                let stings: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.is_official_enemy_id(unit, "8022012")
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                for sting in stings {
                    self.units[sting].enemy_state.rapid_evolution = true;
                }
                // Grant 天敌 (+Break Effect & 100% immediate advance) to 1 living ally (deterministic: highest ATK).
                if let Some(predator) = self
                    .allies()
                    .filter(|&unit| self.units[unit].hp > 0 && !self.units[unit].departed)
                    .max_by_key(|&unit| self.effective_attack(unit))
                {
                    let normal_turns = self.units[predator].normal_turns;
                    self.units[predator].sam_predator_break_bp = predator_break_bp;
                    self.units[predator].sam_predator_expires_after_turn =
                        normal_turns.saturating_add(predator_turns);
                    self.advance(predator, 10_000);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_sam_swarm_b(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::SamSwarmApocalypse {
                element,
                multiplier_bp,
                extra_per_sting_bp,
                sp_hit_milli,
            } => {
                // Heal accumulated 旋覆甲壳 Erosion pool and clear 死灭本能 stacks.
                let erosion = std::mem::take(&mut self.units[actor].enemy_state.sam_erosion_pool);
                self.units[actor].enemy_state.aux_counter = 0;
                if erosion > 0 && self.units[actor].hp > 0 {
                    self.restore_hp_unmodified(actor, actor, erosion);
                }
                let bonus_bp =
                    if self.units[actor].enemy_state.enhanced_state && extra_per_sting_bp > 0 {
                        let stings = self.count_living_sam_stings(actor);
                        extra_per_sting_bp.saturating_mul(u32::from(stings))
                    } else {
                        0
                    };
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp.saturating_add(bonus_bp), sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                EnemyTurnFlow::Continue
            }
            Skill::SamPrimalHunger {
                speed_flat_micros,
                turns,
            } => {
                self.notify_active_ability(actor);
                let stings: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "8022012")
                    })
                    .collect();
                for sting in stings {
                    let normal_turns = self.units[sting].normal_turns;
                    self.units[sting].enemy_state.speed_bonus_micros = speed_flat_micros;
                    self.units[sting]
                        .enemy_state
                        .temp_defense_expires_after_turn = normal_turns.saturating_add(turns);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::SpeedUp),
                        Some(actor),
                        Some(sting),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_sunday_a(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::SundayCharge { .. } => {
                self.notify_active_ability(actor);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::SundayChorusDance {
                echo_multiplier_bp,
                failed,
            } => {
                self.notify_active_ability(actor);
                let active_echoes: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && self.is_official_enemy_id(unit, "3022010")
                            && self.units[unit].toughness > 0
                            && !self.is_crowd_controlled(unit)
                    })
                    .collect();
                if !failed
                    && !active_echoes.is_empty()
                    && let Some(target) = self.select_official_enemy_target(actor)
                {
                    for echo in active_echoes {
                        if self.units[target].hp == 0 {
                            break;
                        }
                        self.resolve_official_enemy_single_hit(
                            echo,
                            target,
                            Element::Imaginary,
                            echo_multiplier_bp,
                            10_000,
                            None,
                        );
                    }
                }
                self.restore_sunday_echo_toughness(actor);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::SundayTempest {
                main_multiplier_bp,
                echo_multiplier_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, main_multiplier_bp, sp_hit_milli))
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
                let active_echoes: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && self.is_official_enemy_id(unit, "3022010")
                            && self.units[unit].toughness > 0
                            && !self.is_crowd_controlled(unit)
                    })
                    .collect();
                for echo in active_echoes {
                    let echo_targets: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .map(|unit| (unit, echo_multiplier_bp, 10_000))
                        .collect();
                    if let Some(&(primary, _, _)) = echo_targets.first() {
                        self.resolve_official_enemy_multi_hit(
                            echo,
                            primary,
                            &echo_targets,
                            Element::Imaginary,
                            None,
                        );
                    }
                }
                self.restore_sunday_echo_toughness(actor);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_sunday_b(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::SundayInTheLight {
                shield_max_hp_bp,
                dmg_bonus_bp,
                dr_bp,
            } => {
                self.notify_active_ability(actor);
                let shield_amount =
                    percentage_of(self.effective_max_hp(actor), shield_max_hp_bp).max(1);
                self.apply_official_shield(actor, actor, shield_amount, 99, None);
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.toughness_locked = true;
                state.enhanced_damage_bonus_bp = dmg_bonus_bp;
                state.damage_reduction_bp = dr_bp;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::SundayWordCharge => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                if !state.sunday_time_pause_active {
                    state.sunday_time_pause_active = true;
                    state.sunday_time_pause_counter = 7;
                } else {
                    state.sunday_time_pause_counter =
                        state.sunday_time_pause_counter.saturating_sub(1);
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::SundayWordUnleash {
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.units[actor].enemy_state.sunday_time_pause_counter = 7;
                self.units[actor].enemy_state.attack_def_ignore_bp = 10_000;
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
                        Element::Imaginary,
                        None,
                    );
                }
                self.units[actor].enemy_state.attack_def_ignore_bp = 0;
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
