//! Official enemy turn lifecycle and shared mechanic helpers (batch 3).

use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::enemy::OfficialEnemyKit;
use crate::battle::support::percentage_of;

impl Battle<'_> {
    pub(in crate::battle) fn release_eater_devour(
        &mut self,
        eater: usize,
        reward_recipient: Option<usize>,
    ) {
        let Some(devour) = self.units[eater].enemy_state.eater_devour.take() else {
            return;
        };
        self.units[eater].enemy_state.attack_bonus_bp = 0;
        self.units[eater].enemy_state.ai_flag = 1;
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(eater),
            Some(eater),
        );
        self.emit(
            EventKind::StatusExpired(StatusKind::PranaSiphon),
            Some(eater),
            Some(devour.victim),
        );
        if self.units[devour.victim].hp > 0 && devour.count > 0 && devour.max_count > 0 {
            let remaining_ratio_bp =
                devour.dirty_hp_ratio_bp * u32::from(devour.count) / u32::from(devour.max_count);
            let heal = percentage_of(self.effective_max_hp(devour.victim), remaining_ratio_bp);
            if heal > 0 {
                self.restore_hp_unmodified(eater, devour.victim, heal);
            }
        }
        if let Some(recipient) = reward_recipient
            && self.units[recipient].hp > 0
            && self.is_party_unit(recipient)
        {
            let flat_atk = percentage_of(devour.stolen_atk, devour.return_atk_ratio_bp);
            if flat_atk > 0 {
                self.apply_ally_buff_with_id(
                    eater,
                    recipient,
                    crate::battle::support::AllyBuffKind::AttackFlat,
                    flat_atk,
                    devour.return_atk_turns,
                    Some("eater_rumination_atk"),
                );
            }
        }
    }

    pub(in crate::battle) fn on_eater_attacked_by_ally(&mut self, eater: usize, attacker: usize) {
        let Some(mut devour) = self.units[eater].enemy_state.eater_devour else {
            return;
        };
        if devour.count == 0 || devour.max_count == 0 {
            return;
        }
        devour.count -= 1;
        let new_atk_buff_bp =
            devour.atk_buff_bp * u32::from(devour.count) / u32::from(devour.max_count);
        self.units[eater].enemy_state.eater_devour = Some(devour);
        self.units[eater].enemy_state.attack_bonus_bp = new_atk_buff_bp;
        // Restore 1/max_count of DirtyHP to victim.
        if self.units[devour.victim].hp > 0 {
            let step_ratio_bp = devour.dirty_hp_ratio_bp / u32::from(devour.max_count);
            let base_max = self.plan.units[devour.victim].stats.hp;
            let heal = percentage_of(base_max, step_ratio_bp);
            if heal > 0 {
                self.restore_hp_unmodified(eater, devour.victim, heal);
            }
        }
        if devour.count == 0 {
            let recipient = self.memosprite_owner(attacker).unwrap_or(attacker);
            self.release_eater_devour(eater, Some(recipient));
        }
    }

    pub(in crate::battle) fn active_beacon_charge(&self) -> Option<(usize, u8, u32)> {
        for enemy in self.enemies() {
            if self.units[enemy].hp == 0 || !self.units[enemy].enemy_state.enhanced_state {
                continue;
            }
            let layers = self.units[enemy].enemy_state.beacon_honor_layers;
            if layers == 0 {
                continue;
            }
            if let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit
                && let EnemyPassiveKind::W4ClaymoreBeacon {
                    dr_per_layer_bp, ..
                } = kit.passive
            {
                return Some((enemy, layers, dr_per_layer_bp));
            }
        }
        None
    }

    pub(in crate::battle) fn sync_beacon_charge_buffs(&mut self, beacon: usize) {
        let dr_per_layer_bp = match &self.plan.units[beacon].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::W4ClaymoreBeacon {
                    dr_per_layer_bp, ..
                } => dr_per_layer_bp,
                _ => return,
            },
            _ => return,
        };
        let layers = self.units[beacon].enemy_state.beacon_honor_layers;
        let dr_bp = u32::from(layers).saturating_mul(dr_per_layer_bp);
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp > 0 {
                self.units[enemy].enemy_state.toughness_locked = layers > 0;
                self.units[enemy].enemy_state.beacon_enhanced_dr_bp = dr_bp;
            }
        }
    }

    pub(in crate::battle) fn clear_beacon_charge_state(&mut self, beacon: usize) {
        let had_charge = self.units[beacon].enemy_state.enhanced_state
            || self.units[beacon].enemy_state.beacon_honor_layers > 0;
        self.units[beacon].enemy_state.enhanced_state = false;
        self.units[beacon].enemy_state.beacon_honor_layers = 0;
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            self.units[enemy].enemy_state.toughness_locked = false;
            self.units[enemy].enemy_state.beacon_enhanced_dr_bp = 0;
        }
        if had_charge {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(beacon),
                Some(beacon),
            );
        }
    }

    pub(in crate::battle) fn clear_beacon_effects_if_source(&mut self, dead_enemy: usize) {
        if matches!(
            &self.plan.units[dead_enemy].kit,
            Kit::OfficialEnemy(kit)
                if matches!(kit.passive, EnemyPassiveKind::W4ClaymoreBeacon { .. })
        ) {
            self.clear_beacon_charge_state(dead_enemy);
        }
    }

    pub(in crate::battle) fn on_beacon_attacked_by_ally(&mut self, beacon: usize) {
        if self.units[beacon].hp == 0
            || !self.units[beacon].enemy_state.enhanced_state
            || self.units[beacon].enemy_state.beacon_honor_layers == 0
        {
            return;
        }
        let (defeated_vuln_bp, defeated_turns, self_delay_bp) = match &self.plan.units[beacon].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::W4ClaymoreBeacon {
                    defeated_vuln_bp,
                    defeated_turns,
                    self_delay_bp,
                    ..
                } => (defeated_vuln_bp, defeated_turns, self_delay_bp),
                _ => return,
            },
            _ => return,
        };
        self.units[beacon].enemy_state.beacon_honor_layers -= 1;
        if self.units[beacon].enemy_state.beacon_honor_layers > 0 {
            self.sync_beacon_charge_buffs(beacon);
            return;
        }
        // Honor reached 0 -> SkillP01_InsertAbility:
        // Dispel control debuffs on self, reset AIFlag=1, delay self 50%, clear Charge/Enhanced/Protect_Weakness,
        // and apply Defeated (+100% Vulnerability, 2 turns) to all living enemies.
        self.units[beacon].frozen = None;
        self.units[beacon].entanglement = None;
        self.units[beacon]
            .debuffs
            .retain(|status| !status.kind.is_control());
        self.units[beacon].enemy_state.ai_flag = 1;
        self.clear_beacon_charge_state(beacon);
        if self_delay_bp > 0 {
            self.delay_action(beacon, beacon, self_delay_bp);
        }
        let living_enemies: Vec<_> = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for enemy in living_enemies {
            self.apply_vulnerability(beacon, enemy, defeated_vuln_bp, defeated_turns);
        }
    }

    pub(in crate::battle) fn notify_beacon_enemy_attacked_party(&mut self) {
        let beacons: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.enhanced_state
                    && !self.units[unit].enemy_state.beacon_in_skill04
                    && self.units[unit].enemy_state.beacon_honor_layers > 0
                    && self.units[unit].enemy_state.beacon_honor_layers
                        < self.units[unit].enemy_state.beacon_max_honor_layers
            })
            .collect();
        for beacon in beacons {
            self.units[beacon].enemy_state.beacon_honor_layers = self.units[beacon]
                .enemy_state
                .beacon_honor_layers
                .saturating_add(1)
                .min(self.units[beacon].enemy_state.beacon_max_honor_layers);
            self.sync_beacon_charge_buffs(beacon);
        }
    }

    pub(in crate::battle) fn spawn_xp_elite_split_clones(
        &mut self,
        dead_enemy: usize,
        clone_enemy_id: &str,
        hp_ratio_bp: u32,
        stance_ratio_bp: u32,
        delays_bp: [u32; 2],
        punchline_gain: u32,
    ) {
        let living = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .count();
        let to_spawn = 2_usize.min(5_usize.saturating_sub(living));
        let owner_root = self.units[dead_enemy]
            .enemy_state
            .summon_owner
            .unwrap_or(dead_enemy);
        let owner_prefix = format!("{}:summon:", self.plan.units[owner_root].id);
        let candidates: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != dead_enemy
                    && self.units[unit].enemy_state.dormant_summon
                    && self.units[unit].hp == 0
                    && self.plan.units[unit].id.starts_with(&owner_prefix)
                    && self.is_official_enemy_id(unit, clone_enemy_id)
            })
            .take(to_spawn)
            .collect();
        for (spawn_idx, slot) in candidates.into_iter().enumerate() {
            let delay_bp = delays_bp[spawn_idx];
            self.activate_dormant_summon(dead_enemy, slot, false, Some(delay_bp));
            self.units[slot].enemy_state.summon_owner = Some(owner_root);
            // InitHP_LV1/LV2: LoseHPByRatio(1 - hp_ratio), ReduceStanceRatio(1 - stance_ratio), AIFlag = 7.
            let max_hp = self.plan.units[slot].stats.hp;
            let init_hp = percentage_of(max_hp, hp_ratio_bp).max(1);
            let max_tough = self.plan.units[slot].kit.max_toughness();
            let init_tough =
                u16::try_from(u32::from(max_tough) * stance_ratio_bp / 10_000).unwrap_or(max_tough);
            self.units[slot].hp = init_hp;
            self.units[slot].toughness = init_tough.max(1);
            self.units[slot].enemy_state.ai_flag = 7;
        }
        if punchline_gain > 0 {
            self.grant_punchline_from_enemy(dead_enemy, punchline_gain);
        }
    }

    pub(in crate::battle) fn summon_official_enemies(
        &mut self,
        actor: usize,
        count: u8,
        inherit_current_hp: bool,
        delay_ratios_bp: &[u32],
    ) {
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
        for (spawn_idx, slot) in candidates.into_iter().enumerate() {
            let delay_ratio_bp = delay_ratios_bp.get(spawn_idx).copied();
            self.activate_dormant_summon(actor, slot, inherit_current_hp, delay_ratio_bp);
        }
    }

    pub(in crate::battle) fn summon_team_leader_grunts(
        &mut self,
        actor: usize,
        grunt_a_delay_bp: u32,
        grunt_b_delay_bp: u32,
        damage_per_stack_bp: u32,
    ) {
        // 8033010 Skill05 团建: summons 1x 8032010 (0.5 AV), 1x 8032020 (1.0 AV), and a 50/50 3rd grunt
        // (8032020 @ 1.0 AV or 8032010 @ 0.5 AV), up to the 5-enemy field cap.
        let third_is_security = self.random_index(2) == 0;
        let desired = [
            ("8032010", grunt_a_delay_bp),
            ("8032020", grunt_b_delay_bp),
            if third_is_security {
                ("8032020", grunt_b_delay_bp)
            } else {
                ("8032010", grunt_a_delay_bp)
            },
        ];
        for (enemy_id, delay_bp) in desired {
            let living = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .count();
            if living >= 5 {
                break;
            }
            let slot = self
                .enemies()
                .find(|&unit| {
                    unit != actor
                        && self.units[unit].enemy_state.dormant_summon
                        && self.units[unit].hp == 0
                        && self.is_official_enemy_id(unit, enemy_id)
                })
                .or_else(|| {
                    self.enemies().find(|&unit| {
                        unit != actor
                            && self.units[unit].enemy_state.dormant_summon
                            && self.units[unit].hp == 0
                    })
                });
            if let Some(slot) = slot {
                self.activate_dormant_summon(actor, slot, false, Some(delay_bp));
            }
        }
        // Grant 1 Performance Point (Monster_Company_Coin) to all living IPC Grunt teammates without one.
        let grunts: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != actor
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.performance_points == 0
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit)
                            if matches!(
                                kit.passive,
                                EnemyPassiveKind::PerformancePoint { max_stacks: 1, .. }
                            )
                    )
            })
            .collect();
        for grunt in grunts {
            let state = &mut self.units[grunt].enemy_state;
            state.performance_points = 1;
            state.performance_point_damage_bp = damage_per_stack_bp;
            state.performance_point_transferred = false;
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(grunt),
            );
        }
    }

    pub(in crate::battle) fn resolve_team_leader_appraisal(&mut self, actor: usize) {
        let (damage_per_stack_bp, max_stacks) = match &self.plan.units[actor].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::PerformancePoint {
                    damage_per_stack_bp,
                    max_stacks,
                } => (damage_per_stack_bp, max_stacks),
                _ => return,
            },
            _ => return,
        };
        let donors: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != actor
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.performance_points > 0
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit)
                            if matches!(
                                kit.passive,
                                EnemyPassiveKind::PerformancePoint { max_stacks: 1, .. }
                            )
                    )
            })
            .collect();
        let mut absorbed = 0_u8;
        for donor in donors {
            let donor_state = &mut self.units[donor].enemy_state;
            donor_state.performance_points = 0;
            donor_state.performance_point_damage_bp = 0;
            absorbed = absorbed.saturating_add(1);
            if !donor_state.enhanced_state && donor_state.total_damage_bonus_bp() == 0 {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(donor),
                );
            }
        }
        if absorbed > 0 {
            let state = &mut self.units[actor].enemy_state;
            state.performance_points = state
                .performance_points
                .saturating_add(absorbed)
                .min(max_stacks);
            state.performance_point_damage_bp = damage_per_stack_bp;
            state.performance_point_transferred = false;
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
    }

    pub(in crate::battle) fn refresh_shape_shifter_draining_hit(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 || !self.units[enemy].enemy_state.enhanced_state {
                continue;
            }
            let is_draining = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, EnemyPassiveKind::DrainingHit { .. })
            );
            if !is_draining {
                continue;
            }
            let any_rebirth_teammate = self.enemies().any(|unit| {
                unit != enemy
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.has_rebirth()
            });
            if !any_rebirth_teammate {
                self.units[enemy].enemy_state.enhanced_state = false;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(enemy),
                    Some(enemy),
                );
            }
        }
    }

    pub(in crate::battle) fn grant_ally_performance_points(
        &mut self,
        source: usize,
        recipient: usize,
        stacks: u8,
        per_stack_bp: u32,
    ) {
        if stacks == 0 || self.units[recipient].hp == 0 || !self.allies().contains(&recipient) {
            return;
        }
        let state = &mut self.units[recipient];
        state.ipc_performance_points = state.ipc_performance_points.saturating_add(stacks).min(3);
        state.ipc_performance_point_bp = per_stack_bp;
        state.ipc_performance_points_gained_in_attack = state
            .ipc_performance_points_gained_in_attack
            .saturating_add(stacks)
            .min(3);
        self.emit(
            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
            Some(source),
            Some(recipient),
        );
    }

    pub(in crate::battle) fn consume_ally_performance_points_after_attack(&mut self, actor: usize) {
        let state = &mut self.units[actor];
        let carry_over = std::mem::take(&mut state.ipc_performance_points_gained_in_attack).min(3);
        if state.ipc_performance_points == 0 {
            return;
        }
        if carry_over > 0 {
            state.ipc_performance_points = carry_over;
        } else {
            state.ipc_performance_points = 0;
            state.ipc_performance_point_bp = 0;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
    }

    pub(in crate::battle) fn begin_ally_corrosion_attack(&mut self, actor: usize) {
        let state = &mut self.units[actor];
        state.corrosion_attack_hit_targets.clear();
        if state.corrosion_strongth_active {
            state.corrosion_strongth_triggered_in_attack = true;
        }
    }

    pub(in crate::battle) fn finish_ally_corrosion_attack(&mut self, actor: usize) {
        if self.units[actor].corrosion_strongth_triggered_in_attack {
            self.units[actor].corrosion_strongth_active = false;
            self.units[actor].corrosion_strongth_triggered_in_attack = false;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        let hit_count = self.units[actor].corrosion_attack_hit_targets.len() as u32;
        self.units[actor].corrosion_attack_hit_targets.clear();
        if hit_count > 0 && self.units[actor].hp > 0 && self.units[actor].corrosion_rally_bp > 0 {
            let max_hp = self.effective_max_hp(actor);
            let current_hp = self.units[actor].hp;
            let rally_hp = percentage_of(max_hp, self.units[actor].corrosion_rally_bp);
            let gap_hp = rally_hp.saturating_sub(current_hp);
            if gap_hp > 0 {
                let per_target_bp = self.units[actor].corrosion_heal_per_target_bp;
                let heal_ratio_bp = hit_count.saturating_mul(per_target_bp).min(10_000);
                let raw_heal = percentage_of(gap_hp, heal_ratio_bp).min(gap_hp);
                if raw_heal > 0 {
                    self.heal_unit(actor, actor, raw_heal);
                }
            }
        }
        if self.units[actor].hp > 0 && self.units[actor].deadlock_owner.is_some() {
            self.units[actor].deadlock_powerup_stacks =
                self.units[actor].deadlock_powerup_stacks.saturating_add(1);
        }
    }

    pub(in crate::battle) fn apply_black_tide_corrosion(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        hp_before: &[(usize, u32)],
    ) {
        let EnemyPassiveKind::BlackTideCorrosion {
            transfer_ratio_bp,
            heal_per_target_bp,
            strongth_damage_bonus_bp,
        } = kit.passive
        else {
            return;
        };
        self.apply_corrosion_with_params(
            actor,
            hp_before,
            transfer_ratio_bp,
            heal_per_target_bp,
            strongth_damage_bonus_bp,
        );
    }

    pub(in crate::battle) fn apply_corrosion_with_params(
        &mut self,
        actor: usize,
        hp_before: &[(usize, u32)],
        transfer_ratio_bp: u32,
        heal_per_target_bp: u32,
        strongth_damage_bonus_bp: u32,
    ) {
        for &(target, before_hp) in hp_before {
            let after_hp = self.units[target].hp;
            if after_hp == 0 || after_hp >= before_hp {
                continue;
            }
            let max_hp = self.effective_max_hp(target);
            if max_hp == 0 {
                continue;
            }
            let before_bp =
                u32::try_from(u64::from(before_hp) * 10_000 / u64::from(max_hp)).unwrap_or(10_000);
            let after_bp =
                u32::try_from(u64::from(after_hp) * 10_000 / u64::from(max_hp)).unwrap_or(10_000);
            if after_bp >= before_bp {
                continue;
            }
            let keep_bp = 10_000_u32.saturating_sub(transfer_ratio_bp);
            let state = &mut self.units[target];
            let new_rally_bp = if state.corrosion_rally_bp > 0 {
                let loss_bp = before_bp - after_bp;
                let drop_bp = u32::try_from(u64::from(keep_bp) * u64::from(loss_bp) / 10_000)
                    .unwrap_or(loss_bp);
                state
                    .corrosion_rally_bp
                    .saturating_sub(drop_bp)
                    .max(after_bp.saturating_add(1))
                    .min(10_000)
            } else {
                let blended = (u64::from(keep_bp) * u64::from(after_bp)
                    + u64::from(transfer_ratio_bp) * u64::from(before_bp))
                    / 10_000;
                u32::try_from(blended)
                    .unwrap_or(10_000)
                    .max(after_bp.saturating_add(1))
                    .min(10_000)
            };
            state.corrosion_rally_bp = new_rally_bp;
            state.corrosion_heal_per_target_bp = heal_per_target_bp;
            state.corrosion_strongth_bonus_bp = strongth_damage_bonus_bp;
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(actor),
                Some(target),
            );
        }
    }
}
