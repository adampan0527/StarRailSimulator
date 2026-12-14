//! Unit defeat confirmation, rescue checks, and defeat cleanup.

use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EnemyBuffKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;
use crate::fixture::KILL_ENERGY_MILLI;

impl Battle<'_> {
    pub(in crate::battle) fn try_official_enemy_revive(&mut self, target: usize) -> bool {
        let (heal_max_hp_bp, speed_bonus_bp, max_toughness) = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::MaraRebirth {
                    heal_max_hp_bp,
                    speed_bonus_bp,
                } => (heal_max_hp_bp, speed_bonus_bp, kit.max_toughness),
                _ => return false,
            },
            _ => return false,
        };
        if self.units[target].enemy_state.aux_flag || !self.units[target].enemy_state.has_rebirth()
        {
            return false;
        }
        let state = &mut self.units[target];
        state.enemy_state.aux_flag = true;
        state.enemy_state.revived_in_current_hit = true;
        state
            .enemy_state
            .dispellable_buffs
            .retain(|buff| !matches!(buff, EnemyBuffKind::Rebirth));
        // Silent DispelStatus on self upon Rebirth (clears debuffs, DoTs, freeze, shocks, entanglement).
        state.debuffs.clear();
        state.skill_dots.clear();
        state.break_dots.clear();
        state.shocks.clear();
        state.frozen = None;
        state.entanglement = None;
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(target),
            Some(target),
        );
        self.refresh_shape_shifter_draining_hit();
        self.set_toughness(target, target, max_toughness);
        let heal_amount = percentage_of(self.effective_max_hp(target), heal_max_hp_bp).max(1);
        self.restore_hp_unmodified(target, target, heal_amount);
        if speed_bonus_bp > 0 {
            self.units[target].enemy_state.dispellable_buffs.push(
                EnemyBuffKind::RebirthAccelerate {
                    speed_ratio_bp: speed_bonus_bp,
                },
            );
            self.emit(
                EventKind::StatusApplied(StatusKind::SpeedUp),
                Some(target),
                Some(target),
            );
        }
        true
    }

    pub(in crate::battle) fn confirm_defeat(&mut self, actor: usize, target: usize) {
        self.units[target].hp = 0;
        self.emit(EventKind::UnitDefeated, Some(actor), Some(target));
        if let Some(mechanics) = self.mechanics(target) {
            mechanics.on_defeated(self, target);
        }
        let attack_owner = self.memosprite_owner(actor).unwrap_or(actor);
        if self.allies().contains(&attack_owner) {
            self.gain_energy(actor, attack_owner, KILL_ENERGY_MILLI);
            if let Some(mechanics) = self.mechanics(attack_owner) {
                mechanics.after_defeat(self, attack_owner, target);
            }
        }
        if self.allies().contains(&target) {
            self.as_hoolay_on_ally_defeated(target);
        }
        if self.enemies().contains(&target) {
            self.equipment_on_enemy_defeated(actor, target);
            self.on_enemy_unit_defeated_a(actor, attack_owner, target);
            self.on_enemy_unit_defeated_b(actor, target);
            self.on_enemy_unit_defeated_c(actor, target);
            self.on_enemy_unit_defeated_d(actor, target);
        } else if target < self.plan.ally_count {
            self.on_ally_unit_defeated(actor, target);
        }
        self.clear_defeated_effects(target);
        if self.enemies().contains(&target) {
            self.on_official_enemy_defeated(target, actor);
        } else {
            self.check_clear_mirage_command_for_dead_target(target);
            self.sparkle_con_on_ally_defeated(target);
        }
        self.remove_memosprite_of(target);
        self.notify_memosprite_departed(target);
    }

    fn on_enemy_unit_defeated_a(&mut self, actor: usize, attack_owner: usize, target: usize) {
        let pp_transfer = if self.units[target].enemy_state.performance_points > 0
            && !self.units[target].enemy_state.performance_point_transferred
        {
            let stacks = self.units[target].enemy_state.performance_points;
            let per_stack_bp = self.units[target].enemy_state.performance_point_damage_bp;
            self.units[target].enemy_state.performance_points = 0;
            self.units[target].enemy_state.performance_point_damage_bp = 0;
            self.units[target].enemy_state.performance_point_transferred = true;
            Some((stacks, per_stack_bp))
        } else {
            None
        };
        if let Some((stacks, per_stack_bp)) = pp_transfer {
            self.grant_ally_performance_points(target, attack_owner, stacks, per_stack_bp);
        }
        self.clear_edicts_from(target);
        self.clear_terrified_from(target);
        self.clear_elation_control_from(target);
        self.clear_beast_venom_from(target, false);
        self.release_eater_devour(
            target,
            self.allies()
                .contains(&attack_owner)
                .then_some(attack_owner),
        );
        self.clear_beacon_effects_if_source(target);
        self.release_svarog_capture(target, false);
        self.release_death_tomb_captive(target);
        if self.is_official_enemy_id(target, "5034010") {
            self.enemy_apoli_mitosis_countdown = None;
            self.enemy_apoli_instability_countdown = None;
            let allies: Vec<_> = self.allies().collect();
            for ally in allies {
                if self.units[ally].apoli_phantom_turns > 0 {
                    self.units[ally].apoli_phantom_turns = 0;
                    self.units[ally].departed = false;
                }
                self.units[ally].apoli_decay_stacks = 0;
            }
        }
        if self.is_official_enemy_id(target, "5032010") {
            self.apoli_on_sprout_defeated(actor, target);
        }
        if self.is_official_enemy_id(target, "8015030") {
            self.enemy_guiji_guest_countdown = None;
            self.enemy_guiji_showtime_countdown = None;
            let allies: Vec<_> = self.allies().collect();
            for ally in allies {
                self.units[ally].guiji_punchline_bomb_stacks = 0;
            }
        }
        if self.is_official_enemy_id(target, "2004014") {
            self.enemy_as_kafka_reveal_countdown = None;
            let allies: Vec<_> = self.allies().collect();
            for ally in allies {
                self.units[ally].as_kafka_suggestion = false;
            }
        }
        if self.is_official_enemy_id(target, "2034014") {
            self.as_hoolay_end_solo_duel(target);
        }
        self.as_kafka_on_summon_defeated(actor, target);
        self.as_immortal_on_summon_defeated(actor, target);
        self.as_hoolay_on_non_boss_enemy_defeated(actor, target);
        if self.is_official_enemy_id(target, "8012040")
            && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
            && let EnemyPassiveKind::GuijiComedian {
                tragedy_vuln_bp,
                tragedy_turns,
            } = kit.passive
        {
            let allies: Vec<_> = self
                .allies()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect();
            for ally in allies {
                self.apply_debuff(
                    target,
                    ally,
                    DebuffKind::Vulnerability,
                    tragedy_vuln_bp,
                    u32::from(tragedy_turns),
                );
                self.units[ally].guiji_tragedy_core_turns =
                    self.units[ally].guiji_tragedy_core_turns.max(tragedy_turns);
            }
        }
    }

    fn on_enemy_unit_defeated_b(&mut self, actor: usize, target: usize) {
        if self.is_official_enemy_id(target, "2035012") {
            let parts: Vec<_> = self
                .enemies()
                .filter(|&u| {
                    u != target
                        && self.units[u].hp > 0
                        && self.units[u].enemy_state.summon_owner == Some(target)
                })
                .collect();
            for part in parts {
                self.units[part].enemy_state.summon_owner = None;
                self.units[part].hp = 0;
                self.units[part].departed = true;
                self.units[part].enemy_state.dormant_summon = true;
            }
            let allies: Vec<_> = self.allies().collect();
            for ally in allies {
                self.units[ally].as_feixiao_cursed_turns = 0;
                self.units[ally].as_feixiao_wolf_bloodlust = 0;
            }
        }
        if self.is_official_enemy_id(target, "8015022") {
            let lotuses: Vec<_> = self
                .enemies()
                .filter(|&u| {
                    u != target
                        && self.units[u].hp > 0
                        && self.units[u].enemy_state.summon_owner == Some(target)
                })
                .collect();
            for lotus in lotuses {
                self.units[lotus].enemy_state.summon_owner = None;
                self.units[lotus].hp = 0;
                self.units[lotus].departed = true;
                self.units[lotus].enemy_state.dormant_summon = true;
            }
        }
        if self.is_official_enemy_id(target, "8012204")
            || self.is_official_enemy_id(target, "8012205")
            || self.is_official_enemy_id(target, "8012214")
        {
            self.as_instigator_on_lotus_defeated(actor, target);
        }
        if self.is_official_enemy_id(target, "3014020") {
            let tombs: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].hp > 0
                        && self.units[unit].enemy_state.summon_owner == Some(target)
                        && self.is_official_enemy_id(unit, "3012030")
                })
                .collect();
            for tomb in tombs {
                self.units[tomb].enemy_state.summon_owner = None;
                self.confirm_defeat(actor, tomb);
            }
        }
        if self.is_official_enemy_id(target, "4035010") {
            let linked: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != target
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.summon_owner == Some(target)
                        && (self.is_official_enemy_id(unit, "4035020")
                            || self.is_official_enemy_id(unit, "4032060")
                            || self.is_official_enemy_id(unit, "4032070"))
                })
                .collect();
            for summon in linked {
                self.units[summon].enemy_state.summon_owner = None;
                self.units[summon].enemy_state.irontomb_linked_to_core = false;
                self.confirm_defeat(actor, summon);
            }
            self.anti_creator_clear_all_party_effects(target);
        }
        if self.is_official_enemy_id(target, "4035020")
            && !self.enemies().any(|u| {
                u != target
                    && self.units[u].hp > 0
                    && (self.is_official_enemy_id(u, "4035010")
                        || self.is_official_enemy_id(u, "4035020"))
            })
        {
            self.anti_creator_clear_all_party_effects(target);
        }
    }

    fn on_enemy_unit_defeated_c(&mut self, actor: usize, target: usize) {
        if self.is_official_enemy_id(target, "4014010") {
            self.clear_all_nikador_glory();
        }
        if self.is_official_enemy_id(target, "4014030") {
            let arms: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].hp > 0
                        && self.units[unit].enemy_state.summon_owner == Some(target)
                        && (self.is_official_enemy_id(unit, "4012070")
                            || self.is_official_enemy_id(unit, "4012071"))
                })
                .collect();
            for arm in arms {
                self.units[arm].enemy_state.summon_owner = None;
                self.confirm_defeat(actor, arm);
            }
            for ally in self.party_units().collect::<Vec<_>>() {
                self.units[ally].pollux_thirst_blood = false;
                self.units[ally].pollux_slumber_active = false;
            }
        }
        if self.is_official_enemy_id(target, "1012040")
            && let Some(owner) = self.units[target].enemy_state.summon_owner
            && self.units[owner].hp > 0
        {
            // Monster_W1_SvarogPart_00_Die: 1-turn summon CD on Svarog.
            self.units[owner].enemy_state.svarog_arm_summon_cd = 1;
        }
        if self.is_official_enemy_id(target, "1014010") {
            let arms: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].hp > 0
                        && self.units[unit].enemy_state.summon_owner == Some(target)
                        && self.units[unit].enemy_state.svarog_captured_ally.is_some()
                })
                .collect();
            for arm in arms {
                self.release_svarog_capture(arm, false);
            }
        }
        if self.is_official_enemy_id(target, "8022012")
            && let Some(owner) = self.units[target].enemy_state.summon_owner
        {
            self.check_sam_gene_replication_end(owner);
        }
        if self.is_official_enemy_id(target, "3025010") {
            let echoes: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].hp > 0
                        && self.is_official_enemy_id(unit, "3022010")
                        && self.units[unit].enemy_state.summon_owner == Some(target)
                })
                .collect();
            for echo in echoes {
                self.units[echo].enemy_state.summon_owner = None;
                self.units[echo].hp = 0;
                self.units[echo].departed = true;
            }
        }
        if self.is_official_enemy_id(target, "4015011") {
            let parts: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].enemy_state.summon_owner == Some(target)
                        && matches!(
                            &self.plan.units[unit].kit,
                            Kit::OfficialEnemy(other)
                                if matches!(
                                    other.enemy_id.as_str(),
                                    "4012090" | "4012091" | "4012080"
                                )
                        )
                })
                .collect();
            for part in parts {
                self.units[part].enemy_state.summon_owner = None;
                self.units[part].hp = 0;
                self.units[part].departed = true;
            }
            for ally in self.allies() {
                self.units[ally].aquila_corruption = 0;
                if self.units[ally].aquila_black_erosion {
                    self.units[ally].aquila_black_erosion = false;
                    self.units[ally].departed = false;
                }
            }
        }
        if self.is_official_enemy_id(target, "4012080")
            && let Some(owner) = self.units[target].enemy_state.summon_owner
            && self.units[owner].hp > 0
        {
            self.aquila_on_part_or_crow_fatal(actor, owner);
        }
    }

    fn on_enemy_unit_defeated_d(&mut self, actor: usize, target: usize) {
        if self.is_official_enemy_id(target, "4034010") {
            let vessels: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].hp > 0
                        && self.is_official_enemy_id(unit, "4032020")
                        && self.units[unit].enemy_state.summon_owner == Some(target)
                })
                .collect();
            for vessel in vessels {
                self.units[vessel].enemy_state.summon_owner = None;
                self.units[vessel].hp = 0;
                self.units[vessel].departed = true;
            }
        }
        if self.is_official_enemy_id(target, "4032020")
            && let Some(owner) = self.units[target].enemy_state.summon_owner
            && self.units[owner].hp > 0
        {
            self.flame_reaver_on_vessel_defeated(actor, target, owner);
        }
        if self.is_official_enemy_id(target, "4044010") {
            self.zandar_clear_law_buffs_from(target);
            let other_zandar_alive = self.enemies().any(|unit| {
                unit != target
                    && self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "4044010")
            });
            if !other_zandar_alive {
                self.enemy_zandar_countdown = None;
            }
        }
        if let Some(judge_owner) = self.units[target]
            .enemy_state
            .judge_of_oblivion_execution_owner
            .take()
            && self.units[judge_owner].hp > 0
        {
            self.judge_of_oblivion_reduce_toughness_on_summon_death(actor, judge_owner);
        }
        if self.is_official_enemy_id(target, "502302001") {
            self.murata_painter_on_summon_defeated(actor, target);
        }
        if self.is_official_enemy_id(target, "5014030") {
            let summons: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].hp > 0
                        && self.is_official_enemy_id(unit, "502302001")
                        && self.units[unit].enemy_state.summon_owner == Some(target)
                })
                .collect();
            for summon in summons {
                self.units[summon].enemy_state.summon_owner = None;
                self.units[summon].hp = 0;
                self.units[summon].departed = true;
            }
        }
        if self.is_official_enemy_id(target, "5022010") {
            self.evil_lotus_on_bud_defeated(target);
        }
        if self.is_party_unit(actor) && self.units[actor].evil_lotus_happiness_stacks > 0 {
            self.evil_lotus_on_ally_attack(actor);
        }
        self.evil_lotus_on_enemy_defeated();
        self.notify_zandar_phase2_defeat(1);
        self.refresh_bronya_weakness_lock();
        self.refresh_moon_rage_countdown();
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.on_enemy_defeat(self, owner, actor, target);
            }
        }
    }

    fn on_ally_unit_defeated(&mut self, actor: usize, target: usize) {
        self.notify_zandar_phase2_defeat(1);
        let eaters: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit]
                        .enemy_state
                        .eater_devour
                        .is_some_and(|devour| devour.victim == target)
            })
            .collect();
        for eater in eaters {
            self.release_eater_devour(eater, None);
        }
        // Svarog_ListenPlayerAllDie_Modifier: release captured ally if remaining active allies <= 1.
        let active_allies = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0 && !self.units[unit].departed)
            .count();
        if active_allies <= 1 {
            let arms: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].hp > 0
                        && self.units[unit].enemy_state.svarog_captured_ally.is_some()
                })
                .collect();
            for arm in arms {
                self.release_svarog_capture(arm, false);
            }
        }
        let ally_pp = self.units[target].ipc_performance_points;
        if ally_pp > 0
            && self.enemies().contains(&actor)
            && self.units[actor].hp > 0
            && let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
            && let EnemyPassiveKind::PerformancePoint {
                damage_per_stack_bp,
                max_stacks,
            } = kit.passive
        {
            let state = &mut self.units[actor].enemy_state;
            state.performance_points = state
                .performance_points
                .saturating_add(ally_pp)
                .min(max_stacks);
            state.performance_point_damage_bp = damage_per_stack_bp;
            state.performance_point_transferred = false;
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(target),
                Some(actor),
            );
        }
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.on_ally_defeat(self, owner);
            }
        }
    }
    pub(in crate::battle) fn clear_defeated_effects(&mut self, target: usize) {
        let state = &mut self.units[target];
        state.statuses.fill(None);
        state.summon_turn = None;
        state.countdown = None;
        state.shields.clear();
        state.shocks.clear();
        state.frozen = None;
        state.debuffs.clear();
        state.break_dots.clear();
        state.entanglement = None;
        state.lynx_response = None;
        state.skill_dots.clear();
        state.heals_over_time.clear();
        state.ipc_performance_points = 0;
        state.ipc_performance_point_bp = 0;
        state.ipc_performance_points_gained_in_attack = 0;
        state.corrosion_rally_bp = 0;
        state.corrosion_heal_per_target_bp = 0;
        state.corrosion_strongth_bonus_bp = 0;
        state.corrosion_strongth_active = false;
        state.corrosion_strongth_triggered_in_attack = false;
        state.corrosion_attack_hit_targets.clear();
        state.outrage_target = None;
        state.scholar_fire_damage_bp = 0;
        state.scholar_fire_expires_after_turn = 0;
        let deadlock_owner = state.deadlock_owner.take();
        state.deadlock_speed_bp = 0;
        state.deadlock_powerup_stacks = 0;
        state.deadlock_powerup_bp = 0;
        state.deadlock_win_bonus_bp = 0;
        state.deadlock_win_expires_after_turn = 0;
        state.invigoration = None;
        state.ally_buffs.clear();
        if let Some(claymore) = deadlock_owner {
            self.finish_claymore_deadlock(claymore, false);
        }
    }

    pub(in crate::battle) fn try_team_rescue(&mut self, attacker: usize, target: usize) -> bool {
        self.allies().any(|owner| {
            (owner == target || self.is_targetable(owner))
                && self.mechanics(owner).is_some_and(|mechanics| {
                    mechanics.prevent_team_defeat(self, owner, attacker, target)
                })
        })
    }

    pub(in crate::battle) fn try_ally_rescue(&mut self, target: usize) -> bool {
        for owner in self.allies() {
            if owner != target
                && self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
                && mechanics.prevent_ally_defeat(self, owner, target)
                && self.units[target].hp > 0
            {
                return true;
            }
        }
        false
    }
}
