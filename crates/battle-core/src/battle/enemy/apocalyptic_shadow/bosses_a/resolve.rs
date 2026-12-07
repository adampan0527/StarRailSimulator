//! Apocalyptic Shadow bosses (Doomsday, Starcrusher, Cocolia, Kafka) skill resolution.

use crate::{
    Action, Element, EventKind, StatusKind,
    battle::{
        Battle, SummonTurn,
        enemy::{EnemyDotScale, EnemyOnHit, EnemyPassiveKind, EnemyTurnFlow, OfficialEnemyKit},
    },
    fixture::GAUGE_FULL,
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::apocalyptic_shadow) fn resolve_as_bosses_a_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::DoomsdayCoreRecover
            | Skill::StarcrusherRadiantVenom { .. }
            | Skill::StarcrusherCannibalism { .. } => {
                self.resolve_as_bosses_a_skill_part1(actor, skill)
            }
            Skill::StarcrusherNestCharge { .. } | Skill::StarcrusherCollapseAoe { .. } => {
                self.resolve_as_bosses_a_skill_part2(actor, kit, skill)
            }
            Skill::CocoliaSingleWithExtra { .. } | Skill::CocoliaSummonIceEdges => {
                self.resolve_as_bosses_a_skill_part3(actor, skill)
            }
            Skill::CocoliaUltimateAoe { .. } | Skill::CocoliaCharge { .. } => {
                self.resolve_as_bosses_a_skill_part4(actor, skill)
            }
            Skill::CocoliaShatterBlast { .. } => self.resolve_as_bosses_a_skill_part5(actor, skill),
            Skill::KafkaWhisperOfDead { .. } => self.resolve_as_bosses_a_skill_part6(actor, skill),
            Skill::KafkaPsychSuggestion { .. } => {
                self.resolve_as_bosses_a_skill_part7(actor, skill)
            }
        }
    }

    fn resolve_as_bosses_a_skill_part1(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::DoomsdayCoreRecover => {
                self.notify_active_ability(actor);
                self.as_doomsday_revive_parts(actor);
                EnemyTurnFlow::EndTurn
            }
            Skill::StarcrusherRadiantVenom {
                multiplier_bp,
                sp_hit_milli,
                entangle_delay_bp,
                entangle_dot_bp,
            } => {
                self.notify_active_ability(actor);
                let target = self
                    .random_party_target_matching(|battle, unit| {
                        battle.units[unit].entanglement.is_none()
                    })
                    .or_else(|| self.select_official_enemy_target(actor));
                if let Some(target) = target {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Quantum,
                        multiplier_bp,
                        sp_hit_milli,
                        Some(EnemyOnHit::Entanglement {
                            base_chance_bp: 10_000,
                            delay_bp: entangle_delay_bp,
                            damage_multiplier_bp: entangle_dot_bp,
                        }),
                    );
                }
                self.summon_specific_enemy(actor, "8022031", None);
                EnemyTurnFlow::Continue
            }
            Skill::StarcrusherCannibalism { growth_atk_bp } => {
                self.notify_active_ability(actor);
                if self.units[actor].enemy_state.as_starcrusher_eggs > 0 {
                    self.units[actor].enemy_state.as_starcrusher_eggs -= 1;
                }
                let minions: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && (self.is_official_enemy_id(unit, "8022031")
                                || self.is_official_enemy_id(unit, "8022021"))
                    })
                    .collect();
                for minion in minions {
                    let reached_max = {
                        let st = &mut self.units[minion].enemy_state;
                        let prev = st.as_starcrusher_growth_stacks;
                        st.as_starcrusher_growth_stacks = prev.saturating_add(1).min(3);
                        st.as_starcrusher_growth_atk_bp = growth_atk_bp;
                        st.attack_bonus_bp = u32::from(st.as_starcrusher_growth_stacks)
                            .saturating_mul(growth_atk_bp);
                        prev < 3 && st.as_starcrusher_growth_stacks == 3
                    };
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(minion),
                    );
                    if reached_max && self.is_official_enemy_id(minion, "8022021") {
                        self.shift_gauge(actor, minion, 0, true);
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_bosses_a_skill_part2(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::StarcrusherNestCharge {
                eggs_gain,
                next_turn_delay_ratio_bp,
            } => {
                self.notify_active_ability(actor);
                let max_eggs = match kit.passive {
                    EnemyPassiveKind::AsStarcrusherBoss { max_eggs, .. } => max_eggs,
                    _ => 7,
                };
                let state = &mut self.units[actor].enemy_state;
                state.as_starcrusher_charged = true;
                state.toughness_locked = true;
                state.as_starcrusher_eggs = state
                    .as_starcrusher_eggs
                    .saturating_add(eggs_gain)
                    .min(max_eggs);
                state.next_turn_delay_ratio_bp = Some(next_turn_delay_ratio_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::EndTurn
            }
            Skill::StarcrusherCollapseAoe {
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.as_starcrusher_charged = false;
                self.units[actor].enemy_state.toughness_locked = false;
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
                        Element::Quantum,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_bosses_a_skill_part3(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::CocoliaSingleWithExtra {
                element,
                multiplier_bp,
                sp_hit_milli,
                freeze_chance_bp,
                freeze_turns,
                freeze_dot_bp,
                imprison_chance_bp,
                imprison_delay_bp,
                imprison_slow_bp,
            } => {
                self.notify_active_ability(actor);
                let target = self
                    .random_party_target_matching(|battle, unit| {
                        battle.units[unit].as_cocolia_locked_by.is_none()
                    })
                    .or_else(|| self.select_official_enemy_target(actor));
                let on_hit = if freeze_chance_bp > 0 {
                    Some(EnemyOnHit::Freeze {
                        base_chance_bp: freeze_chance_bp,
                        damage_multiplier_bp: freeze_dot_bp,
                        turns: freeze_turns,
                    })
                } else if imprison_chance_bp > 0 {
                    Some(EnemyOnHit::Imprisonment {
                        base_chance_bp: imprison_chance_bp,
                        delay_bp: imprison_delay_bp,
                        slow_bp: u32::from(imprison_slow_bp),
                    })
                } else {
                    None
                };
                let bonus_bp = self.as_cocolia_freeze_dmg_bonus_bp(actor);
                let prev_bonus = self.units[actor].enemy_state.enhanced_damage_bonus_bp;
                self.units[actor].enemy_state.enhanced_damage_bonus_bp =
                    prev_bonus.saturating_add(bonus_bp);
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
                // 逃无可逃: extra-cast on every ally locked by an active unbroken Ice Edge.
                let locked_allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| {
                        self.can_enemy_target(unit)
                            && self.units[unit].as_cocolia_locked_by.is_some_and(|edge| {
                                self.units[edge].hp > 0 && self.units[edge].toughness > 0
                            })
                    })
                    .collect();
                for locked in locked_allies {
                    if self.units[locked].hp > 0 {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            locked,
                            element,
                            multiplier_bp,
                            sp_hit_milli,
                            on_hit,
                        );
                    }
                }
                self.units[actor].enemy_state.enhanced_damage_bonus_bp = prev_bonus;
                EnemyTurnFlow::Continue
            }
            Skill::CocoliaSummonIceEdges => {
                self.notify_active_ability(actor);
                self.as_cocolia_summon_ice_edges(actor);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_bosses_a_skill_part4(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::CocoliaUltimateAoe {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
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
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                let state = &mut self.units[actor].enemy_state;
                let charge_bp = state.as_cocolia_charge_dmg_bp;
                state.as_cocolia_charged = false;
                state.as_cocolia_charge_dmg_bp = 0;
                state.enhanced_damage_bonus_bp = prev_bonus.saturating_sub(charge_bp);
                EnemyTurnFlow::EndTurn
            }
            Skill::CocoliaCharge { damage_bonus_bp } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.as_cocolia_charged = true;
                state.as_cocolia_charge_dmg_bp = damage_bonus_bp;
                state.enhanced_damage_bonus_bp = state
                    .enhanced_damage_bonus_bp
                    .saturating_add(damage_bonus_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::EndTurn
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_bosses_a_skill_part5(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::CocoliaShatterBlast {
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                let primary = self
                    .random_party_target_matching(|battle, unit| battle.is_frozen(unit))
                    .or_else(|| self.select_official_enemy_target(actor));
                if let Some(primary) = primary {
                    let bonus_bp = self.as_cocolia_freeze_dmg_bonus_bp(actor);
                    let prev_bonus = self.units[actor].enemy_state.enhanced_damage_bonus_bp;
                    self.units[actor].enemy_state.enhanced_damage_bonus_bp =
                        prev_bonus.saturating_add(bonus_bp);
                    let adjs = self.as_adjacent_allies(primary);
                    let adj_was_frozen = adjs.iter().any(|&u| self.is_frozen(u));
                    let mut targets = vec![(primary, main_multiplier_bp, sp_hit_milli)];
                    for &adj in &adjs {
                        targets.push((adj, adjacent_multiplier_bp, sp_hit_milli));
                    }
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Ice,
                        None,
                    );
                    if self.units[primary].frozen.take().is_some() {
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Frozen),
                            Some(actor),
                            Some(primary),
                        );
                    }
                    if adj_was_frozen && self.units[primary].hp > 0 {
                        let repeat_targets: Vec<_> =
                            std::iter::once((primary, main_multiplier_bp, sp_hit_milli))
                                .chain(
                                    adjs.into_iter()
                                        .filter(|&u| self.units[u].hp > 0)
                                        .map(|u| (u, adjacent_multiplier_bp, sp_hit_milli)),
                                )
                                .collect();
                        self.resolve_official_enemy_multi_hit(
                            actor,
                            primary,
                            &repeat_targets,
                            Element::Ice,
                            None,
                        );
                    }
                    self.units[actor].enemy_state.enhanced_damage_bonus_bp = prev_bonus;
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_bosses_a_skill_part6(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::KafkaWhisperOfDead {
                element,
                single_multiplier_bp,
                shocked_aoe_multiplier_bp,
                sp_hit_milli,
                shock_chance_bp,
                shock_turns,
                shock_dot_bp,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let had_shock = self.unit_has_shock(target);
                    self.resolve_official_enemy_ratio_split_single(
                        actor,
                        target,
                        element,
                        &[5_000, 5_000],
                        single_multiplier_bp,
                        sp_hit_milli,
                        Some(EnemyOnHit::Dot {
                            element: Element::Thunder,
                            scale: EnemyDotScale::Attack(shock_dot_bp),
                            base_chance_bp: shock_chance_bp,
                            turns: shock_turns,
                        }),
                    );
                    if had_shock && self.units[target].hp > 0 {
                        self.detonate_dots(actor, target, element, 10_000, Action::Skill);
                    }
                    let shocked_allies: Vec<_> = self
                        .allies()
                        .filter(|&unit| self.can_enemy_target(unit) && self.unit_has_shock(unit))
                        .collect();
                    if let Some(&primary) = shocked_allies.first() {
                        let hits: Vec<_> = shocked_allies
                            .iter()
                            .map(|&unit| (unit, shocked_aoe_multiplier_bp, 0))
                            .collect();
                        self.resolve_official_enemy_multi_hit(actor, primary, &hits, element, None);
                        for ally in shocked_allies {
                            if self.units[ally].hp > 0 && self.unit_has_shock(ally) {
                                self.detonate_dots(actor, ally, element, 10_000, Action::Skill);
                            }
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_bosses_a_skill_part7(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::KafkaPsychSuggestion {
                turns,
                damage_ratio_bp,
                chance_bp,
            } => {
                self.notify_active_ability(actor);
                let candidates: Vec<_> = self
                    .allies()
                    .filter(|&unit| {
                        self.can_enemy_target(unit) && !self.units[unit].as_kafka_suggestion
                    })
                    .take(2)
                    .collect();
                let mut applied_any = false;
                for ally in candidates {
                    if self.roll_status(actor, ally, chance_bp, false) {
                        self.units[ally].as_kafka_suggestion = true;
                        applied_any = true;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::Befog),
                            Some(actor),
                            Some(ally),
                        );
                    }
                }
                if applied_any && self.enemy_as_kafka_reveal_countdown.is_none() {
                    self.enemy_as_kafka_reveal_countdown = Some(SummonTurn {
                        name: "as_kafka_reveal",
                        speed_micros: 100 * 1_000_000,
                        gauge_quanta: GAUGE_FULL,
                        can_advance: false,
                        advanced_to_front: false,
                    });
                }
                let _ = (turns, damage_ratio_bp);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
