//! Apocalyptic Shadow Penacony boss wave-start and lifecycle hook helpers.

use crate::{
    EventKind, StatusKind,
    battle::{Battle, Kit, enemy::EnemyPassiveKind, resolve::gauge_for, support::percentage_of},
};

use super::Passive;

impl Battle<'_> {
    pub(in crate::battle) fn init_as_penacony_wave(&mut self, boss: usize, passive: Passive) {
        match passive {
            Passive::BanacademicBoss { .. } => {
                for id in ["3002022", "3002012", "3003015", "3002042"] {
                    self.summon_specific_enemy(boss, id, None);
                }
            }
            Passive::ArgentiBoss { .. } => {
                self.units[boss].enemy_state.as_argenti_stance = 1;
            }
            Passive::SundayBoss { .. } => {
                for _ in 0..4 {
                    self.summon_specific_enemy(boss, "3022011", None);
                }
            }
            Passive::AventurineBoss {
                p1_points,
                p1_dice_pool,
                ..
            } => {
                self.units[boss].enemy_state.as_boss_points = p1_points;
                self.units[boss].enemy_state.as_party_points = 0;
                self.units[boss].enemy_state.as_dice_remaining = p1_dice_pool;
                self.as_aventurine_refill_dice(boss);
                self.as_aventurine_refresh_points_state(boss);
            }
            _ => {}
        }
    }

    pub(in crate::battle) fn as_penacony_on_weakness_broken(
        &mut self,
        actor: usize,
        target: usize,
    ) -> bool {
        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsPenacony(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        match passive {
            Passive::BanacademicBoss {
                broken_vuln_bp,
                break_delay_bp,
                ..
            } => {
                self.as_apply_steadfast_break(actor, target, broken_vuln_bp, break_delay_bp);
                let staff: Vec<_> = self
                    .enemies()
                    .filter(|&u| u != target && self.units[u].hp > 0 && self.units[u].toughness > 0)
                    .collect();
                for member in staff {
                    self.set_toughness(actor, member, 0);
                }
                true
            }
            Passive::BanacademicStaff {
                staff_kind,
                reward_param_bp,
                ..
            } => {
                if self.units[target].enemy_state.enhanced_state {
                    self.as_banacademic_flip_to_break_channel(
                        actor,
                        target,
                        staff_kind,
                        reward_param_bp,
                    );
                }
                true
            }
            Passive::ArgentiBoss {
                broken_vuln_bp,
                break_delay_bp,
                ..
            }
            | Passive::AventurineBoss {
                broken_vuln_bp,
                break_delay_bp,
                ..
            } => {
                self.as_apply_steadfast_break(actor, target, broken_vuln_bp, break_delay_bp);
                true
            }
            Passive::SundayBoss {
                broken_vuln_bp,
                break_delay_bp,
                ..
            } => {
                if self.units[target].enemy_state.toughness_layers_remaining > 1 {
                    self.units[target].enemy_state.toughness_layers_remaining -= 1;
                    let max_t = self.plan.units[target].kit.max_toughness();
                    self.set_toughness(actor, target, max_t);
                    self.grant_sunday_team_shield(target, 1_500);
                    return true;
                }
                self.grant_sunday_team_shield(target, 1_500);
                self.as_apply_steadfast_break(actor, target, broken_vuln_bp, break_delay_bp);
                true
            }
            Passive::SundayEcho {
                break_boss_toughness,
            } => {
                if let Some(boss) = self.units[target].enemy_state.summon_owner
                    && self.units[boss].hp > 0
                    && self.units[boss].toughness > 0
                {
                    let next_t = self.units[boss]
                        .toughness
                        .saturating_sub(break_boss_toughness);
                    self.set_toughness(actor, boss, next_t);
                    if next_t == 0 {
                        self.on_enemy_weakness_broken(actor, boss);
                    }
                }
                true
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn as_penacony_on_break_recovered(&mut self, actor: usize) -> bool {
        let passive = match &self.plan.units[actor].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsPenacony(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        match passive {
            Passive::BanacademicBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            }
            | Passive::ArgentiBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                self.as_restore_steadfast(actor, steadfast_dr_bp, broken_vuln_bp);
                if matches!(passive, Passive::ArgentiBoss { .. }) {
                    self.as_argenti_refresh_crowd_buff(actor);
                }
                true
            }
            Passive::SundayBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                stance_layers,
                ..
            } => {
                self.as_restore_steadfast(actor, steadfast_dr_bp, broken_vuln_bp);
                self.units[actor].enemy_state.toughness_layers_remaining = stance_layers;
                true
            }
            Passive::AventurineBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                self.as_restore_steadfast(actor, steadfast_dr_bp, broken_vuln_bp);
                self.as_aventurine_refresh_points_state(actor);
                true
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn as_penacony_on_defeated(
        &mut self,
        dead: usize,
        killer: usize,
    ) -> bool {
        let passive = match &self.plan.units[dead].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsPenacony(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        match passive {
            Passive::BanacademicBoss { .. }
            | Passive::SundayBoss { .. }
            | Passive::ArgentiBoss { .. }
            | Passive::AventurineBoss { .. } => {
                self.as_dismiss_owned_summons(dead);
                true
            }
            Passive::ArgentiStatue {
                statue_kind,
                death_param_bp,
                death_toughness,
            } => {
                let soulfreed = self.units[dead].enemy_state.enhanced_state;
                if let Some(boss) = self.units[dead].enemy_state.summon_owner
                    && self.units[boss].hp > 0
                {
                    if statue_kind == 1 {
                        let dmg = percentage_of(self.effective_max_hp(boss), death_param_bp);
                        self.units[boss].hp = self.units[boss].hp.saturating_sub(dmg);
                        if self.units[boss].toughness > 0 {
                            let next_t = self.units[boss].toughness.saturating_sub(death_toughness);
                            self.set_toughness(killer, boss, next_t);
                            if next_t == 0 {
                                self.on_enemy_weakness_broken(killer, boss);
                            }
                        }
                    } else if statue_kind == 2 {
                        self.grant_sunday_team_shield(dead, death_param_bp);
                    }
                    if soulfreed || statue_kind == 3 {
                        self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                            .enemy_state
                            .incoming_vulnerability_bp
                            .saturating_add(500);
                    }
                    self.as_argenti_refresh_crowd_buff(boss);
                }
                true
            }
            Passive::AventurineDice {
                double_luck,
                death_boss_toughness,
                death_boss_hp_bp,
            } => {
                let Some(boss) = self.units[dead].enemy_state.summon_owner else {
                    return true;
                };
                if self.units[boss].hp == 0 {
                    return true;
                }
                if double_luck {
                    let cur = self.units[boss].enemy_state.as_party_points.max(10);
                    self.units[boss].enemy_state.as_party_points = cur.saturating_mul(2);
                } else {
                    self.units[boss].enemy_state.as_party_points = self.units[boss]
                        .enemy_state
                        .as_party_points
                        .saturating_add(17);
                }
                self.as_aventurine_refresh_points_state(boss);
                let hp_loss = percentage_of(self.effective_max_hp(boss), death_boss_hp_bp);
                self.units[boss].hp = self.units[boss].hp.saturating_sub(hp_loss).max(1);
                if self.units[boss].toughness > 0 {
                    let next_t = self.units[boss]
                        .toughness
                        .saturating_sub(death_boss_toughness);
                    self.set_toughness(killer, boss, next_t);
                    if next_t == 0 {
                        self.on_enemy_weakness_broken(killer, boss);
                    }
                }
                self.as_aventurine_refill_dice(boss);
                true
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn as_penacony_on_phase_changed(
        &mut self,
        target: usize,
        _new_phase: u8,
    ) -> bool {
        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsPenacony(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        match passive {
            Passive::BanacademicBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                self.as_restore_steadfast(target, steadfast_dr_bp, broken_vuln_bp);
                true
            }
            Passive::ArgentiBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                self.as_restore_steadfast(target, steadfast_dr_bp, broken_vuln_bp);
                self.units[target].enemy_state.as_argenti_stance = 1;
                self.units[target].enemy_state.as_argenti_laurels = 0;
                self.as_argenti_refresh_crowd_buff(target);
                true
            }
            Passive::SundayBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                stance_layers,
                ..
            } => {
                self.as_restore_steadfast(target, steadfast_dr_bp, broken_vuln_bp);
                self.units[target].enemy_state.toughness_layers_remaining = stance_layers;
                self.units[target].enemy_state.aux_counter = 7;
                true
            }
            Passive::AventurineBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                p2_points,
                p2_dice_pool,
                ..
            } => {
                self.as_restore_steadfast(target, steadfast_dr_bp, broken_vuln_bp);
                self.units[target].enemy_state.as_boss_points = p2_points;
                self.units[target].enemy_state.as_party_points = 0;
                self.units[target].enemy_state.as_dice_remaining = p2_dice_pool;
                self.as_aventurine_refill_dice(target);
                self.as_aventurine_refresh_points_state(target);
                true
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn as_penacony_on_attacked_by_ally(
        &mut self,
        attacker: usize,
        attacked_enemies: &[usize],
    ) {
        for &enemy in attacked_enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let passive = match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AsPenacony(p) => p,
                    _ => continue,
                },
                _ => continue,
            };
            if let Passive::BanacademicStaff {
                staff_kind,
                hit_threshold,
                reward_param_bp,
            } = passive
            {
                if self.units[enemy].enemy_state.enhanced_state {
                    self.units[enemy].enemy_state.aux_counter =
                        self.units[enemy].enemy_state.aux_counter.saturating_add(1);
                    if self.units[enemy].enemy_state.aux_counter >= hit_threshold {
                        self.set_toughness(attacker, enemy, 0);
                        self.as_banacademic_flip_to_break_channel(
                            attacker,
                            enemy,
                            staff_kind,
                            reward_param_bp,
                        );
                    }
                } else if let Some(boss) = self.units[enemy].enemy_state.summon_owner
                    && self.units[boss].hp > 0
                    && self.units[boss].toughness > 0
                {
                    let all_broken = self.enemies().all(|u| {
                        u == boss || self.units[u].hp == 0 || self.units[u].toughness == 0
                    });
                    if all_broken
                        && let Kit::OfficialEnemy(bkit) = &self.plan.units[boss].kit
                        && let EnemyPassiveKind::AsPenacony(Passive::BanacademicBoss {
                            all_broken_hit_toughness,
                            ..
                        }) = bkit.passive
                    {
                        let next_t = self.units[boss]
                            .toughness
                            .saturating_sub(all_broken_hit_toughness);
                        self.set_toughness(attacker, boss, next_t);
                        if next_t == 0 {
                            self.on_enemy_weakness_broken(attacker, boss);
                        }
                    }
                }
            }
        }
    }

    pub(in crate::battle) fn as_apply_steadfast_break(
        &mut self,
        actor: usize,
        boss: usize,
        broken_vuln_bp: u32,
        break_delay_bp: u16,
    ) {
        let state = &mut self.units[boss].enemy_state;
        state.damage_reduction_bp = 0;
        if !state.as_region_broken_vuln_active {
            state.as_region_broken_vuln_active = true;
            state.incoming_vulnerability_bp = state
                .incoming_vulnerability_bp
                .saturating_add(broken_vuln_bp);
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(actor),
                Some(boss),
            );
        }
        if self.units[boss].hp > 0 && break_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(break_delay_bp));
            self.shift_gauge(actor, boss, delayed, false);
        }
        self.as_grant_break_party_reward(boss);
    }

    pub(in crate::battle) fn as_restore_steadfast(
        &mut self,
        boss: usize,
        steadfast_dr_bp: u32,
        broken_vuln_bp: u32,
    ) {
        let state = &mut self.units[boss].enemy_state;
        state.damage_reduction_bp = steadfast_dr_bp;
        if state.as_region_broken_vuln_active {
            state.as_region_broken_vuln_active = false;
            state.incoming_vulnerability_bp = state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
            self.emit(
                EventKind::StatusExpired(StatusKind::Vulnerability),
                Some(boss),
                Some(boss),
            );
        }
    }

    pub(in crate::battle) fn as_dismiss_owned_summons(&mut self, boss: usize) {
        let owned: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != boss
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(boss)
            })
            .collect();
        for unit in owned {
            self.units[unit].enemy_state.summon_owner = None;
            self.units[unit].hp = 0;
            self.units[unit].departed = true;
            self.units[unit].enemy_state.dormant_summon = true;
        }
    }

    fn as_banacademic_flip_to_break_channel(
        &mut self,
        attacker: usize,
        staff: usize,
        staff_kind: u8,
        reward_param_bp: u32,
    ) {
        self.units[staff].enemy_state.enhanced_state = false;
        self.units[staff].enemy_state.aux_counter = 0;
        match staff_kind {
            0 => {
                let cap = self.skill_point_cap();
                self.skill_points = self.skill_points.saturating_add(2).min(cap);
            }
            1 => {
                if let Some(ally) = self.allies().find(|&u| self.units[u].hp > 0) {
                    let gain = percentage_of(self.energy_capacity_milli(ally), reward_param_bp);
                    self.restore_energy_flat(staff, ally, gain);
                }
            }
            2 => {
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(staff),
                    Some(attacker),
                );
            }
            _ => {
                let delta = gauge_for(u16::try_from(reward_param_bp).unwrap_or(2_000));
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
                    .collect();
                for ally in allies {
                    let next = self.units[ally].gauge_quanta.saturating_sub(delta);
                    self.shift_gauge(staff, ally, next, true);
                }
            }
        }
        if let Some(boss) = self.units[staff].enemy_state.summon_owner
            && self.units[boss].hp > 0
            && self.units[boss].toughness > 0
            && let Kit::OfficialEnemy(bkit) = &self.plan.units[boss].kit
            && let EnemyPassiveKind::AsPenacony(Passive::BanacademicBoss {
                channel_flip_toughness,
                ..
            }) = bkit.passive
        {
            let next_t = self.units[boss]
                .toughness
                .saturating_sub(channel_flip_toughness);
            self.set_toughness(attacker, boss, next_t);
            if next_t == 0 {
                self.on_enemy_weakness_broken(attacker, boss);
            }
        }
    }

    pub(super) fn as_argenti_refresh_crowd_buff(&mut self, boss: usize) {
        let (steadfast_dr_bp, crowd_dr_per_ally_bp, crowd_dmg_per_ally_bp) =
            match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AsPenacony(Passive::ArgentiBoss {
                        steadfast_dr_bp,
                        crowd_dr_per_ally_bp,
                        crowd_dmg_per_ally_bp,
                        ..
                    }) => (steadfast_dr_bp, crowd_dr_per_ally_bp, crowd_dmg_per_ally_bp),
                    _ => return,
                },
                _ => return,
            };
        let others = u32::try_from(
            self.enemies()
                .filter(|&u| u != boss && self.units[u].hp > 0)
                .count(),
        )
        .unwrap_or(0);
        let base_dr = if self.units[boss].enemy_state.as_region_broken_vuln_active {
            0
        } else {
            steadfast_dr_bp
        };
        self.units[boss].enemy_state.damage_reduction_bp = base_dr
            .saturating_add(crowd_dr_per_ally_bp.saturating_mul(others))
            .min(9_000);
        self.units[boss].enemy_state.enhanced_damage_bonus_bp =
            crowd_dmg_per_ally_bp.saturating_mul(others);
    }

    pub(super) fn as_sunday_recover_echoes(&mut self, boss: usize) {
        let echoes: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != boss
                    && self.units[u].hp > 0
                    && self.units[u].toughness == 0
                    && self.is_official_enemy_id(u, "3022011")
            })
            .collect();
        for echo in echoes {
            let max_t = self.plan.units[echo].kit.max_toughness();
            self.set_toughness(boss, echo, max_t);
        }
    }

    pub(super) fn as_aventurine_refill_dice(&mut self, boss: usize) {
        let alive = self
            .enemies()
            .filter(|&u| {
                u != boss
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(boss)
            })
            .count();
        let need = 4usize.saturating_sub(alive);
        let phase2 = self.units[boss].enemy_state.boss_phase >= 2;
        for _ in 0..need {
            if self.units[boss].enemy_state.as_dice_remaining == 0 {
                break;
            }
            self.units[boss].enemy_state.as_dice_remaining -= 1;
            let id = if phase2
                && self.units[boss]
                    .enemy_state
                    .as_dice_remaining
                    .is_multiple_of(3)
            {
                "8032034"
            } else {
                "8032033"
            };
            self.summon_specific_enemy(boss, id, None);
        }
    }

    pub(super) fn as_aventurine_refresh_points_state(&mut self, boss: usize) {
        let (steadfast_dr_bp, points_dr_bp, points_vuln_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsPenacony(Passive::AventurineBoss {
                    steadfast_dr_bp,
                    points_dr_bp,
                    points_vuln_bp,
                    ..
                }) => (steadfast_dr_bp, points_dr_bp, points_vuln_bp),
                _ => return,
            },
            _ => return,
        };
        let party_pts = self.units[boss].enemy_state.as_party_points;
        let boss_pts = self.units[boss].enemy_state.as_boss_points;
        let enough = party_pts >= boss_pts;
        let st = &mut self.units[boss].enemy_state;
        st.toughness_locked = !enough;
        let base_dr = if st.as_region_broken_vuln_active {
            0
        } else {
            steadfast_dr_bp
        };
        st.damage_reduction_bp = if enough {
            base_dr
        } else {
            base_dr.saturating_add(points_dr_bp).min(9_000)
        };
        if enough && !st.aux_flag {
            st.aux_flag = true;
            st.incoming_vulnerability_bp =
                st.incoming_vulnerability_bp.saturating_add(points_vuln_bp);
        } else if !enough && st.aux_flag {
            st.aux_flag = false;
            st.incoming_vulnerability_bp =
                st.incoming_vulnerability_bp.saturating_sub(points_vuln_bp);
        }
    }
}
