//! Battle skill resolution for Penacony bosses (Death Meme, Argenti, and Aventurine).
//! Split into per-boss helpers to stay under the function length limit.

use crate::{
    EventKind, StatusKind,
    battle::{
        Battle, Kit,
        combat_status::DebuffKind,
        enemy::{EnemyOnHit, EnemyTurnFlow},
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::penacony) fn resolve_bosses_a_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::DeathSharpEulogy { .. }
            | Skill::DeathFadingLight
            | Skill::DeathEnterNightfall
            | Skill::DeathWateryGrave => self.resolve_death_meme_skill(actor, skill),
            Skill::ArgentiSummonStatues { .. } | Skill::ArgentiSoulfree => {
                self.resolve_argenti_skill(actor, skill)
            }
            Skill::AventurineBounce { .. }
            | Skill::AventurinePointsFountain { .. }
            | Skill::AventurineGambleSingle => self.resolve_aventurine_a(actor, skill),
            Skill::AventurineGambleAll { .. } | Skill::AventurineWinnerTakesAll { .. } => {
                self.resolve_aventurine_b(actor, skill)
            }
        }
    }

    fn resolve_death_meme_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::DeathSharpEulogy {
                damage_bonus_bp,
                turns,
            } => {
                self.notify_active_ability(actor);
                let expires = self.units[actor].normal_turns.saturating_add(turns);
                self.units[actor]
                    .enemy_state
                    .add_temp_damage_stack(damage_bonus_bp, 1, expires);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }
            Skill::DeathFadingLight => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.death_sunset_active = true;
                state.death_sunset_stacks = 0;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }
            Skill::DeathEnterNightfall => {
                self.notify_active_ability(actor);
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.death_nightfall_active = true;
                    state.death_nightfall_locked = [None, None];
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                // 301402006 步入良夜: restores full Energy to all living targetable allies.
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for ally in allies {
                    let max_en = self.plan.units[ally].kit.max_energy_milli();
                    if max_en > 0 {
                        self.gain_energy(actor, ally, max_en);
                    }
                }
                EnemyTurnFlow::EndTurn
            }
            Skill::DeathWateryGrave => {
                self.notify_active_ability(actor);
                let locked = self.units[actor].enemy_state.death_nightfall_locked;
                self.units[actor].enemy_state.death_nightfall_active = false;
                self.units[actor].enemy_state.death_nightfall_locked = [None, None];
                let mut victims: Vec<usize> = locked
                    .into_iter()
                    .flatten()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if victims.is_empty() {
                    let mut pool: Vec<_> = self
                        .allies()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect();
                    for _ in 0..2 {
                        if pool.is_empty() {
                            break;
                        }
                        let pick = self.random_index(pool.len());
                        victims.push(pool.remove(pick));
                    }
                }
                for victim in victims {
                    self.inflict_morbid_dream(actor, victim);
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_argenti_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::ArgentiSummonStatues { count } => {
                self.notify_active_ability(actor);
                const STATUES: [&str; 3] = ["3021020", "3021030", "3021040"];
                for _ in 0..count {
                    let living_enemies = self
                        .enemies()
                        .filter(|&unit| self.units[unit].hp > 0)
                        .count();
                    if living_enemies >= 5 {
                        break;
                    }
                    let pick = STATUES[self.rng.below(STATUES.len() as u64) as usize];
                    self.summon_specific_enemy(actor, pick, None);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::ArgentiSoulfree => {
                self.notify_active_ability(actor);
                let candidates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && !self.units[unit].enemy_state.enhanced_state
                            && matches!(
                                &self.plan.units[unit].kit,
                                Kit::OfficialEnemy(other)
                                    if matches!(
                                        other.enemy_id.as_str(),
                                        "3021020" | "3021030" | "3021040"
                                    )
                            )
                    })
                    .collect();
                if !candidates.is_empty() {
                    let chosen = candidates[self.rng.below(candidates.len() as u64) as usize];
                    self.units[chosen].enemy_state.enhanced_state = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(chosen),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_aventurine_a(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::AventurineBounce {
                element,
                multiplier_bp,
                phase1_hits,
                phase2_hits,
                sp_hit_milli,
            } => {
                let total_hits = if self.units[actor].enemy_state.boss_phase >= 2 {
                    phase2_hits
                } else {
                    phase1_hits
                };
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_bounce(
                        actor,
                        primary,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        total_hits.saturating_sub(1),
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::AventurinePointsFountain {
                element,
                multiplier_bp,
                energy_drain_milli,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, 0))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    for &(unit, _, _) in &targets {
                        if self.units[unit].hp > 0 {
                            let before = self.units[unit].energy_milli;
                            let after = before.saturating_sub(energy_drain_milli);
                            self.set_energy(actor, unit, after);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::AventurineGambleSingle => {
                self.notify_active_ability(actor);
                let gambler = self
                    .select_official_enemy_target(actor)
                    .filter(|&unit| unit < self.plan.ally_count)
                    .or_else(|| self.allies().find(|&unit| self.units[unit].hp > 0));
                if let Some(gambler) = gambler {
                    for _ in 0..2 {
                        self.summon_specific_enemy(actor, "8032030", None);
                    }
                    let boss_score = (self.rng.below(6) as u8) + 1;
                    let non_gamblers: Vec<_> = self
                        .party_units()
                        .filter(|&unit| unit != gambler && self.units[unit].hp > 0)
                        .collect();
                    for &other in &non_gamblers {
                        self.apply_permanent_debuff(
                            actor,
                            other,
                            DebuffKind::StrongReverberation,
                            0,
                        );
                    }
                    let state = &mut self.units[actor].enemy_state;
                    state.aventurine_gamble_active = true;
                    state.aventurine_gamble_phase2 = false;
                    state.action_suspended = true;
                    state.aventurine_boss_score = boss_score;
                    state.aventurine_gamble_scores = vec![(gambler, 0)];
                    state.aventurine_no_gambling_allies = non_gamblers;
                    state.aventurine_gamble_losers.clear();
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_aventurine_b(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::AventurineGambleAll {
                next_turn_delay_ratio_bp,
            } => {
                self.notify_active_ability(actor);
                let living_allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                if !living_allies.is_empty() {
                    for _ in 0..4 {
                        self.summon_specific_enemy(actor, "8032030", None);
                    }
                    let boss_score = (self.rng.below(8) as u8) + 2;
                    let state = &mut self.units[actor].enemy_state;
                    state.aventurine_gamble_active = true;
                    state.aventurine_gamble_phase2 = true;
                    state.aventurine_boss_score = boss_score;
                    state.aventurine_gamble_scores =
                        living_allies.into_iter().map(|u| (u, 0)).collect();
                    state.aventurine_no_gambling_allies.clear();
                    state.aventurine_gamble_losers.clear();
                    state.next_turn_delay_ratio_bp = Some(next_turn_delay_ratio_bp);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            Skill::AventurineWinnerTakesAll {
                element,
                multiplier_bp,
                sp_hit_milli,
                imprison_chance_bp,
                imprison_delay_bp,
            } => {
                let losers: Vec<_> =
                    std::mem::take(&mut self.units[actor].enemy_state.aventurine_gamble_losers)
                        .into_iter()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                        .collect();
                if let Some(&(primary, _, _)) = losers.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &losers,
                        element,
                        Some(EnemyOnHit::Imprisonment {
                            base_chance_bp: imprison_chance_bp,
                            delay_bp: imprison_delay_bp,
                            slow_bp: 1_000,
                        }),
                    );
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
