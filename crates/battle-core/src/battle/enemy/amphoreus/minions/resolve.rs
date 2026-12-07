//! Amphoreus minions skill resolution.

use crate::{
    DamageKind, EventKind, StatusKind,
    battle::{
        Battle,
        combat_status::DebuffKind,
        enemy::{EnemyBuffKind, EnemyOnHit, EnemyTurnFlow, OfficialEnemyKit},
        resolve::{DamageScale, Hit},
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::amphoreus) fn resolve_minions_skill(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::GoldenBloodPheasantPeck { .. } => self.resolve_minions_skill_part1(actor, skill),
            Skill::GoldenBloodPheasantResonance
            | Skill::SharedSplitAllAttack { .. }
            | Skill::EnterStealth { .. }
            | Skill::SingleAttackClearStealth { .. } => {
                self.resolve_minions_skill_part2(actor, skill)
            }
            Skill::MirageChildBite { .. } | Skill::MirageChildCharge => {
                self.resolve_minions_skill_part3(actor, skill)
            }
            Skill::StrongmanCharge { .. } | Skill::ScholarPreach { .. } => {
                self.resolve_minions_skill_part4(actor, skill)
            }
            Skill::ShooterVolley { .. } => self.resolve_minions_skill_part5(actor, skill),
            Skill::ChoirHymn { .. } | Skill::HarpyFastAction => {
                self.resolve_minions_skill_part6(actor, skill)
            }
        }
    }

    fn resolve_minions_skill_part1(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::GoldenBloodPheasantPeck {
                element,
                main_multiplier_bp,
                main_sp_hit_milli,
                assist_multiplier_bp,
                assist_sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let assist_count = self
                        .enemies()
                        .filter(|&unit| {
                            unit != actor
                                && self.units[unit].hp > 0
                                && self.is_official_enemy_id(unit, "4062010")
                                && self.units[unit].enemy_state.enhanced_state
                                && self.units[unit].toughness > 0
                                && !self.is_crowd_controlled(unit)
                        })
                        .count()
                        .min(4);
                    let was_shielded = self.shield_amount(target) > 0;
                    if let Some(rules) = self.mechanics(target) {
                        rules.on_enemy_targeted(self, target);
                    }
                    self.notify_active_ability(actor);
                    self.begin_attack();
                    self.emit(EventKind::EnemyAttack, Some(actor), Some(target));
                    self.enemy_action = Some(actor);
                    for owner in self.allies() {
                        if self.units[owner].hp > 0
                            && let Some(mechanics) = self.mechanics(owner)
                        {
                            mechanics.before_enemy_attack_seen(self, owner, target);
                        }
                    }
                    let mut total_sp_milli = 0_u32;
                    if self.units[target].hp > 0 {
                        self.strike(
                            actor,
                            target,
                            DamageKind::Direct,
                            Hit {
                                element,
                                multiplier_bp: main_multiplier_bp,
                                toughness: 0,
                                origin: None,
                                scale: DamageScale::Attack,
                            },
                        );
                        total_sp_milli = total_sp_milli.saturating_add(main_sp_hit_milli);
                    }
                    for _ in 0..assist_count {
                        if self.units[target].hp == 0 {
                            break;
                        }
                        self.strike(
                            actor,
                            target,
                            DamageKind::Direct,
                            Hit {
                                element,
                                multiplier_bp: assist_multiplier_bp,
                                toughness: 0,
                                origin: None,
                                scale: DamageScale::Attack,
                            },
                        );
                        total_sp_milli = total_sp_milli.saturating_add(assist_sp_hit_milli);
                    }
                    self.on_ally_attacked_by_enemy(target);
                    self.apply_enemy_post_hit_effects(actor, target, None);
                    self.finish_enemy_action();
                    self.on_enemy_attack_completed(actor);
                    let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
                    if self.units[energy_recipient].hp > 0 && total_sp_milli > 0 {
                        self.gain_energy(actor, energy_recipient, total_sp_milli);
                    }
                    if self.units[target].hp > 0
                        && let Some(mechanics) = self.mechanics(target)
                    {
                        mechanics.after_enemy_attack(self, target);
                    }
                    for owner in self.allies() {
                        if self.units[owner].hp > 0
                            && let Some(mechanics) = self.mechanics(owner)
                        {
                            mechanics.after_enemy_attack_seen(
                                self,
                                owner,
                                actor,
                                target,
                                was_shielded,
                            );
                        }
                    }
                    self.resolve_follow_ups();
                    self.notify_enemies_enemy_attacked();
                    self.trigger_supporting_fire(actor, target);
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_minions_skill_part2(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::GoldenBloodPheasantResonance => {
                self.notify_active_ability(actor);
                let targets: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.is_official_enemy_id(unit, "4062010")
                            && !self.units[unit].enemy_state.enhanced_state
                            && self.units[unit].toughness > 0
                            && !self.is_crowd_controlled(unit)
                    })
                    .collect();
                for unit in targets {
                    self.units[unit].enemy_state.enhanced_state = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(unit),
                    );
                }
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::SharedSplitAllAttack {
                element,
                total_multiplier_bp,
                sp_hit_milli,
                reset_revenge,
            } => {
                if reset_revenge {
                    self.reset_all_black_tide_revenge_flags();
                }
                let living: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = living.first() {
                    let per_target_bp = total_multiplier_bp / (living.len() as u32);
                    let targets: Vec<_> = living
                        .into_iter()
                        .map(|unit| (unit, per_target_bp, sp_hit_milli))
                        .collect();
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                EnemyTurnFlow::Continue
            }
            Skill::EnterStealth { vulnerability_bp } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.stealth = true;
                state.stealth_break_vuln_pending_clear = false;
                state.incoming_vulnerability_bp = vulnerability_bp;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.emit(
                    EventKind::StatusApplied(StatusKind::Vulnerability),
                    Some(actor),
                    Some(actor),
                );
                self.check_clear_stealth_if_all_stealthed();
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::SingleAttackClearStealth {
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
                }
                self.clear_enemy_stealth(actor, false);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_minions_skill_part3(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::MirageChildBite {
                element,
                base_multiplier_bp,
                bonus_multiplier_bp,
                sp_hit_milli,
            } => {
                let command_target = self.mirage_command_target();
                let command_active = command_target.is_some()
                    || self.enemies().any(|unit| {
                        self.units[unit].hp > 0
                            && self.is_official_enemy_id(unit, "4052020")
                            && self.units[unit].enemy_state.enhanced_state
                    });
                if let Some(target) =
                    command_target.or_else(|| self.select_official_enemy_target(actor))
                {
                    self.resolve_mirage_child_bite(
                        actor,
                        target,
                        element,
                        base_multiplier_bp,
                        bonus_multiplier_bp,
                        sp_hit_milli,
                        command_active,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::MirageChildCharge => {
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let state = &mut self.units[actor].enemy_state;
                    state.enhanced_state = true;
                    state.action_suspended = true;
                    state.locked_target = Some(target);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(actor),
                        Some(target),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_minions_skill_part4(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::StrongmanCharge {
                element,
                multiplier_bp,
                sp_hit_milli,
                unstable_chance_bp,
                unstable_turns,
                shake_delay_bp,
            } => {
                let has_armor = self.units[actor].enemy_state.has_war_armor();
                let on_hit = has_armor.then_some(EnemyOnHit::Reverberation {
                    base_chance_bp: unstable_chance_bp,
                    turns: unstable_turns,
                    shake_delay_bp,
                });
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                if !has_armor
                    && self.units[actor].hp > 0
                    && !self.has_reverberation_or_strong(actor)
                {
                    self.apply_debuff(
                        actor,
                        actor,
                        DebuffKind::Reverberation,
                        u32::from(shake_delay_bp),
                        unstable_turns,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::ScholarPreach {
                speed_ratio_bp,
                damage_bonus_bp,
            } => {
                self.notify_active_ability(actor);
                let candidates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && !self.units[unit].enemy_state.has_scholar_preach()
                    })
                    .collect();
                if !candidates.is_empty() {
                    let chosen = candidates[self.rng.below(candidates.len() as u64) as usize];
                    self.units[actor].enemy_state.enhanced_state = true;
                    self.units[chosen].enemy_state.dispellable_buffs.push(
                        EnemyBuffKind::ScholarPreach {
                            source: actor,
                            speed_ratio_bp,
                            damage_bonus_bp,
                        },
                    );
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(chosen),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_minions_skill_part5(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::ShooterVolley {
                element,
                hit_multiplier_bp,
                repeat_bonus_multiplier_bp,
                shielded_shots,
                sp_hit_milli,
            } => {
                if !self.units[actor].enemy_state.has_war_armor() {
                    if let Some(target) = self.select_official_enemy_target(actor) {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            element,
                            hit_multiplier_bp,
                            sp_hit_milli,
                            None,
                        );
                    }
                } else {
                    let mut marked = Vec::new();
                    let shots = shielded_shots.max(1);
                    for _ in 0..shots {
                        if self.units[actor].hp == 0 {
                            break;
                        }
                        let right_to_left_unmarked = self
                            .party_units()
                            .filter(|&unit| self.can_enemy_target(unit) && !marked.contains(&unit))
                            .last();
                        if let Some(target) = right_to_left_unmarked {
                            marked.push(target);
                            self.resolve_official_enemy_single_hit(
                                actor,
                                target,
                                element,
                                hit_multiplier_bp,
                                sp_hit_milli,
                                None,
                            );
                        } else {
                            let living: Vec<_> = self
                                .party_units()
                                .filter(|&unit| self.can_enemy_target(unit))
                                .collect();
                            if living.is_empty() {
                                break;
                            }
                            let target = living[self.rng.below(living.len() as u64) as usize];
                            let half_sp = sp_hit_milli / 2;
                            self.resolve_official_enemy_single_hit(
                                actor,
                                target,
                                element,
                                hit_multiplier_bp,
                                half_sp,
                                None,
                            );
                            if self.units[actor].hp > 0 && self.units[target].hp > 0 {
                                self.resolve_official_enemy_single_hit(
                                    actor,
                                    target,
                                    element,
                                    repeat_bonus_multiplier_bp,
                                    0,
                                    None,
                                );
                            }
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_minions_skill_part6(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::ChoirHymn { .. } => {
                self.notify_active_ability(actor);
                if self.units[actor].enemy_state.has_war_armor() {
                    self.units[actor].enemy_state.war_armor_halo_active = true;
                    self.refresh_war_armor_halos(true);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::HarpyFastAction => {
                self.notify_active_ability(actor);
                let candidates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && !self.units[unit].enemy_state.has_fast_action()
                    })
                    .collect();
                if !candidates.is_empty() {
                    let chosen = candidates[self.rng.below(candidates.len() as u64) as usize];
                    self.units[chosen]
                        .enemy_state
                        .dispellable_buffs
                        .push(EnemyBuffKind::FastAction);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(chosen),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
