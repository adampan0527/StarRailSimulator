//! Amphoreus titan bosses skill resolution.

use crate::{
    DamageKind, Element, EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{EnemyPassiveKind, EnemyTurnFlow, OfficialEnemyKit},
        support::percentage_of,
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::amphoreus) fn resolve_titans_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::NikadorCalamity { .. } => self.resolve_nikador(actor, kit, skill),
            Skill::NikadorSplitJudgment { .. } => self.resolve_nikador(actor, kit, skill),
            Skill::PolluxDecaySingle { .. } => self.resolve_pollux_attacks(actor, kit, skill),
            Skill::PolluxDecaySplitAoe { .. } => self.resolve_pollux_attacks(actor, kit, skill),
            Skill::PolluxDecayRandomThree { .. } => self.resolve_pollux_attacks(actor, kit, skill),
            Skill::PolluxEmpowerArms { .. } | Skill::PolluxEnterFragrance { .. } => {
                self.resolve_pollux_stance(actor, kit, skill)
            }
            Skill::PolluxDeathDesiresMore { .. } => self.resolve_pollux_death(actor, skill),
            Skill::JudgeOfOblivionBite { .. }
            | Skill::JudgeOfOblivionSummon { .. }
            | Skill::JudgeOfOblivionGaze { .. } => self.resolve_judge_early(actor, kit, skill),
            Skill::JudgeOfOblivionPincers { .. } | Skill::JudgeOfOblivionIndict => {
                self.resolve_judge_pincers_indict(actor, skill)
            }
            Skill::JudgeOfOblivionBehead { .. } => self.resolve_judge_behead(actor, skill),
        }
    }

    fn resolve_nikador(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::NikadorCalamity {
                element,
                multiplier_bp,
                sp_hit_milli,
                titan_layers,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                let titan_dr_bp = match kit.passive {
                    EnemyPassiveKind::NikadorBoss { titan_dr_bp, .. } => titan_dr_bp,
                    _ => 3_000,
                };
                let state = &mut self.units[actor].enemy_state;
                state.nikador_titan_body_layers = titan_layers;
                state.nikador_glory_clear_pending = true;
                state.damage_reduction_bp = state.damage_reduction_bp.max(titan_dr_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                let allies: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for ally in allies {
                    if self.units[ally].nikador_glory_stacks == 0 {
                        self.units[ally].nikador_glory_stacks = 1;
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::NikadorSplitJudgment {
                element,
                total_multiplier_bp,
                sp_hit_milli,
            } => {
                let living: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = living.first() {
                    let count = u32::try_from(living.len()).unwrap_or(1).max(1);
                    let per_target_bp = (total_multiplier_bp / count).max(1);
                    let targets: Vec<_> = living
                        .into_iter()
                        .map(|unit| (unit, per_target_bp, sp_hit_milli))
                        .collect();
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_pollux_attacks(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::PolluxDecaySingle {
                multiplier_bp,
                decay_max_hp_bp,
                hp_threshold_bp,
                sp_hit_milli,
            } => {
                let target = self
                    .party_units()
                    .find(|&unit| {
                        self.can_enemy_target(unit) && !self.units[unit].pollux_thirst_blood
                    })
                    .or_else(|| self.select_official_enemy_target(actor));
                if let Some(target) = target {
                    let max_hp = self.effective_max_hp(target).max(1);
                    let high_hp = self.units[target].hp > percentage_of(max_hp, hp_threshold_bp);
                    if high_hp {
                        self.notify_active_ability(actor);
                        self.deal_pollux_decay_damage(actor, target, decay_max_hp_bp, false);
                        if self.units[target].hp > 0 && sp_hit_milli > 0 {
                            self.gain_energy(actor, target, sp_hit_milli);
                        }
                        self.units[target].pollux_thirst_blood = true;
                        self.finish_enemy_action();
                        self.resolve_follow_ups();
                    } else {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Quantum,
                            multiplier_bp,
                            sp_hit_milli,
                            None,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::PolluxDecaySplitAoe {
                total_multiplier_bp,
                decay_max_hp_bp,
                hp_threshold_bp,
                sp_hit_milli,
            } => {
                let living: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if !living.is_empty() {
                    let count = u32::try_from(living.len()).unwrap_or(1).max(1);
                    let per_target_bp = (total_multiplier_bp / count).max(1);
                    let mut normal_targets = Vec::new();
                    let mut decay_targets = Vec::new();
                    for unit in living {
                        let max_hp = self.effective_max_hp(unit).max(1);
                        if self.units[unit].hp > percentage_of(max_hp, hp_threshold_bp) {
                            decay_targets.push(unit);
                        } else {
                            normal_targets.push((unit, per_target_bp, sp_hit_milli));
                        }
                    }
                    if let Some(&(primary, _, _)) = normal_targets.first() {
                        self.resolve_official_enemy_multi_hit(
                            actor,
                            primary,
                            &normal_targets,
                            Element::Quantum,
                            None,
                        );
                    }
                    if !decay_targets.is_empty() {
                        if normal_targets.is_empty() {
                            self.notify_active_ability(actor);
                        }
                        for unit in decay_targets {
                            self.deal_pollux_decay_damage(actor, unit, decay_max_hp_bp, false);
                            if self.units[unit].hp > 0 && sp_hit_milli > 0 {
                                self.gain_energy(actor, unit, sp_hit_milli);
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
            }
            Skill::PolluxDecayRandomThree {
                decay_max_hp_bp,
                sp_hit_milli,
            } => {
                let mut pool: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if !pool.is_empty() {
                    self.notify_active_ability(actor);
                    let picks = pool.len().min(3);
                    for _ in 0..picks {
                        let idx = self.rng.below(pool.len() as u64) as usize;
                        let target = pool.swap_remove(idx);
                        self.deal_pollux_decay_damage(actor, target, decay_max_hp_bp, true);
                        if self.units[target].hp > 0 && sp_hit_milli > 0 {
                            self.gain_energy(actor, target, sp_hit_milli);
                        }
                        self.units[target].pollux_thirst_blood = true;
                    }
                    self.finish_enemy_action();
                    self.resolve_follow_ups();
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_pollux_stance(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::PolluxEmpowerArms { advance_bp, turns } => {
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.pollux_part_strong_turns = turns;
                let arms: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                for arm in arms {
                    self.units[arm].enemy_state.pollux_arm_empowered_turns = turns;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(arm),
                    );
                    if advance_bp > 0 {
                        self.advance(arm, advance_bp);
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::PolluxEnterFragrance {
                leave_hp_ratio_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                let fragrance_speed_bp = match kit.passive {
                    EnemyPassiveKind::PolluxBoss {
                        fragrance_speed_bp, ..
                    } => fragrance_speed_bp,
                    _ => 6_000,
                };
                let is_phase2 = self.units[actor].enemy_state.boss_phase >= 2;
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.pollux_fragrance_active = true;
                    state.damage_reduction_bp = 0;
                    state.speed_ratio_bonus_bp = fragrance_speed_bp;
                    if is_phase2 {
                        state.toughness_locked = true;
                        state.pollux_delay_immune = true;
                    }
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                let arms: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                for arm in arms {
                    self.units[arm].enemy_state.damage_reduction_bp = 0;
                }
                let allies: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for ally in allies {
                    let cur_hp = self.units[ally].hp;
                    let floor_hp = percentage_of(cur_hp, leave_hp_ratio_bp).max(1);
                    let loss = cur_hp.saturating_sub(floor_hp);
                    if loss > 0 {
                        self.units[ally].hp = cur_hp - loss;
                        self.emit(
                            EventKind::Damage {
                                kind: DamageKind::Direct,
                                amount: loss,
                                hp_loss: loss,
                                absorbed: 0,
                                critical: false,
                            },
                            Some(actor),
                            Some(ally),
                        );
                        self.notify_ally_damage(actor, ally, DamageKind::Direct, loss);
                    }
                    if sp_hit_milli > 0 {
                        self.gain_energy(actor, ally, sp_hit_milli);
                    }
                    self.units[ally].pollux_thirst_blood = true;
                    if !self.units[ally].pollux_slumber_active {
                        self.units[ally].pollux_slumber_active = true;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::Weaken),
                            Some(actor),
                            Some(ally),
                        );
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_pollux_death(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::PolluxDeathDesiresMore {
                base_decay_bp,
                slumber_bonus_decay_bp,
                slumber_delay_bp,
                entangle_chance_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.toughness_locked = false;
                self.units[actor].enemy_state.pollux_delay_immune = false;
                let allies: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for ally in allies {
                    let in_slumber = self.units[ally].pollux_slumber_active;
                    let base_decay = percentage_of(self.units[ally].hp, base_decay_bp).max(1);
                    let bonus_decay = if in_slumber {
                        percentage_of(self.effective_max_hp(ally), slumber_bonus_decay_bp)
                    } else {
                        0
                    };
                    let raw = base_decay.saturating_add(bonus_decay);
                    let cur_hp = self.units[ally].hp;
                    let loss = raw.min(cur_hp);
                    self.units[ally].hp = cur_hp - loss;
                    self.emit(
                        EventKind::Damage {
                            kind: DamageKind::Direct,
                            amount: raw,
                            hp_loss: loss,
                            absorbed: 0,
                            critical: false,
                        },
                        Some(actor),
                        Some(ally),
                    );
                    self.notify_ally_damage(actor, ally, DamageKind::Direct, loss);
                    if self.units[ally].hp == 0 {
                        self.confirm_defeat(actor, ally);
                    }
                    if self.units[ally].hp > 0 {
                        if sp_hit_milli > 0 {
                            self.gain_energy(actor, ally, sp_hit_milli);
                        }
                        self.units[ally].pollux_thirst_blood = true;
                        if in_slumber {
                            if slumber_delay_bp > 0 {
                                self.delay_action(actor, ally, slumber_delay_bp);
                            }
                            if self.roll_status(actor, ally, entangle_chance_bp, true) {
                                self.apply_enemy_entanglement(actor, ally, slumber_delay_bp, 1_000);
                            }
                        }
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_judge_early(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::JudgeOfOblivionBite {
                element,
                multiplier_bp,
                sp_hit_milli,
                shield_self_toughness,
                corrosion_transfer_bp,
                corrosion_heal_bp,
                corrosion_strongth_bp,
            } => {
                let locked = self.units[actor]
                    .enemy_state
                    .judge_of_oblivion_charge01_target
                    .filter(|&unit| self.can_enemy_target(unit));
                if let Some(target) = locked.or_else(|| self.select_official_enemy_target(actor)) {
                    let had_shield = self.shield_amount(target) > 0;
                    let hp_before = [(target, self.units[target].hp)];
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    if corrosion_transfer_bp > 0 {
                        self.apply_corrosion_with_params(
                            actor,
                            &hp_before,
                            corrosion_transfer_bp,
                            corrosion_heal_bp,
                            corrosion_strongth_bp,
                        );
                    }
                    if had_shield && self.units[actor].hp > 0 && shield_self_toughness > 0 {
                        self.judge_of_oblivion_reduce_toughness_floor_one(
                            actor,
                            shield_self_toughness,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::JudgeOfOblivionSummon {
                summon_count,
                death_toughness: _,
            } => {
                self.notify_active_ability(actor);
                for _ in 0..summon_count {
                    let before_alive: Vec<_> =
                        self.enemies().filter(|&u| self.units[u].hp > 0).collect();
                    self.summon_specific_enemy(actor, "4062010", None);
                    let newly_spawned: Vec<_> = self
                        .enemies()
                        .filter(|&u| self.units[u].hp > 0 && !before_alive.contains(&u))
                        .collect();
                    for spawned in newly_spawned {
                        self.units[spawned]
                            .enemy_state
                            .judge_of_oblivion_execution_owner = Some(actor);
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::JudgeOfOblivionGaze {
                speed_bonus_bp,
                duration_turns,
            } => {
                self.notify_active_ability(actor);
                let target = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect::<Vec<_>>();
                let chosen = if target.is_empty() {
                    self.select_official_enemy_target(actor)
                } else {
                    let idx = self.rng.below(target.len() as u64) as usize;
                    Some(target[idx])
                };
                if let Some(locked) = chosen {
                    let state = &mut self.units[actor].enemy_state;
                    state.judge_of_oblivion_charge01_target = Some(locked);
                    state.judge_of_oblivion_charge01_turns = duration_turns;
                    state.judge_of_oblivion_attack_flag = 1;
                    state.judge_of_oblivion_next_attack_flag = 2;
                    state.speed_ratio_bonus_bp = speed_bonus_bp;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::SpeedUp),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::GrantExtra(1)
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_judge_pincers_indict(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::JudgeOfOblivionPincers {
                element,
                multiplier_bp,
                sp_hit_milli,
                corrosion_transfer_bp,
                corrosion_heal_bp,
                corrosion_strongth_bp,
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
                    if corrosion_transfer_bp > 0 {
                        self.apply_corrosion_with_params(
                            actor,
                            &hp_before,
                            corrosion_transfer_bp,
                            corrosion_heal_bp,
                            corrosion_strongth_bp,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::JudgeOfOblivionIndict => {
                self.notify_active_ability(actor);
                let unmarked: Vec<_> = self
                    .allies()
                    .filter(|&unit| {
                        self.can_enemy_target(unit)
                            && !self.units[actor]
                                .enemy_state
                                .judge_of_oblivion_marked_targets
                                .contains(&unit)
                    })
                    .collect();
                let pool = if !unmarked.is_empty() {
                    unmarked
                } else {
                    self.allies()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect()
                };
                if !pool.is_empty() {
                    let idx = self.rng.below(pool.len() as u64) as usize;
                    let prime = pool[idx];
                    let state = &mut self.units[actor].enemy_state;
                    state.judge_of_oblivion_charge02_active = true;
                    state.judge_of_oblivion_charge02_target = Some(prime);
                    if !state.judge_of_oblivion_marked_targets.contains(&prime) {
                        state.judge_of_oblivion_marked_targets.push(prime);
                    }
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::EndTurn
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_judge_behead(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::JudgeOfOblivionBehead {
                element,
                prime_multiplier_bp,
                other_multiplier_bp,
                sp_hit_milli,
                sin_blood_dot_ratio_bp,
            } => {
                let prime = self.units[actor]
                    .enemy_state
                    .judge_of_oblivion_charge02_target
                    .filter(|&unit| self.can_enemy_target(unit))
                    .or_else(|| self.select_official_enemy_target(actor));
                let was_charged = self.units[actor]
                    .enemy_state
                    .judge_of_oblivion_charge02_active;
                self.units[actor]
                    .enemy_state
                    .judge_of_oblivion_charge02_active = false;
                self.units[actor]
                    .enemy_state
                    .judge_of_oblivion_charge02_target = None;
                if was_charged {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| {
                        let mult = if Some(unit) == prime {
                            prime_multiplier_bp
                        } else {
                            other_multiplier_bp
                        };
                        (unit, mult, sp_hit_milli)
                    })
                    .collect();
                if let Some(primary) = prime.or_else(|| targets.first().map(|&(u, _, _)| u)) {
                    let prime_hp_before = prime.map_or(0, |u| self.units[u].hp);
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    if let Some(prime_unit) = prime
                        && self.units[prime_unit].hp > 0
                        && sin_blood_dot_ratio_bp > 0
                    {
                        let unshielded_loss =
                            prime_hp_before.saturating_sub(self.units[prime_unit].hp);
                        let dot_damage = percentage_of(unshielded_loss, sin_blood_dot_ratio_bp);
                        if dot_damage > 0 {
                            self.inflict_fixed_base_dot(
                                actor,
                                prime_unit,
                                Element::Imaginary,
                                dot_damage,
                                1,
                            );
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
