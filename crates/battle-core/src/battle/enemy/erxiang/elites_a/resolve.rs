//! Erxiang elites (RockRebel, PalettePeacock, DawnRanger) skill resolution.

use crate::{
    DamageKind, Element, EventKind, StatusKind,
    battle::{
        Battle, Kit,
        combat_status::DebuffKind,
        enemy::{EnemyBuffKind, EnemyTurnFlow, OfficialEnemyKit},
        resolve::{DamageScale, Hit},
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::erxiang) fn resolve_erxiang_elites_a_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::RockRebelSweep { .. }
            | Skill::RockRebelCharge
            | Skill::RockRebelFinale { .. } => {
                self.resolve_erxiang_elites_a_skill_part1(actor, skill)
            }
            Skill::RockRebelHypeUp { .. } => {
                self.resolve_erxiang_elites_a_skill_part2(actor, kit, skill)
            }
            Skill::PeacockSweepColor { .. }
            | Skill::PeacockWaveColor { .. }
            | Skill::PeacockOverflowColor { .. }
            | Skill::SplitBlastFiveAttack { .. } => {
                self.resolve_erxiang_elites_a_skill_part3(actor, skill)
            }
            Skill::DawnRangerShield | Skill::DawnRangerRetreat { .. } => {
                self.resolve_erxiang_elites_a_skill_part4(actor, skill)
            }
        }
    }

    fn resolve_erxiang_elites_a_skill_part1(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::RockRebelSweep {
                from_right,
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.resolve_rock_rebel_sweep(
                    actor,
                    from_right,
                    element,
                    multiplier_bp,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            Skill::RockRebelCharge => {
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
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::RockRebelFinale {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let was_charging =
                    std::mem::replace(&mut self.units[actor].enemy_state.enhanced_state, false);
                self.units[actor].enemy_state.extra_action_enabled = true;
                if was_charging {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_elites_a_skill_part2(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::RockRebelHypeUp {
                speed_ratio_bp,
                speed_turns,
                friendly_fire_max_hp_bp,
                friendly_fire_toughness,
                stun_chance_bp,
                stun_max_targets,
                stun_turns,
                punchline_gain,
            } => {
                self.notify_active_ability(actor);
                let elation = std::mem::replace(&mut self.units[actor].enemy_state.aux_flag, false);
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                    .collect();
                if elation {
                    for &mate in &teammates {
                        if self.units[mate].hp == 0 {
                            continue;
                        }
                        self.begin_attack();
                        self.emit(EventKind::EnemyAttack, Some(actor), Some(mate));
                        self.enemy_action = Some(actor);
                        self.strike(
                            actor,
                            mate,
                            DamageKind::Direct,
                            Hit {
                                element: Element::Imaginary,
                                multiplier_bp: friendly_fire_max_hp_bp,
                                toughness: friendly_fire_toughness,
                                origin: None,
                                scale: DamageScale::MaxHp,
                            },
                        );
                        self.finish_enemy_action();
                    }
                    let mut eligible: Vec<_> = teammates
                        .into_iter()
                        .filter(|&unit| {
                            self.units[unit].hp > 0
                                && matches!(
                                    &self.plan.units[unit].kit,
                                    Kit::OfficialEnemy(other) if other.rank_tier <= 3
                                )
                        })
                        .collect();
                    // Fisher-Yates shuffle matching ParamEntityList.Shuffle
                    for idx in (1..eligible.len()).rev() {
                        let swap = self.rng.below((idx + 1) as u64) as usize;
                        eligible.swap(idx, swap);
                    }
                    let mut stunned = 0_usize;
                    for mate in eligible {
                        if stunned >= stun_max_targets {
                            break;
                        }
                        if self.roll_status(actor, mate, stun_chance_bp, true)
                            && self.apply_debuff(
                                actor,
                                mate,
                                DebuffKind::StrongReverberation,
                                0,
                                stun_turns,
                            )
                        {
                            self.units[mate].enemy_state.rock_rebel_dizzy_caster = Some(actor);
                            stunned += 1;
                        }
                    }
                    self.grant_punchline_from_enemy(actor, punchline_gain);
                } else {
                    for mate in teammates {
                        let expires_after_turn =
                            self.units[mate].normal_turns.saturating_add(speed_turns);
                        self.units[mate].enemy_state.dispellable_buffs.push(
                            EnemyBuffKind::RockRebelSpeed {
                                speed_ratio_bp,
                                expires_after_turn,
                            },
                        );
                        self.emit(
                            EventKind::StatusApplied(StatusKind::SpeedUp),
                            Some(actor),
                            Some(mate),
                        );
                    }
                    self.finish_enemy_action();
                }
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_elites_a_skill_part3(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::PeacockSweepColor {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    if let Some(pigment) = self.units[actor].enemy_state.peacock_pigments.pop() {
                        self.resolve_peacock_color_followup(actor, &[target], pigment);
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::PeacockWaveColor {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    if let Some(pigment) = self.units[actor].enemy_state.peacock_pigments.pop() {
                        self.resolve_peacock_color_followup(actor, &target_ids, pigment);
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::PeacockOverflowColor {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    while let Some(pigment) = self.units[actor].enemy_state.peacock_pigments.pop() {
                        self.resolve_peacock_color_followup(actor, &target_ids, pigment);
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::SplitBlastFiveAttack {
                element,
                splits_bp,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
            } => {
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
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_elites_a_skill_part4(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::DawnRangerShield => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.toughness_locked = true;
                state.control_immune = true;
                state.extra_action_enabled = false;
                state.aux_counter = 0;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::DawnRangerRetreat {
                own_element,
                vuln_bp,
                res_down_bp,
                turns,
            } => {
                self.notify_active_ability(actor);
                let normal_turns = self.units[actor].normal_turns;
                let expires_after_turn = normal_turns.saturating_add(turns);
                let was_shielded = {
                    let state = &mut self.units[actor].enemy_state;
                    let had = std::mem::replace(&mut state.enhanced_state, false);
                    state.toughness_locked = false;
                    state.control_immune = false;
                    state.extra_action_enabled = true;
                    state.aux_counter = 0;
                    state.temp_vulnerability_bp = vuln_bp;
                    state.temp_vulnerability_expires_after_turn = expires_after_turn;
                    state.temp_element_res_delta_bp = [0; Element::COUNT];
                    state.temp_element_res_delta_bp[own_element.index()] = -res_down_bp;
                    state.temp_element_res_expires_after_turn = expires_after_turn;
                    had
                };
                if was_shielded {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::Vulnerability),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
