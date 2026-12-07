//! Amphoreus elites (Strife, Sky & Golden Blood) skill resolution.

use crate::{
    EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{EnemyTurnFlow, OfficialEnemyKit},
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::amphoreus) fn resolve_elites_b_skill(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::FormationBlast { .. } | Skill::ClaymoreEnterCharge => {
                self.resolve_elites_b_skill_part1(actor, skill)
            }
            Skill::ClaymoreSharedBloodbath { .. } => {
                self.resolve_elites_b_skill_part2(actor, skill)
            }
            Skill::SummonClaymoreSoldiers | Skill::GriffinDawnSweep { .. } => {
                self.resolve_elites_b_skill_part3(actor, skill)
            }
            Skill::GriffinLockTarget => self.resolve_elites_b_skill_part4(actor, skill),
            Skill::GriffinPraiseAquila { .. } | Skill::UnicornCrescentSweep { .. } => {
                self.resolve_elites_b_skill_part5(actor, skill)
            }
            Skill::UnicornLockTargets => self.resolve_elites_b_skill_part6(actor, skill),
            Skill::UnicornFullMoon { .. } => self.resolve_elites_b_skill_part7(actor, skill),
            Skill::SerpentCoiledCharge { .. } | Skill::SerpentSinbloodVortex { .. } => {
                self.resolve_elites_b_skill_part8(actor, skill)
            }
        }
    }

    fn resolve_elites_b_skill_part1(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::FormationBlast {
                element,
                multiplier_bp,
                sp_hit_milli,
                from_right,
            } => {
                let mut living: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if from_right {
                    living.reverse();
                }
                if !living.is_empty() {
                    let center_pos = if living.len() >= 2 { 1 } else { 0 };
                    let center = living[center_pos];
                    let mut targets = Vec::with_capacity(3);
                    if center_pos > 0 {
                        targets.push(living[center_pos - 1]);
                    }
                    targets.push(center);
                    if center_pos + 1 < living.len() {
                        targets.push(living[center_pos + 1]);
                    }
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        center,
                        &targets,
                        element,
                        &[10_000],
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::ClaymoreEnterCharge => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.extra_action_enabled = false;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_b_skill_part2(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::ClaymoreSharedBloodbath {
                element,
                base_total_multiplier_bp,
                per_summon_multiplier_bp,
                max_sacrificed_summons,
                vuln_total_bp,
                vuln_turns,
                sp_hit_milli,
            } => {
                let mut own_summons: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                let mut sacrificed = Vec::new();
                while sacrificed.len() < usize::from(max_sacrificed_summons)
                    && !own_summons.is_empty()
                {
                    let idx = self.rng.below(own_summons.len() as u64) as usize;
                    sacrificed.push(own_summons.swap_remove(idx));
                }
                let summon_count = sacrificed.len() as u32;
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let target_count = targets.len().max(1) as u32;
                let total_mult = base_total_multiplier_bp
                    .saturating_add(per_summon_multiplier_bp.saturating_mul(summon_count));
                let per_target_mult = total_mult / target_count;
                let per_target_vuln = vuln_total_bp / target_count;
                if let Some(&primary) = targets.first() {
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        primary,
                        &targets,
                        element,
                        &[10_000],
                        per_target_mult,
                        sp_hit_milli,
                        None,
                    );
                }
                for target in targets {
                    if self.units[target].hp > 0 && per_target_vuln > 0 {
                        self.apply_vulnerability(actor, target, per_target_vuln, vuln_turns);
                    }
                }
                for summon in sacrificed {
                    if self.units[summon].hp > 0 {
                        self.units[summon].hp = 0;
                        self.units[summon].toughness = 0;
                        self.units[summon].enemy_state.deathrattle_triggered = true;
                        self.emit(EventKind::UnitDefeated, Some(actor), Some(summon));
                    }
                }
                let state = &mut self.units[actor].enemy_state;
                let was_enhanced = std::mem::replace(&mut state.enhanced_state, false);
                state.extra_action_enabled = true;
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

    fn resolve_elites_b_skill_part3(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::SummonClaymoreSoldiers => {
                self.notify_active_ability(actor);
                let living = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                let count = if living <= 3 {
                    2
                } else if living <= 4 {
                    1
                } else {
                    0
                };
                if count > 0 {
                    self.summon_official_enemies(actor, count, false, &[]);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::GriffinDawnSweep {
                element,
                multiplier_bp,
                sp_hit_milli,
                summon_delays_bp,
            } => {
                let old_summons: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                for summon in old_summons {
                    self.units[summon].hp = 0;
                    self.units[summon].toughness = 0;
                    self.units[summon].enemy_state.deathrattle_triggered = true;
                    self.emit(EventKind::UnitDefeated, Some(actor), Some(summon));
                }
                self.summon_official_enemies(actor, 4, false, &summon_delays_bp);
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .take(3)
                    .collect();
                if let Some(&primary) = targets.first() {
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        primary,
                        &targets,
                        element,
                        &[10_000],
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    for target in targets {
                        if self.units[target].hp > 0 {
                            self.apply_sun_mark(actor, target);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_b_skill_part4(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::GriffinLockTarget => {
                self.notify_active_ability(actor);
                let marked: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.can_enemy_target(unit) && self.units[unit].sun_mark_owner.is_some()
                    })
                    .collect();
                let pool = if marked.is_empty() {
                    self.party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect()
                } else {
                    marked
                };
                if !pool.is_empty() {
                    let chosen = pool[self.rng.below(pool.len() as u64) as usize];
                    self.units[actor].enemy_state.locked_target = Some(chosen);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(actor),
                        Some(chosen),
                    );
                }
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.extra_action_enabled = false;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_b_skill_part5(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::GriffinPraiseAquila {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
            } => {
                let locked = self.units[actor]
                    .enemy_state
                    .locked_target
                    .take()
                    .filter(|&unit| self.can_enemy_target(unit));
                let target = locked.or_else(|| self.select_official_enemy_target(actor));
                let was_enhanced =
                    std::mem::replace(&mut self.units[actor].enemy_state.enhanced_state, false);
                if was_enhanced {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                if let Some(primary) = target {
                    let weighted = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        sp_hit_milli,
                    );
                    self.resolve_official_enemy_split_blast(
                        actor,
                        primary,
                        &weighted,
                        element,
                        &[2_500, 2_500, 2_500, 2_500],
                    );
                    for (unit, _, _) in weighted {
                        if self.units[unit].hp > 0 {
                            self.apply_sun_mark(actor, unit);
                        }
                    }
                }
                if let Some(prev) = locked {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(prev),
                    );
                }
                self.units[actor].enemy_state.extra_action_enabled = true;
                EnemyTurnFlow::Continue
            }
            Skill::UnicornCrescentSweep {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let mut living: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                living.reverse();
                let targets: Vec<_> = living.into_iter().take(3).collect();
                if let Some(&primary) = targets.first() {
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        primary,
                        &targets,
                        element,
                        &[10_000],
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    for target in targets {
                        if self.units[target].hp > 0 {
                            self.apply_moon_mark(actor, target);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_b_skill_part6(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::UnicornLockTargets => {
                self.notify_active_ability(actor);
                let mut marked: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.can_enemy_target(unit) && self.units[unit].moon_mark_owner.is_some()
                    })
                    .collect();
                let mut chosen = Vec::with_capacity(2);
                while chosen.len() < 2 && !marked.is_empty() {
                    let idx = self.rng.below(marked.len() as u64) as usize;
                    chosen.push(marked.swap_remove(idx));
                }
                if chosen.len() < 2 {
                    let mut rest: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit) && !chosen.contains(&unit))
                        .collect();
                    while chosen.len() < 2 && !rest.is_empty() {
                        let idx = self.rng.below(rest.len() as u64) as usize;
                        chosen.push(rest.swap_remove(idx));
                    }
                }
                chosen.sort_unstable();
                for &unit in &chosen {
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(actor),
                        Some(unit),
                    );
                }
                let state = &mut self.units[actor].enemy_state;
                state.multi_locked_targets = chosen;
                state.enhanced_state = true;
                state.extra_action_enabled = false;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_b_skill_part7(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::UnicornFullMoon {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let prev_locked =
                    std::mem::take(&mut self.units[actor].enemy_state.multi_locked_targets);
                let mut targets: Vec<_> = prev_locked
                    .iter()
                    .copied()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if targets.is_empty() {
                    let mut pool: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect();
                    while targets.len() < 2 && !pool.is_empty() {
                        let idx = self.rng.below(pool.len() as u64) as usize;
                        targets.push(pool.swap_remove(idx));
                    }
                    targets.sort_unstable();
                }
                let was_enhanced =
                    std::mem::replace(&mut self.units[actor].enemy_state.enhanced_state, false);
                if was_enhanced {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                if !targets.is_empty() {
                    let primary = targets[0];
                    if targets.len() >= 2 {
                        let pair = [targets[0], targets[1]];
                        self.resolve_official_enemy_split_aoe(
                            actor,
                            primary,
                            &pair,
                            element,
                            &[3_333, 3_333, 3_334],
                            multiplier_bp,
                            sp_hit_milli,
                            None,
                        );
                    } else {
                        self.resolve_official_enemy_split_aoe(
                            actor,
                            primary,
                            &[primary],
                            element,
                            &[1_667, 1_667, 1_666, 1_667, 1_667, 1_666],
                            multiplier_bp,
                            sp_hit_milli,
                            None,
                        );
                    }
                    for &unit in &targets {
                        if self.units[unit].hp > 0 {
                            self.apply_moon_mark(actor, unit);
                        }
                    }
                }
                for unit in prev_locked {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(unit),
                    );
                }
                self.units[actor].enemy_state.extra_action_enabled = true;
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_b_skill_part8(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::SerpentCoiledCharge {
                stacks,
                delay_ratio_bp,
            } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.aux_counter = stacks;
                state.extra_action_enabled = false;
                state.next_turn_delay_ratio_bp = Some(delay_ratio_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            Skill::SerpentSinbloodVortex {
                element,
                base_multiplier_bp,
                per_stack_multiplier_bp,
                sp_hit_milli,
                corrosion_transfer_bp,
                corrosion_heal_bp,
                corrosion_strongth_bp,
            } => {
                let stacks = u32::from(self.units[actor].enemy_state.aux_counter);
                let total_mult = base_multiplier_bp
                    .saturating_add(per_stack_multiplier_bp.saturating_mul(stacks));
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let hp_before: Vec<_> = targets
                    .iter()
                    .map(|&unit| (unit, self.units[unit].hp))
                    .collect();
                if let Some(&primary) = targets.first() {
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        primary,
                        &targets,
                        element,
                        &[1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 4_000],
                        total_mult,
                        sp_hit_milli,
                        None,
                    );
                }
                self.apply_corrosion_with_params(
                    actor,
                    &hp_before,
                    corrosion_transfer_bp,
                    corrosion_heal_bp,
                    corrosion_strongth_bp,
                );
                self.clear_serpent_charge(actor);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
