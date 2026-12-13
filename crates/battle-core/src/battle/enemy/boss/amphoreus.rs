//! Anti-Creator, Irontomb, Nikador, and Pollux boss mechanic helpers.

use crate::Action;
use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;

impl Battle<'_> {
    pub(in crate::battle) fn init_anti_creator_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "4035020", None);
        if let Some(phantom) = self.enemies().find(|&unit| {
            self.units[unit].hp > 0
                && self.units[unit].enemy_state.summon_owner == Some(boss)
                && self.is_official_enemy_id(unit, "4035020")
        }) {
            let state = &mut self.units[phantom].enemy_state;
            state.irontomb_linked_to_core = true;
            state.action_suspended = true;
        }
        self.summon_specific_enemy(boss, "4032060", None);
        self.summon_specific_enemy(boss, "4032070", None);
        self.anti_creator_refresh_damage_reduction(boss);
    }

    pub(in crate::battle) fn init_irontomb_standalone_wave(&mut self, boss: usize) {
        self.units[boss].enemy_state.irontomb_linked_to_core = false;
        self.units[boss].enemy_state.irontomb_chaos_tier = 1;
        self.irontomb_apply_black_blood_tier(boss, 1);
    }

    pub(in crate::battle) fn anti_creator_is_part_active(
        &self,
        boss: usize,
        part_id: &str,
    ) -> bool {
        self.enemies().any(|unit| {
            self.units[unit].hp > 0
                && self.units[unit].enemy_state.summon_owner == Some(boss)
                && self.is_official_enemy_id(unit, part_id)
                && !self.units[unit].enemy_state.anti_creator_part_broken
        })
    }

    pub(in crate::battle) fn anti_creator_refresh_damage_reduction(&mut self, boss: usize) {
        let (dr_none, dr_one) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AntiCreatorCore {
                    dr_none_broken_bp,
                    dr_one_broken_bp,
                    ..
                } => (dr_none_broken_bp, dr_one_broken_bp),
                _ => return,
            },
            _ => return,
        };
        let parts: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && (self.is_official_enemy_id(unit, "4032060")
                        || self.is_official_enemy_id(unit, "4032070"))
            })
            .collect();
        let broken_count = parts
            .iter()
            .filter(|&&unit| self.units[unit].enemy_state.anti_creator_part_broken)
            .count();
        let dr_bp = match broken_count {
            0 => dr_none,
            1 => dr_one,
            _ => 0,
        };
        self.units[boss].enemy_state.damage_reduction_bp = dr_bp;
        for part in parts {
            self.units[part].enemy_state.damage_reduction_bp = dr_bp;
        }
    }

    pub(in crate::battle) fn anti_creator_restore_all_parts(&mut self, boss: usize) {
        let parts: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && (self.is_official_enemy_id(unit, "4032060")
                        || self.is_official_enemy_id(unit, "4032070"))
            })
            .collect();
        for part in parts {
            self.units[part].enemy_state.anti_creator_part_broken = false;
            self.units[part].enemy_state.action_suspended = false;
            let full_hp = self.effective_max_hp(part).max(1);
            self.restore_hp_unmodified(boss, part, full_hp);
        }
        self.anti_creator_refresh_damage_reduction(boss);
    }

    pub(in crate::battle) fn anti_creator_on_phase_transition(
        &mut self,
        boss: usize,
        new_phase: u8,
    ) {
        let parts: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && (self.is_official_enemy_id(unit, "4032060")
                        || self.is_official_enemy_id(unit, "4032070"))
            })
            .collect();
        for part in parts {
            let state = &mut self.units[part].enemy_state;
            state.boss_phase = new_phase;
            state.ai_flag = 1;
            state.anti_creator_part_broken = false;
            state.anti_creator_part00_charge = false;
            state.anti_creator_part01_charge = false;
            state.action_suspended = false;
            let full_hp = self.effective_max_hp(part).max(1);
            self.restore_hp_unmodified(boss, part, full_hp);
        }
        self.anti_creator_refresh_damage_reduction(boss);
    }

    pub(in crate::battle) fn anti_creator_transfer_part_damage(
        &mut self,
        actor: usize,
        boss: usize,
        kind: DamageKind,
        amount: u32,
        critical: bool,
    ) {
        if amount == 0 || self.units[boss].hp == 0 {
            return;
        }
        let loss = self.units[boss].hp.min(amount);
        self.units[boss].hp -= loss;
        self.enemy_hp_lost += loss;
        self.emit(
            EventKind::Damage {
                kind,
                amount,
                hp_loss: loss,
                absorbed: 0,
                critical,
            },
            Some(actor),
            Some(boss),
        );
        if self.units[boss].hp == 0 && !self.try_boss_phase_transition(boss) {
            self.confirm_defeat(actor, boss);
        }
    }

    pub(in crate::battle) fn try_anti_creator_part_break(
        &mut self,
        actor: usize,
        target: usize,
    ) -> bool {
        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => return false,
        };
        let (is_logos, ally_advance_bp, ally_energy_ratio_bp) = match passive {
            EnemyPassiveKind::AntiCreatorPartMythos { ally_advance_bp } => {
                (false, ally_advance_bp, 0)
            }
            EnemyPassiveKind::AntiCreatorPartLogos {
                ally_energy_ratio_bp,
            } => (true, 0, ally_energy_ratio_bp),
            _ => return false,
        };
        // 无生不灭: part cannot be defeated; clamp HP to 1 and enter 重创.
        self.units[target].hp = 1;
        if self.units[target].enemy_state.anti_creator_part_broken {
            return true;
        }
        let owner = self.units[target].enemy_state.summon_owner;
        let phase = owner
            .map(|boss| self.units[boss].enemy_state.boss_phase)
            .unwrap_or(self.units[target].enemy_state.boss_phase);
        {
            let state = &mut self.units[target].enemy_state;
            state.anti_creator_part_broken = true;
            state.anti_creator_part00_charge = false;
            state.anti_creator_part01_charge = false;
            if phase <= 1 {
                state.action_suspended = true;
            }
        }
        if let Some(boss) = owner
            && self.units[boss].hp > 0
        {
            if is_logos {
                self.units[boss].enemy_state.anti_creator_part01_charge = false;
            } else {
                self.units[boss].enemy_state.anti_creator_part00_charge = false;
            }
            self.anti_creator_refresh_damage_reduction(boss);
            // If both parts are now in 重创 while Anti-Creator is charging Skill07, interrupt it.
            if self.units[boss].enemy_state.anti_creator_skill07_charging
                && !self.anti_creator_is_part_active(boss, "4032060")
                && !self.anti_creator_is_part_active(boss, "4032070")
            {
                self.units[boss].enemy_state.anti_creator_skill07_charging = false;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(boss),
                );
            }
        }
        // Clear 行动锁定 from all living allies and grant Mythos advance / Logos energy.
        let allies: Vec<usize> = self
            .party_units()
            .filter(|&u| self.units[u].hp > 0)
            .collect();
        for ally in allies {
            if self.units[ally].anti_creator_time_lock_value > 0 {
                self.units[ally].anti_creator_time_lock_value = 0;
                self.units[ally].anti_creator_time_lock_advance_step = 0;
            }
            if ally_advance_bp > 0 {
                self.advance(ally, ally_advance_bp);
            }
            if ally_energy_ratio_bp > 0 {
                let cap = self.plan.units[ally].kit.max_energy_milli();
                if cap > 0 {
                    let gain = percentage_of(cap, ally_energy_ratio_bp);
                    self.restore_energy_flat(target, ally, gain);
                }
            }
        }
        true
    }

    pub(in crate::battle) fn anti_creator_apply_time_lock(
        &mut self,
        source: usize,
        target: usize,
        unlock_value: u8,
        advance_step: u8,
    ) {
        if !self.is_party_unit(target) || self.units[target].hp == 0 || unlock_value == 0 {
            return;
        }
        self.units[target].anti_creator_time_lock_value = unlock_value;
        self.units[target].anti_creator_time_lock_advance_step = advance_step.max(1);
        self.emit(
            EventKind::StatusApplied(StatusKind::Slow),
            Some(source),
            Some(target),
        );
    }

    pub(in crate::battle) fn anti_creator_reduce_time_lock(
        &mut self,
        source: usize,
        target: usize,
        amount: u8,
    ) {
        let current = self.units[target].anti_creator_time_lock_value;
        if current == 0 || amount == 0 {
            return;
        }
        let next = current.saturating_sub(amount);
        self.units[target].anti_creator_time_lock_value = next;
        if next == 0 {
            self.units[target].anti_creator_time_lock_advance_step = 0;
            self.emit(
                EventKind::StatusExpired(StatusKind::Slow),
                Some(source),
                Some(target),
            );
        }
    }

    pub(in crate::battle) fn anti_creator_drain_ally_energy(
        &mut self,
        source: usize,
        target: usize,
        ratio_bp: u32,
    ) {
        let cap = self.plan.units[target].kit.max_energy_milli();
        if cap == 0 || ratio_bp == 0 {
            return;
        }
        let drain = percentage_of(cap, ratio_bp);
        let after = self.units[target].energy_milli.saturating_sub(drain);
        self.set_energy(source, target, after);
    }

    pub(in crate::battle) fn anti_creator_add_hate(&mut self, boss: usize, raw_delta_bp: u32) {
        if self.units[boss].hp == 0 || raw_delta_bp == 0 {
            return;
        }
        let living_allies = self
            .party_units()
            .filter(|&unit| self.units[unit].hp > 0)
            .count()
            .min(4) as u32;
        if living_allies == 0 {
            return;
        }
        let scaled_delta = raw_delta_bp.saturating_mul(living_allies) / 4;
        if scaled_delta == 0 {
            return;
        }
        let next = self.units[boss]
            .enemy_state
            .anti_creator_hate_bp
            .saturating_add(scaled_delta)
            .min(10_000);
        self.units[boss].enemy_state.anti_creator_hate_bp = next;
        self.anti_creator_sync_black_blood_from_hate(boss);
        if next >= 10_000 && self.outcome == crate::Outcome::Ongoing {
            // 403501011 Skill09 万有成灰，陪葬新生: immediate Defeat when Hate reaches 100%.
            self.end(crate::Outcome::Defeat);
        }
    }

    pub(in crate::battle) fn anti_creator_reduce_hate(&mut self, boss: usize, reduce_bp: u32) {
        let before = self.units[boss].enemy_state.anti_creator_hate_bp;
        let next = before.saturating_sub(reduce_bp);
        self.units[boss].enemy_state.anti_creator_hate_bp = next;
        if next != before {
            self.anti_creator_sync_black_blood_from_hate(boss);
        }
    }

    pub(in crate::battle) fn anti_creator_sync_black_blood_from_hate(&mut self, boss: usize) {
        let thresholds = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AntiCreatorCore {
                    hate_tier_thresholds_bp,
                    ..
                } => hate_tier_thresholds_bp,
                _ => return,
            },
            _ => return,
        };
        let hate = self.units[boss].enemy_state.anti_creator_hate_bp;
        let (hp_cap_reduction_bp, sp_cap_reduction) = if hate == 0 {
            (0, 0)
        } else if hate < thresholds[1] {
            (thresholds[0], 1)
        } else if hate < thresholds[2] {
            (thresholds[1], 2)
        } else if hate < thresholds[3] {
            (thresholds[2], 3)
        } else {
            (thresholds[3], 4)
        };
        let source = self
            .enemies()
            .find(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && self.is_official_enemy_id(unit, "4035020")
            })
            .unwrap_or(boss);
        self.irontomb_apply_black_blood_values(source, hp_cap_reduction_bp, sp_cap_reduction);
    }

    pub(in crate::battle) fn irontomb_apply_black_blood_tier(&mut self, source: usize, tier: u8) {
        let (hp_cap_reduction_bp, sp_cap_reduction) = match tier {
            0 => (0, 0),
            1 => (1_000, 1),
            2 => (3_500, 2),
            3 => (6_000, 3),
            _ => (8_500, 4),
        };
        self.irontomb_apply_black_blood_values(source, hp_cap_reduction_bp, sp_cap_reduction);
    }

    pub(in crate::battle) fn irontomb_apply_black_blood_values(
        &mut self,
        source: usize,
        hp_cap_reduction_bp: u32,
        sp_cap_reduction: u8,
    ) {
        self.anti_creator_black_blood_sp_cap_reduction = sp_cap_reduction;
        let cap = self.skill_point_cap();
        if self.skill_points > cap {
            self.set_skill_points(source, cap);
        }
        let allies: Vec<usize> = self
            .party_units()
            .filter(|&u| self.units[u].hp > 0)
            .collect();
        for ally in allies {
            self.units[ally].anti_creator_black_blood_hp_cap_reduction_bp = hp_cap_reduction_bp;
        }
    }

    pub(in crate::battle) fn anti_creator_clear_all_party_effects(&mut self, source: usize) {
        self.anti_creator_black_blood_sp_cap_reduction = 0;
        let allies: Vec<usize> = self.party_units().collect();
        for ally in allies {
            self.units[ally].anti_creator_black_blood_hp_cap_reduction_bp = 0;
            if self.units[ally].anti_creator_time_lock_value > 0 {
                self.units[ally].anti_creator_time_lock_value = 0;
                self.units[ally].anti_creator_time_lock_advance_step = 0;
                self.emit(
                    EventKind::StatusExpired(StatusKind::Slow),
                    Some(source),
                    Some(ally),
                );
            }
        }
    }

    pub(in crate::battle) fn on_nikador_ally_action(&mut self, actor: usize, action: Action) {
        if !matches!(action, Action::Skill | Action::Ultimate) {
            return;
        }
        let owner = self.memosprite_owner(actor).unwrap_or(actor);
        if self.units[owner].nikador_glory_stacks == 0 {
            return;
        }
        let max_stacks = self
            .enemies()
            .filter_map(|unit| {
                if self.units[unit].hp == 0 {
                    return None;
                }
                match &self.plan.units[unit].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::NikadorBoss {
                            glory_max_stacks, ..
                        } => Some(glory_max_stacks),
                        _ => None,
                    },
                    _ => None,
                }
            })
            .max()
            .unwrap_or(0);
        if max_stacks > 0 && self.units[owner].nikador_glory_stacks < max_stacks {
            self.units[owner].nikador_glory_stacks += 1;
        }
    }

    pub(in crate::battle) fn clear_all_nikador_glory(&mut self) {
        for ally in self.party_units().collect::<Vec<_>>() {
            self.units[ally].nikador_glory_stacks = 0;
        }
    }

    pub(in crate::battle) fn init_pollux_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "4012070", None);
        self.summon_specific_enemy(boss, "4012071", None);
    }

    pub(in crate::battle) fn on_pollux_ally_hp_loss(&mut self, hp_loss: u32) {
        if hp_loss == 0 {
            return;
        }
        let team_max_hp: u64 = self
            .party_units()
            .map(|unit| u64::from(self.effective_max_hp(unit)))
            .sum();
        if team_max_hp == 0 {
            return;
        }
        let polluxes: Vec<(usize, u32)> = self
            .enemies()
            .filter_map(|unit| {
                if self.units[unit].hp == 0 || self.units[unit].enemy_state.pollux_fragrance_active
                {
                    return None;
                }
                match &self.plan.units[unit].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::PolluxBoss {
                            pool_fill_team_hp_bp,
                            ..
                        } => Some((unit, pool_fill_team_hp_bp)),
                        _ => None,
                    },
                    _ => None,
                }
            })
            .collect();
        for (boss, fill_bp) in polluxes {
            let threshold_hp = (team_max_hp.saturating_mul(u64::from(fill_bp)) / 10_000).max(1);
            let gain_bp = u32::try_from(
                u64::from(hp_loss)
                    .saturating_mul(10_000)
                    .div_ceil(threshold_hp),
            )
            .unwrap_or(10_000);
            let prev = self.units[boss].enemy_state.pollux_blood_pool_bp;
            let next = prev.saturating_add(gain_bp).min(10_000);
            self.units[boss].enemy_state.pollux_blood_pool_bp = next;
            if prev < 10_000 && next >= 10_000 {
                self.units[boss].enemy_state.ai_flag = 100;
                self.advance(boss, 10_000);
            }
        }
    }

    pub(in crate::battle) fn on_pollux_fragrance_hit(&mut self, boss: usize, attacker: usize) {
        if self.units[boss].hp == 0 || !self.units[boss].enemy_state.pollux_fragrance_active {
            return;
        }
        let hits_to_end = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::PolluxBoss {
                    fragrance_hits_to_end,
                    ..
                } => u32::from(fragrance_hits_to_end.max(1)),
                _ => return,
            },
            _ => return,
        };
        let step_bp = (10_000 / hits_to_end).max(1);
        let remaining = self.units[boss]
            .enemy_state
            .pollux_blood_pool_bp
            .saturating_sub(step_bp);
        self.units[boss].enemy_state.pollux_blood_pool_bp = remaining;
        // Each attack during 【死亡的芬芳】 restores 10% Max HP to all living allies.
        let allies: Vec<_> = self
            .party_units()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for ally in allies {
            let heal = percentage_of(self.effective_max_hp(ally), 1_000);
            if heal > 0 {
                self.heal_unit(boss, ally, heal);
            }
        }
        if remaining == 0 {
            self.exit_pollux_fragrance(boss, attacker);
        }
    }

    pub(in crate::battle) fn exit_pollux_fragrance(&mut self, boss: usize, source: usize) {
        let (init_dr_bp, exit_heal_bp, exit_self_dmg_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::PolluxBoss {
                    init_dr_bp,
                    exit_heal_bp,
                    exit_self_dmg_bp,
                    ..
                } => (init_dr_bp, exit_heal_bp, exit_self_dmg_bp),
                _ => return,
            },
            _ => return,
        };
        {
            let state = &mut self.units[boss].enemy_state;
            state.pollux_fragrance_active = false;
            state.pollux_blood_pool_bp = 0;
            state.damage_reduction_bp = init_dr_bp;
            state.speed_ratio_bonus_bp = 0;
            state.toughness_locked = false;
            state.pollux_delay_immune = false;
            state.ai_flag = 0;
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(source),
            Some(boss),
        );
        let arms: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0 && self.units[unit].enemy_state.summon_owner == Some(boss)
            })
            .collect();
        for arm in arms {
            self.units[arm].enemy_state.damage_reduction_bp = init_dr_bp;
        }
        let allies: Vec<_> = self
            .party_units()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for ally in allies {
            let heal = percentage_of(self.effective_max_hp(ally), exit_heal_bp);
            if heal > 0 {
                self.heal_unit(boss, ally, heal);
            }
        }
        if exit_self_dmg_bp > 0 && self.units[boss].hp > 0 {
            let dmg = percentage_of(self.effective_max_hp(boss), exit_self_dmg_bp);
            if dmg > 0 {
                self.true_damage(source, boss, Action::Basic, dmg, Vec::new());
            }
        }
    }

    pub(in crate::battle) fn tick_pollux_thirst_blood(&mut self, actor: usize) {
        if !self.is_party_unit(actor)
            || !self.units[actor].pollux_thirst_blood
            || self.units[actor].hp <= 1
        {
            return;
        }
        let pollux = self.enemies().find_map(|unit| {
            if self.units[unit].hp == 0 {
                return None;
            }
            match &self.plan.units[unit].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::PolluxBoss { thirst_dot_bp, .. } => {
                        Some((unit, thirst_dot_bp))
                    }
                    _ => None,
                },
                _ => None,
            }
        });
        let Some((boss, thirst_dot_bp)) = pollux else {
            return;
        };
        let cur_hp = self.units[actor].hp;
        let max_hp = self.effective_max_hp(actor).max(1);
        // Non-lethal DoT scaling with current HP%: max_hp * thirst_dot_bp * (cur_hp / max_hp) = cur_hp * thirst_dot_bp.
        let raw = percentage_of(cur_hp, thirst_dot_bp).max(1);
        let loss = raw.min(cur_hp.saturating_sub(1));
        if loss > 0 {
            let _ = max_hp;
            self.units[actor].hp = cur_hp - loss;
            self.emit(
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    amount: loss,
                    hp_loss: loss,
                    absorbed: 0,
                    critical: false,
                },
                Some(boss),
                Some(actor),
            );
            self.notify_ally_damage(boss, actor, DamageKind::DamageOverTime, loss);
            self.on_pollux_ally_hp_loss(loss);
        }
    }

    pub(in crate::battle) fn deal_pollux_decay_damage(
        &mut self,
        actor: usize,
        target: usize,
        max_hp_ratio_bp: u32,
        non_lethal: bool,
    ) {
        if self.units[target].hp == 0 {
            return;
        }
        let raw = percentage_of(self.effective_max_hp(target), max_hp_ratio_bp).max(1);
        let cur_hp = self.units[target].hp;
        let min_hp = if non_lethal { 1 } else { 0 };
        let loss = raw.min(cur_hp.saturating_sub(min_hp));
        self.units[target].hp = cur_hp - loss;
        self.emit(
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount: raw,
                hp_loss: loss,
                absorbed: 0,
                critical: false,
            },
            Some(actor),
            Some(target),
        );
        self.notify_ally_damage(actor, target, DamageKind::Direct, loss);
        if self.is_party_unit(target) && loss > 0 {
            self.on_pollux_ally_hp_loss(loss);
        }
        if self.units[target].hp == 0 {
            self.confirm_defeat(actor, target);
        }
    }
}
