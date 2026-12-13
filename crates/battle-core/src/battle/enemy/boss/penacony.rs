//! Penacony, Kafka, True Sting, SAM, and Sunday boss mechanic helpers.

use crate::Action;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EnemyOnHit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn cleanup_aventurine_gamble_artifacts(&mut self, aventurine: usize) {
        let dice: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(aventurine)
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(other) if other.passive == EnemyPassiveKind::AventurineDice
                    )
            })
            .collect();
        for die in dice {
            self.units[die].hp = 0;
            self.units[die].departed = true;
        }
        let no_gamblers = std::mem::take(
            &mut self.units[aventurine]
                .enemy_state
                .aventurine_no_gambling_allies,
        );
        for ally in no_gamblers {
            self.remove_debuff(aventurine, ally, DebuffKind::StrongReverberation);
        }
        let state = &mut self.units[aventurine].enemy_state;
        let was_active = state.aventurine_gamble_active;
        state.aventurine_gamble_active = false;
        state.aventurine_gamble_phase2 = false;
        state.action_suspended = false;
        state.aventurine_boss_score = 0;
        state.aventurine_gamble_scores.clear();
        state.aventurine_gamble_losers.clear();
        if was_active && self.units[aventurine].hp > 0 {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(aventurine),
                Some(aventurine),
            );
        }
    }

    pub(in crate::battle) fn resolve_aventurine_gamble(&mut self, aventurine: usize) {
        let spec = match &self.plan.units[aventurine].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AventurineBoss {
                    win_dmg_up_bp,
                    win_turns,
                    lose_vuln_bp,
                    lose_turns,
                    skill06_multiplier_bp,
                    skill06_sp_milli,
                    skill06_imprison_chance_bp,
                    skill06_imprison_delay_bp,
                } => Some((
                    win_dmg_up_bp,
                    win_turns,
                    lose_vuln_bp,
                    lose_turns,
                    skill06_multiplier_bp,
                    skill06_sp_milli,
                    skill06_imprison_chance_bp,
                    skill06_imprison_delay_bp,
                )),
                _ => None,
            },
            _ => None,
        };
        let Some((
            win_dmg_up_bp,
            win_turns,
            lose_vuln_bp,
            lose_turns,
            skill06_multiplier_bp,
            skill06_sp_milli,
            skill06_imprison_chance_bp,
            skill06_imprison_delay_bp,
        )) = spec
        else {
            return;
        };
        let is_phase2 = self.units[aventurine].enemy_state.aventurine_gamble_phase2;
        let boss_score = self.units[aventurine].enemy_state.aventurine_boss_score;
        let scores =
            std::mem::take(&mut self.units[aventurine].enemy_state.aventurine_gamble_scores);
        self.cleanup_aventurine_gamble_artifacts(aventurine);

        let mut losers = Vec::new();
        for (ally, score) in scores {
            if self.units[ally].hp == 0 {
                continue;
            }
            if score > boss_score {
                // Win: activate Ultimate (fill Energy to 100%) + 【鸿运当头】 (+50% DMG dealt, 2t).
                let cap = self.plan.units[ally].kit.max_energy_milli();
                if cap > 0 {
                    self.set_energy(aventurine, ally, cap);
                }
                let expires = self.units[ally].normal_turns.saturating_add(win_turns);
                let ally_state = &mut self.units[ally].enemy_state;
                ally_state.temp_damage_stacks = 1;
                ally_state.temp_damage_per_stack_bp = win_dmg_up_bp;
                ally_state.temp_damage_expires_after_turn = expires;
            } else if score < boss_score {
                // Lose: 【时运不济】 (+20% DMG taken, 2t) + punishment attack.
                self.apply_debuff(
                    aventurine,
                    ally,
                    DebuffKind::Vulnerability,
                    lose_vuln_bp,
                    lose_turns,
                );
                losers.push(ally);
            }
        }
        if is_phase2 {
            self.units[aventurine].enemy_state.aventurine_gamble_losers = losers;
        } else {
            // Phase 1: immediate insert Skill06 败者退席 against the losing ally.
            for loser in losers {
                if self.can_enemy_target(loser) && self.units[aventurine].hp > 0 {
                    self.resolve_official_enemy_single_hit(
                        aventurine,
                        loser,
                        Element::Imaginary,
                        skill06_multiplier_bp,
                        skill06_sp_milli,
                        Some(EnemyOnHit::Imprisonment {
                            base_chance_bp: skill06_imprison_chance_bp,
                            delay_bp: skill06_imprison_delay_bp,
                            slow_bp: 1_000,
                        }),
                    );
                }
            }
        }
    }

    pub(in crate::battle) fn is_ally_in_morbid_dream(&self, ally: usize) -> bool {
        self.units[ally].departed
            && self.enemies().any(|enemy| {
                self.units[enemy].hp > 0
                    && self.units[enemy].enemy_state.death_tomb_captive == Some(ally)
            })
    }

    pub(in crate::battle) fn on_death_meme_ally_action(&mut self, ally: usize, action: Action) {
        if !matches!(
            action,
            Action::Basic
                | Action::Skill
                | Action::EnhancedSkill
                | Action::Ultimate
                | Action::EnhancedUltimate
        ) {
            return;
        }
        let bosses: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit)
                            if matches!(kit.passive, EnemyPassiveKind::DeathMemeBoss { .. })
                    )
            })
            .collect();
        for boss in bosses {
            let threshold = match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::DeathMemeBoss {
                        sunset_threshold, ..
                    } => sunset_threshold,
                    _ => continue,
                },
                _ => continue,
            };
            if self.units[boss].enemy_state.death_sunset_active {
                self.units[boss].enemy_state.death_sunset_stacks = self.units[boss]
                    .enemy_state
                    .death_sunset_stacks
                    .saturating_add(1);
                if self.units[boss].enemy_state.death_sunset_stacks >= threshold {
                    self.units[boss].enemy_state.death_sunset_active = false;
                    self.units[boss].enemy_state.death_sunset_stacks = 0;
                    self.inflict_morbid_dream(boss, ally);
                }
            } else if self.units[boss].enemy_state.death_nightfall_active
                && self.can_enemy_target(ally)
            {
                let locked = &mut self.units[boss].enemy_state.death_nightfall_locked;
                if !locked.contains(&Some(ally)) {
                    if locked[0].is_none() {
                        locked[0] = Some(ally);
                    } else if locked[1].is_none() {
                        locked[1] = Some(ally);
                    }
                }
            }
        }
    }

    pub(in crate::battle) fn inflict_morbid_dream(&mut self, boss: usize, victim: usize) {
        if victim >= self.plan.ally_count || !self.can_enemy_target(victim) {
            return;
        }
        let max_pips = 5_u8;
        self.units[victim].departed = true;
        self.emit(
            EventKind::StatusApplied(StatusKind::TargetLock),
            Some(boss),
            Some(victim),
        );
        let owner_root = self.units[boss].enemy_state.summon_owner.unwrap_or(boss);
        let owner_prefix = format!("{}:summon:", self.plan.units[owner_root].id);
        let tomb_slot = self.enemies().find(|&unit| {
            unit != boss
                && self.units[unit].enemy_state.dormant_summon
                && self.units[unit].hp == 0
                && self.plan.units[unit].id.starts_with(&owner_prefix)
                && self.is_official_enemy_id(unit, "3012030")
        });
        if let Some(tomb) = tomb_slot {
            self.activate_dormant_summon(boss, tomb, false, None);
            let state = &mut self.units[tomb].enemy_state;
            state.death_tomb_captive = Some(victim);
            state.death_tomb_pips = max_pips;
            state.death_tomb_attack_index_hit = 0;
        }
    }

    pub(in crate::battle) fn release_death_tomb_captive(&mut self, tomb: usize) {
        let Some(victim) = self.units[tomb].enemy_state.death_tomb_captive.take() else {
            return;
        };
        if victim >= self.plan.ally_count || self.units[victim].hp == 0 {
            return;
        }
        let (hp_ratio_bp, energy_milli) = match &self.plan.units[tomb].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::DeathTomb {
                    rescue_hp_ratio_bp,
                    rescue_energy_milli,
                    ..
                } => (rescue_hp_ratio_bp, rescue_energy_milli),
                _ => (5_000, 300_000),
            },
            _ => (5_000, 300_000),
        };
        self.units[victim].departed = false;
        self.emit(
            EventKind::StatusExpired(StatusKind::TargetLock),
            Some(tomb),
            Some(victim),
        );
        let heal = percentage_of(self.effective_max_hp(victim), hp_ratio_bp);
        if heal > 0 {
            self.restore_hp_unmodified(tomb, victim, heal);
        }
        if energy_milli > 0 {
            self.gain_energy(tomb, victim, energy_milli);
        }
    }

    pub(in crate::battle) fn active_sam_heal_reduction_bp(&self) -> u32 {
        self.enemies()
            .filter_map(|unit| {
                if self.units[unit].hp == 0 || !self.units[unit].enemy_state.enhanced_state {
                    return None;
                }
                match &self.plan.units[unit].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::SamSecondaryCombustion {
                            heal_reduction_bp, ..
                        } => Some(heal_reduction_bp),
                        _ => None,
                    },
                    _ => None,
                }
            })
            .max()
            .unwrap_or(0)
    }

    pub(in crate::battle) fn active_sam_burning_sp_bonus_fire_bp(&self) -> u32 {
        self.enemies()
            .filter_map(|unit| {
                if self.units[unit].hp == 0 || !self.units[unit].enemy_state.enhanced_state {
                    return None;
                }
                match &self.plan.units[unit].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::SamSecondaryCombustion {
                            burning_sp_bonus_fire_bp,
                            ..
                        } => Some(burning_sp_bonus_fire_bp),
                        _ => None,
                    },
                    _ => None,
                }
            })
            .max()
            .unwrap_or(0)
    }

    pub(in crate::battle) fn apply_sam_burning_sp_hp_cost(&mut self, ally: usize, spent_sp: u8) {
        if spent_sp == 0 || self.units[ally].hp == 0 {
            return;
        }
        let sam_entry = self.enemies().find_map(|unit| {
            if self.units[unit].hp == 0 || !self.units[unit].enemy_state.enhanced_state {
                return None;
            }
            match &self.plan.units[unit].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::SamSecondaryCombustion {
                        burning_sp_hp_floor_bp,
                        burning_sp_hp_cost_atk_bp,
                        ..
                    } => Some((unit, burning_sp_hp_floor_bp, burning_sp_hp_cost_atk_bp)),
                    _ => None,
                },
                _ => None,
            }
        });
        let Some((sam, floor_bp, cost_atk_bp)) = sam_entry else {
            return;
        };
        let sam_atk = self.effective_attack(sam);
        let cost = percentage_of(sam_atk, cost_atk_bp).saturating_mul(u32::from(spent_sp));
        if cost == 0 {
            return;
        }
        let max_hp = self.effective_max_hp(ally).max(1);
        let floor_hp = percentage_of(max_hp, floor_bp).max(1);
        self.spend_ally_hp(sam, ally, cost, floor_hp);
    }

    pub(in crate::battle) fn apply_sam_self_hp_cost(&mut self, sam: usize, self_hp_cost_bp: u32) {
        if self.units[sam].hp <= 1 || self_hp_cost_bp == 0 {
            return;
        }
        let cost = percentage_of(self.effective_max_hp(sam), self_hp_cost_bp);
        let before = self.units[sam].hp;
        let loss = cost.min(before - 1);
        if loss > 0 {
            self.units[sam].hp = before - loss;
            self.emit(EventKind::HpSpent { amount: loss }, Some(sam), Some(sam));
        }
    }

    pub(in crate::battle) fn exit_sam_secondary_combustion(
        &mut self,
        sam: usize,
        trigger: usize,
        apply_exit_toughness: bool,
    ) {
        let (exit_toughness_damage, exit_vuln_bp) = match &self.plan.units[sam].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SamSecondaryCombustion {
                    exit_toughness_damage,
                    exit_vuln_bp,
                    ..
                } => (exit_toughness_damage, exit_vuln_bp),
                _ => return,
            },
            _ => return,
        };
        {
            let state = &mut self.units[sam].enemy_state;
            state.enhanced_state = false;
            state.extra_action_enabled = false;
            state.speed_ratio_bonus_bp = 0;
            state.enhanced_damage_bonus_bp = 0;
            state.sam_molten_energy = 0;
            state.sam_exit_vuln_bp = exit_vuln_bp;
            state.ai_flag = 1;
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(trigger),
            Some(sam),
        );
        if exit_vuln_bp > 0 {
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(sam),
                Some(sam),
            );
        }
        let sp_cap = self.skill_point_cap();
        self.restore_skill_points(sam, sp_cap);
        if apply_exit_toughness && self.units[sam].toughness > 0 && exit_toughness_damage > 0 {
            self.fixed_attack_toughness(
                (trigger, trigger),
                sam,
                Element::Fire,
                Action::Skill,
                exit_toughness_damage.saturating_mul(100),
            );
        }
        self.units[sam].enemy_state.toughness_locked = true;
    }

    pub(in crate::battle) fn unit_has_shock(&self, target: usize) -> bool {
        self.has_elemental_dot(target, Element::Thunder)
    }

    pub(in crate::battle) fn process_ally_dominated_turn_start(&mut self, actor: usize) -> bool {
        let Some((_source, damage_ratio_bp)) = self.dominated_info(actor) else {
            return false;
        };
        let teammates: Vec<_> = self
            .party_units()
            .filter(|&unit| unit != actor && self.units[unit].hp > 0)
            .collect();
        if !teammates.is_empty() {
            let idx = self.rng.below(teammates.len() as u64) as usize;
            let victim = teammates[idx];
            self.resolve_official_enemy_single_hit(
                actor,
                victim,
                Element::Physical,
                damage_ratio_bp,
                0,
                None,
            );
            if self.units[victim].hp > 0 && self.unit_has_shock(victim) {
                self.trigger_kafka_pursuit_on_target(victim, None);
            }
        }
        true
    }

    pub(in crate::battle) fn trigger_kafka_pursuit_on_target(
        &mut self,
        target: usize,
        exclude_enemy: Option<usize>,
    ) {
        if self.units[target].hp == 0 || !self.unit_has_shock(target) {
            return;
        }
        let kafkas: Vec<(usize, u32, u32)> = self
            .enemies()
            .filter_map(|enemy| {
                if Some(enemy) == exclude_enemy
                    || self.units[enemy].hp == 0
                    || self.units[enemy].toughness == 0
                    || self.is_crowd_controlled(enemy)
                    || self.units[enemy].enemy_state.kafka_pursuit_charges == 0
                {
                    return None;
                }
                let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit else {
                    return None;
                };
                match kit.passive {
                    EnemyPassiveKind::KafkaPursuit {
                        multiplier_bp,
                        sp_hit_milli,
                        ..
                    } => Some((enemy, multiplier_bp, sp_hit_milli)),
                    EnemyPassiveKind::AsKafkaDominator {
                        pursuit_multiplier_bp,
                        pursuit_sp_hit_milli,
                        ..
                    } => Some((enemy, pursuit_multiplier_bp, pursuit_sp_hit_milli)),
                    _ => None,
                }
            })
            .collect();
        for (kafka, multiplier_bp, sp_hit_milli) in kafkas {
            if self.units[target].hp == 0 || self.units[kafka].hp == 0 {
                break;
            }
            self.units[kafka].enemy_state.kafka_pursuit_charges = self.units[kafka]
                .enemy_state
                .kafka_pursuit_charges
                .saturating_sub(1);
            self.resolve_official_enemy_ratio_split_single(
                kafka,
                target,
                Element::Thunder,
                &[1_500, 1_500, 1_500, 1_500, 1_500, 2_500],
                multiplier_bp,
                sp_hit_milli,
                None,
            );
            if self.units[target].hp > 0 && self.unit_has_shock(target) {
                self.detonate_dots(kafka, target, Element::Thunder, 10_000, Action::Skill);
            }
        }
    }

    pub(in crate::battle) fn summon_specific_enemy(
        &mut self,
        actor: usize,
        enemy_id: &str,
        delay_ratio_bp: Option<u32>,
    ) {
        let living_enemies = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .count();
        if living_enemies >= 5 {
            return;
        }
        let owner_root = self.units[actor].enemy_state.summon_owner.unwrap_or(actor);
        let owner_prefix = format!("{}:summon:", self.plan.units[owner_root].id);
        let slot = self.enemies().find(|&unit| {
            unit != actor
                && self.units[unit].hp == 0
                && self.units[unit].enemy_state.dormant_summon
                && self.plan.units[unit].id.starts_with(&owner_prefix)
                && matches!(
                    &self.plan.units[unit].kit,
                    Kit::OfficialEnemy(other) if other.enemy_id == enemy_id
                )
        });
        if let Some(slot) = slot {
            self.activate_dormant_summon(actor, slot, false, delay_ratio_bp);
        }
    }

    pub(in crate::battle) fn trigger_true_sting_pheromone(&mut self) {
        // 8024011 PassiveSkill01 传衍信息素: at most 1 Pheromone aura active across the field.
        let bonus_bp = self.enemies().find_map(|enemy| {
            if self.units[enemy].hp == 0 {
                return None;
            }
            match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::TrueStingSwarm {
                        pheromone_dmg_per_stack_bp,
                        ..
                    } => Some(pheromone_dmg_per_stack_bp),
                    _ => None,
                },
                _ => None,
            }
        });
        let Some(bonus_bp) = bonus_bp else {
            return;
        };
        let swarm_units: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(other)
                            if matches!(
                                other.enemy_id.as_str(),
                                "8024011" | "8022010" | "8022020" | "8022030"
                            )
                    )
            })
            .collect();
        for unit in swarm_units {
            self.units[unit].enemy_state.enhanced_damage_bonus_bp = self.units[unit]
                .enemy_state
                .enhanced_damage_bonus_bp
                .saturating_add(bonus_bp);
        }
    }

    pub(in crate::battle) fn init_sunday_choir_wave(&mut self, boss: usize) {
        for _ in 0..4 {
            self.summon_specific_enemy(boss, "3022010", None);
        }
    }

    pub(in crate::battle) fn count_living_sam_stings(&self, boss: usize) -> u8 {
        let count = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "8022012")
            })
            .count();
        u8::try_from(count).unwrap_or(u8::MAX)
    }

    pub(in crate::battle) fn grant_sam_death_instinct_from_sting(&mut self, sting: usize) {
        let Some(owner) = self.units[sting].enemy_state.summon_owner else {
            return;
        };
        if self.units[owner].hp == 0 || !self.units[owner].enemy_state.enhanced_state {
            return;
        }
        let (per_hit, threshold) = match &self.plan.units[owner].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SamSwarmBoss {
                    instinct_per_hit,
                    instinct_threshold,
                    ..
                } => (instinct_per_hit, instinct_threshold),
                _ => return,
            },
            _ => return,
        };
        let stacks = self.units[owner]
            .enemy_state
            .aux_counter
            .saturating_add(per_hit);
        self.units[owner].enemy_state.aux_counter = stacks;
        if stacks >= threshold {
            self.units[owner].enemy_state.ai_flag = 7;
            self.advance(owner, 10_000);
        }
    }

    pub(in crate::battle) fn check_sam_gene_replication_end(&mut self, boss: usize) {
        if self.units[boss].hp == 0 || !self.units[boss].enemy_state.enhanced_state {
            return;
        }
        if self.count_living_sam_stings(boss) > 0 {
            return;
        }
        let exit_vuln_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SamSwarmBoss { exit_vuln_bp, .. } => exit_vuln_bp,
                _ => return,
            },
            _ => return,
        };
        {
            let state = &mut self.units[boss].enemy_state;
            state.enhanced_state = false;
            state.speed_ratio_bonus_bp = 0;
            state.sam_erosion_pool = 0;
            state.aux_counter = 0;
            state.ai_flag = 1;
            state.sam_break_vuln_active = true;
            state.incoming_vulnerability_bp =
                state.incoming_vulnerability_bp.saturating_add(exit_vuln_bp);
        }
        for ally in self.allies() {
            self.units[ally].sam_predator_break_bp = 0;
            self.units[ally].sam_predator_expires_after_turn = 0;
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(boss),
            Some(boss),
        );
        self.emit(
            EventKind::StatusApplied(StatusKind::Vulnerability),
            Some(boss),
            Some(boss),
        );
    }

    pub(in crate::battle) fn restore_sunday_echo_toughness(&mut self, boss: usize) {
        let echoes: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "3022010")
            })
            .collect();
        for echo in echoes {
            let max_t = self.plan.units[echo].kit.max_toughness();
            if self.units[echo].toughness < max_t {
                self.set_toughness(boss, echo, max_t);
            }
        }
    }

    pub(in crate::battle) fn grant_sunday_team_shield(
        &mut self,
        boss: usize,
        shield_ratio_bp: u32,
    ) {
        let living_allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0 && !self.units[unit].departed)
            .collect();
        if living_allies.is_empty() {
            return;
        }
        let total_max_hp: u64 = living_allies
            .iter()
            .map(|&unit| u64::from(self.effective_max_hp(unit)))
            .sum();
        let avg_max_hp =
            u32::try_from(total_max_hp / living_allies.len() as u64).unwrap_or(u32::MAX);
        let shield_add = percentage_of(avg_max_hp, shield_ratio_bp).max(700);
        self.sunday_team_shield = self.sunday_team_shield.saturating_add(shield_add);
        for ally in living_allies {
            self.emit(
                EventKind::StatusApplied(StatusKind::Shield),
                Some(boss),
                Some(ally),
            );
        }
    }

    pub(in crate::battle) fn trigger_sunday_time_pause_advance(&mut self) {
        let sundays: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].toughness > 0
                    && !self.is_crowd_controlled(unit)
                    && self.units[unit].enemy_state.sunday_time_pause_active
            })
            .collect();
        for sunday in sundays {
            self.advance(sunday, 10_000);
        }
    }
}
