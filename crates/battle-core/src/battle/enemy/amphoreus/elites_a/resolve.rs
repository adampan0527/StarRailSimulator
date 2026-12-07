//! Amphoreus elites (Black Tide & Tempest) skill resolution.

use crate::{
    EventKind, StatusKind,
    battle::{
        Battle, SummonTurn,
        combat_status::DebuffKind,
        enemy::{EnemyPassiveKind, EnemyTurnFlow, OfficialEnemyKit},
        support::percentage_of,
    },
    fixture::GAUGE_FULL,
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::amphoreus) fn resolve_elites_a_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::SingleAttackWithCorrosion { .. } | Skill::BounceAttackWithCorrosion { .. } => {
                self.resolve_elites_a_skill_part1(actor, kit, skill)
            }
            Skill::DevourerAbsorbCorrosion { .. } | Skill::DevourerCharge => {
                self.resolve_elites_a_skill_part2(actor, skill)
            }
            Skill::DevourerSurge { .. } | Skill::DevourerSelfDefDown { .. } => {
                self.resolve_elites_a_skill_part3(actor, kit, skill)
            }
            Skill::SplitBlastWithCorrosion { .. } | Skill::ClaymoreDeadLock { .. } => {
                self.resolve_elites_a_skill_part4(actor, kit, skill)
            }
            Skill::ClaymoreDuelStrike { .. }
            | Skill::ClaymoreFinisher { .. }
            | Skill::AllAttackWithCorrosion { .. } => {
                self.resolve_elites_a_skill_part5(actor, kit, skill)
            }
            Skill::GriffinSummonShadows { .. } | Skill::GriffinEclipseCharge => {
                self.resolve_elites_a_skill_part6(actor, skill)
            }
            Skill::GriffinHeatDeath { .. }
            | Skill::UnicornGestation { .. }
            | Skill::UnicornParturition { .. } => self.resolve_elites_a_skill_part7(actor, skill),
            Skill::MantaDefResDownAll { .. } | Skill::MantaSeaGift { .. } => {
                self.resolve_elites_a_skill_part8(actor, skill)
            }
            Skill::MantaWaveEmbrace { .. } => self.resolve_elites_a_skill_part9(actor, skill),
        }
    }

    fn resolve_elites_a_skill_part1(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::SingleAttackWithCorrosion {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let hp_before = vec![(target, self.units[target].hp)];
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    self.apply_black_tide_corrosion(actor, kit, &hp_before);
                }
                EnemyTurnFlow::Continue
            }
            Skill::BounceAttackWithCorrosion {
                element,
                hit_multiplier_bp,
                total_hits,
                sp_hit_milli,
            } => {
                if let Some(first_target) = self.select_official_enemy_target(actor) {
                    let mut last_hit: Option<usize> = None;
                    for hit_idx in 0..total_hits {
                        let target = if hit_idx == 0 {
                            if self.can_enemy_target(first_target) {
                                Some(first_target)
                            } else {
                                self.select_official_enemy_target(actor)
                            }
                        } else {
                            let preferred: Vec<_> = self
                                .party_units()
                                .filter(|&unit| {
                                    self.can_enemy_target(unit) && Some(unit) != last_hit
                                })
                                .collect();
                            let pool = if !preferred.is_empty() {
                                preferred
                            } else {
                                self.party_units()
                                    .filter(|&unit| self.can_enemy_target(unit))
                                    .collect()
                            };
                            if pool.is_empty() {
                                None
                            } else {
                                Some(pool[self.rng.below(pool.len() as u64) as usize])
                            }
                        };
                        let Some(target) = target else {
                            break;
                        };
                        last_hit = Some(target);
                        let hp_before = vec![(target, self.units[target].hp)];
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            element,
                            hit_multiplier_bp,
                            sp_hit_milli,
                            None,
                        );
                        self.apply_black_tide_corrosion(actor, kit, &hp_before);
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_a_skill_part2(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::DevourerAbsorbCorrosion { charge_max } => {
                self.notify_active_ability(actor);
                let corroded: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.units[unit].hp > 0 && self.units[unit].corrosion_rally_bp > 0
                    })
                    .collect();
                for target in &corroded {
                    self.units[*target].corrosion_rally_bp = 0;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::Vulnerability),
                        Some(actor),
                        Some(*target),
                    );
                }
                let gained = u8::try_from(corroded.len()).unwrap_or(u8::MAX);
                let state = &mut self.units[actor].enemy_state;
                state.aux_counter = state.aux_counter.saturating_add(gained).min(charge_max);
                if state.aux_counter >= charge_max && !state.enhanced_state {
                    state.enhanced_state = true;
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
            Skill::DevourerCharge => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.aux_flag = true;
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
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_a_skill_part3(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::DevourerSurge {
                element,
                multiplier_bp,
                sp_hit_milli,
                hp_loss_ratio_bp,
            } => {
                self.units[actor].enemy_state.aux_flag = false;
                let ao_targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = ao_targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &ao_targets,
                        element,
                        None,
                    );
                }
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for target in targets {
                    let max_hp = self.effective_max_hp(target);
                    if max_hp == 0 {
                        continue;
                    }
                    let hp_before = self.units[target].hp;
                    let loss = percentage_of(max_hp, hp_loss_ratio_bp);
                    let new_hp = hp_before.saturating_sub(loss).max(1);
                    let actual_loss = hp_before.saturating_sub(new_hp);
                    if self.units[target].corrosion_rally_bp == 0
                        && let EnemyPassiveKind::BlackTideCorrosion {
                            heal_per_target_bp,
                            strongth_damage_bonus_bp,
                            ..
                        } = kit.passive
                    {
                        let before_bp =
                            u32::try_from(u64::from(hp_before) * 10_000 / u64::from(max_hp))
                                .unwrap_or(10_000);
                        let state = &mut self.units[target];
                        state.corrosion_rally_bp = before_bp.min(10_000);
                        state.corrosion_heal_per_target_bp = heal_per_target_bp;
                        state.corrosion_strongth_bonus_bp = strongth_damage_bonus_bp;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::Vulnerability),
                            Some(actor),
                            Some(target),
                        );
                    }
                    if actual_loss > 0 {
                        self.units[target].hp = new_hp;
                        self.record_team_hp_loss(target, actual_loss, None);
                    }
                }
                let state = &mut self.units[actor].enemy_state;
                let was_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.aux_counter = 0;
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
            Skill::DevourerSelfDefDown { def_down_bp, turns } => {
                self.notify_active_ability(actor);
                self.apply_debuff(actor, actor, DebuffKind::DefenseDown, def_down_bp, turns);
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_a_skill_part4(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::SplitBlastWithCorrosion {
                element,
                hit_ratios_bp,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
            } => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        sp_hit_milli,
                    );
                    let hp_before: Vec<_> = targets
                        .iter()
                        .map(|&(unit, _, _)| (unit, self.units[unit].hp))
                        .collect();
                    self.resolve_official_enemy_split_blast(
                        actor,
                        primary,
                        &targets,
                        element,
                        &hit_ratios_bp,
                    );
                    self.apply_black_tide_corrosion(actor, kit, &hp_before);
                }
                EnemyTurnFlow::Continue
            }
            Skill::ClaymoreDeadLock {
                hp_ratio_bp,
                dr_bp,
                self_speed_bp,
                target_speed_bp,
                powerup_bp,
                win_bonus_bp,
            } => {
                self.notify_active_ability(actor);
                let mut candidates: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if !candidates.is_empty() {
                    // Shuffle then pick highest buff count (Monster_W4_Claymore_01_Skill02_Target)
                    for i in (1..candidates.len()).rev() {
                        let j = self.rng.below((i + 1) as u64) as usize;
                        candidates.swap(i, j);
                    }
                    let chosen = *candidates
                        .iter()
                        .max_by_key(|&&unit| self.count_ally_buffs(unit))
                        .expect("non-empty candidates");
                    let threshold = percentage_of(self.effective_max_hp(actor), hp_ratio_bp).max(1);
                    let enemy_state = &mut self.units[actor].enemy_state;
                    enemy_state.deadlock_target = Some(chosen);
                    enemy_state.deadlock_hp_remaining = threshold;
                    enemy_state.deadlock_dr_bp = dr_bp;
                    enemy_state.deadlock_powerup_bp = powerup_bp;
                    enemy_state.deadlock_win_bonus_bp = win_bonus_bp;
                    enemy_state.speed_ratio_bonus_bp = enemy_state
                        .speed_ratio_bonus_bp
                        .saturating_add(self_speed_bp);
                    enemy_state.enhanced_state = true;
                    let ally_state = &mut self.units[chosen];
                    ally_state.deadlock_owner = Some(actor);
                    ally_state.deadlock_speed_bp = target_speed_bp;
                    ally_state.deadlock_powerup_stacks = 0;
                    ally_state.deadlock_powerup_bp = powerup_bp;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(actor),
                        Some(chosen),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::GrantExtra(1)
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_a_skill_part5(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::ClaymoreDuelStrike {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let target = self.units[actor]
                    .enemy_state
                    .deadlock_target
                    .filter(|&unit| self.can_enemy_target(unit))
                    .or_else(|| self.select_official_enemy_target(actor));
                if let Some(target) = target {
                    let hp_before = vec![(target, self.units[target].hp)];
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    self.apply_black_tide_corrosion(actor, kit, &hp_before);
                }
                EnemyTurnFlow::Continue
            }
            Skill::ClaymoreFinisher {
                element,
                multiplier_bp,
                hit_splits_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    let hp_before: Vec<_> = targets
                        .iter()
                        .map(|&unit| (unit, self.units[unit].hp))
                        .collect();
                    let hit_count = u8::try_from(hit_splits_bp.len()).unwrap_or(1);
                    let per_hit = hit_splits_bp.first().copied().unwrap_or(10_000);
                    let final_hit = hit_splits_bp.last().copied().unwrap_or(10_000);
                    self.resolve_official_enemy_split_all(
                        actor,
                        primary,
                        &targets,
                        element,
                        hit_count,
                        per_hit,
                        final_hit,
                        multiplier_bp,
                        sp_hit_milli,
                        false,
                    );
                    self.apply_black_tide_corrosion(actor, kit, &hp_before);
                }
                self.finish_claymore_deadlock(actor, false);
                EnemyTurnFlow::Continue
            }
            Skill::AllAttackWithCorrosion {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let hp_before: Vec<_> = targets
                        .iter()
                        .map(|&(unit, _, _)| (unit, self.units[unit].hp))
                        .collect();
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    self.apply_black_tide_corrosion(actor, kit, &hp_before);
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_a_skill_part6(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::GriffinSummonShadows {
                count,
                hp_ratio_bp,
                atk_ratio_bp,
                death_hp_loss_bp,
            } => {
                self.notify_active_ability(actor);
                let living = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                let to_spawn = usize::from(count).min(5_usize.saturating_sub(living));
                let owner_root = self.units[actor].enemy_state.summon_owner.unwrap_or(actor);
                let owner_prefix = format!("{}:summon:", self.plan.units[owner_root].id);
                let candidates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].enemy_state.dormant_summon
                            && self.units[unit].hp == 0
                            && self.plan.units[unit].id.starts_with(&owner_prefix)
                    })
                    .take(to_spawn)
                    .collect();
                for slot in candidates {
                    self.activate_dormant_summon(actor, slot, false, None);
                    let scaled_hp =
                        percentage_of(self.plan.units[slot].stats.hp, hp_ratio_bp).max(1);
                    let state = &mut self.units[slot];
                    state.hp = scaled_hp;
                    state.enemy_state.shadow_archer = true;
                    state.enemy_state.action_suspended = true;
                    state.enemy_state.max_hp_scale_bp = hp_ratio_bp;
                    state.enemy_state.attack_scale_bp = atk_ratio_bp;
                    state.enemy_state.shadow_death_hp_loss_bp = death_hp_loss_bp;
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::GriffinEclipseCharge => {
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
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_a_skill_part7(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::GriffinHeatDeath {
                element,
                multiplier_bp,
                hit_splits_bp,
                sp_hit_milli,
                rally_detonate_ratio_bp,
            } => {
                let was_enhanced = self.units[actor].enemy_state.enhanced_state;
                self.units[actor].enemy_state.enhanced_state = false;
                if was_enhanced {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.resolve_griffin_heat_death(
                    actor,
                    element,
                    multiplier_bp,
                    hit_splits_bp,
                    sp_hit_milli,
                    rally_detonate_ratio_bp,
                );
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.units[unit].hp > 0 && self.units[unit].corrosion_rally_bp > 0
                    })
                    .collect();
                for target in targets {
                    self.units[target].corrosion_rally_bp = 0;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::Vulnerability),
                        Some(actor),
                        Some(target),
                    );
                }
                self.units[actor].enemy_state.extra_action_enabled = true;
                EnemyTurnFlow::Continue
            }
            Skill::UnicornGestation {
                summon_count,
                dr_bp,
            } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.unicorn_summon_count = summon_count;
                state.enhanced_state = true;
                state.incoming_direct_reduction_bp = dr_bp;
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
            Skill::UnicornParturition {
                summon_per_cast,
                weak_hp_ratio_bp,
                weak_def_down_bp,
                weak_delay_bp,
                self_hp_loss_bp,
            } => {
                self.notify_active_ability(actor);
                self.unicorn_summon_weakened(
                    actor,
                    summon_per_cast,
                    weak_hp_ratio_bp,
                    weak_def_down_bp,
                    weak_delay_bp,
                    self_hp_loss_bp,
                );
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_a_skill_part8(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::MantaDefResDownAll {
                element,
                multiplier_bp,
                sp_hit_milli,
                chance_bp,
                def_down_bp,
                all_res_down_bp,
                turns,
            } => {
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
                        &[10_000],
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    for target in targets {
                        if self.units[target].hp > 0 && self.roll_effect(actor, target, chance_bp) {
                            self.apply_debuff(
                                actor,
                                target,
                                DebuffKind::DefenseDown,
                                def_down_bp,
                                turns,
                            );
                            self.apply_debuff(
                                actor,
                                target,
                                DebuffKind::AllResistanceDown,
                                all_res_down_bp,
                                turns,
                            );
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::MantaSeaGift {
                threshold_reduction,
                transfer_ratio_bp,
                virus_turns,
                virus_trigger_ratio_bp,
            } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.extra_action_enabled = false;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                if self.enemy_manta_countdown.is_none() {
                    let speed_micros = self.speed_micros(actor).max(1);
                    self.enemy_manta_countdown = Some(SummonTurn {
                        name: "manta_sea_gift",
                        speed_micros,
                        gauge_quanta: GAUGE_FULL,
                        advanced_to_front: false,
                        can_advance: false,
                    });
                    self.manta_passive_up_threshold_reduction = threshold_reduction;
                    self.manta_passive_up_transfer_bp = transfer_ratio_bp;
                    self.manta_passive_up_virus_turns = virus_turns;
                    self.manta_passive_up_virus_trigger_bp = virus_trigger_ratio_bp;
                }
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_elites_a_skill_part9(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::MantaWaveEmbrace {
                element,
                multiplier_bp,
                sp_hit_milli,
                transfer_ratio_bp,
                virus_turns,
                virus_trigger_ratio_bp,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    self.active_manta_virus_transfer =
                        Some((transfer_ratio_bp, virus_turns, virus_trigger_ratio_bp));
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
                    self.active_manta_virus_transfer = None;
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
