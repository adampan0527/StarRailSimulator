//! Apocalyptic Shadow Hoolay solo-duel and bloodthirst helpers.

use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

use crate::battle::resolve::gauge_for;

impl Battle<'_> {
    pub(in crate::battle) fn as_hoolay_init_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "2032010", None);
        self.summon_specific_enemy(boss, "2032020", None);
        self.as_hoolay_refresh_dr(boss);
    }

    pub(in crate::battle) fn as_hoolay_refresh_dr(&mut self, boss: usize) {
        if self.units[boss].hp == 0 {
            return;
        }
        let (steadfast_dr_bp, rage_dr_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    steadfast_dr_bp,
                    rage_dr_bp,
                    ..
                } => (steadfast_dr_bp, rage_dr_bp),
                _ => return,
            },
            _ => return,
        };
        let mut remaining = 10_000_u32;
        if !self.units[boss].enemy_state.as_hoolay_steadfast_broken {
            remaining = remaining * 10_000_u32.saturating_sub(steadfast_dr_bp) / 10_000;
        }
        if self.units[boss].enemy_state.moon_rage {
            remaining = remaining * 10_000_u32.saturating_sub(rage_dr_bp) / 10_000;
        }
        self.units[boss].enemy_state.damage_reduction_bp = 10_000_u32.saturating_sub(remaining);
    }

    pub(in crate::battle) fn as_hoolay_on_enemy_attack(&mut self) {
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2034014"))
        else {
            return;
        };
        self.as_hoolay_add_bloodthirst(boss, 1);
    }

    pub(in crate::battle) fn as_hoolay_add_bloodthirst(&mut self, boss: usize, amount: u8) {
        if self.units[boss].hp == 0 || self.units[boss].enemy_state.moon_rage {
            return;
        }
        let (p1_thresh, p2_thresh, max_fury) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    p1_bloodthirst_threshold,
                    p2_bloodthirst_threshold,
                    max_fury,
                    ..
                } => (p1_bloodthirst_threshold, p2_bloodthirst_threshold, max_fury),
                _ => return,
            },
            _ => return,
        };
        let threshold = if self.units[boss].enemy_state.boss_phase >= 2 {
            p2_thresh
        } else {
            p1_thresh
        };
        let stacks = self.units[boss]
            .enemy_state
            .as_hoolay_bloodthirst
            .saturating_add(amount);
        self.units[boss].enemy_state.as_hoolay_bloodthirst = stacks;
        if stacks >= threshold {
            let st = &mut self.units[boss].enemy_state;
            st.as_hoolay_bloodthirst = 0;
            st.moon_rage = true;
            st.toughness_locked = false;
            st.as_hoolay_fury = max_fury;
            st.ai_flag = 0; // Immediate next action: Skill08 孤战
            self.as_hoolay_refresh_dr(boss);
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(boss),
                Some(boss),
            );
            self.advance(boss, 10_000);
        }
    }

    pub(in crate::battle) fn as_hoolay_enter_solo_duel(
        &mut self,
        boss: usize,
        element: Element,
        multiplier_bp: u32,
    ) {
        let (duel_dmg_bp, fervor_dmg_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    duel_damage_bonus_bp,
                    fervor_dmg_bp_per_surge,
                    ..
                } => (duel_damage_bonus_bp, fervor_dmg_bp_per_surge),
                _ => return,
            },
            _ => return,
        };
        // Pick living ally with highest base attack (deterministic champion selection).
        let Some(duelist) = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0 && !self.units[unit].departed)
            .max_by_key(|&unit| self.plan.units[unit].stats.attack)
        else {
            return;
        };
        // Compute Back Against the Wall (背水一战) HP & ATK bonuses from party total.
        let (party_hp, party_atk) = self
            .allies()
            .filter(|&unit| unit != duelist && self.units[unit].hp > 0)
            .fold((0_u32, 0_u32), |(hp, atk), unit| {
                (
                    hp.saturating_add(self.plan.units[unit].stats.hp / 2),
                    atk.saturating_add(self.plan.units[unit].stats.attack / 2),
                )
            });
        self.units[duelist].as_hoolay_duel_hp_bonus = party_hp;
        self.units[duelist].as_hoolay_duel_atk_bonus = party_atk;
        if party_hp > 0 {
            self.heal_unit(boss, duelist, party_hp);
        }
        // Grant permanent Battle Fervor (战血激昂) equal to Blood Surge stacks.
        let surge_stacks = self.units[duelist].as_hoolay_blood_surge_stacks;
        if surge_stacks > 0 && fervor_dmg_bp > 0 {
            self.units[duelist].as_hoolay_battle_fervor_stacks = self.units[duelist]
                .as_hoolay_battle_fervor_stacks
                .saturating_add(surge_stacks);
        }
        // Restore 2 Skill Points for the team.
        self.skill_points = self
            .skill_points
            .saturating_add(2)
            .min(crate::fixture::SKILL_POINT_CAP);
        // Depart all other living allies and all other living enemies.
        let other_allies: Vec<_> = self
            .allies()
            .filter(|&unit| unit != duelist && self.units[unit].hp > 0)
            .collect();
        for other in other_allies {
            self.units[other].departed = true;
        }
        let other_enemies: Vec<_> = self
            .enemies()
            .filter(|&unit| unit != boss && self.units[unit].hp > 0)
            .collect();
        for other in other_enemies {
            self.units[other].departed = true;
        }
        let st = &mut self.units[boss].enemy_state;
        st.as_hoolay_duel_ally = Some(duelist);
        st.enhanced_damage_bonus_bp = duel_dmg_bp;
        // Deal Solo Duel Thunder damage to the chosen duelist.
        self.resolve_official_enemy_ratio_split_single(
            boss,
            duelist,
            element,
            &[10_000],
            multiplier_bp,
            0,
            None,
        );
    }

    pub(in crate::battle) fn as_hoolay_end_solo_duel(&mut self, boss: usize) {
        let prev_duelist = self.units[boss].enemy_state.as_hoolay_duel_ally.take();
        self.units[boss].enemy_state.enhanced_damage_bonus_bp = 0;
        if let Some(duelist) = prev_duelist {
            self.units[duelist].as_hoolay_duel_hp_bonus = 0;
            self.units[duelist].as_hoolay_duel_atk_bonus = 0;
            let max_hp = self.effective_max_hp(duelist);
            if self.units[duelist].hp > max_hp {
                self.units[duelist].hp = max_hp;
            }
        }
        // Restore all departed allies & enemies and clear Blood Surge stacks.
        let allies: Vec<_> = self.allies().collect();
        for ally in allies {
            self.units[ally].as_hoolay_blood_surge_stacks = 0;
            if self.units[ally].hp > 0 {
                self.units[ally].departed = false;
            }
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp > 0 {
                self.units[enemy].departed = false;
            }
        }
    }

    pub(in crate::battle) fn as_hoolay_exit_moon_rage(&mut self, boss: usize) {
        let was_raging = self.units[boss].enemy_state.moon_rage;
        self.as_hoolay_end_solo_duel(boss);
        let st = &mut self.units[boss].enemy_state;
        st.moon_rage = false;
        st.as_hoolay_fury = 0;
        st.ai_flag = 1;
        if !st.as_hoolay_steadfast_broken {
            st.toughness_locked = true;
        }
        self.as_hoolay_refresh_dr(boss);
        if was_raging {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(boss),
                Some(boss),
            );
        }
    }

    pub(in crate::battle) fn as_hoolay_on_turn_end(&mut self, boss: usize) {
        if !self.units[boss].enemy_state.moon_rage {
            return;
        }
        let remaining = self.units[boss]
            .enemy_state
            .as_hoolay_fury
            .saturating_sub(1);
        self.units[boss].enemy_state.as_hoolay_fury = remaining;
        if remaining == 0 {
            self.as_hoolay_exit_moon_rage(boss);
        }
    }

    pub(in crate::battle) fn as_hoolay_on_enemy_hit_by_ally(
        &mut self,
        actor: usize,
        target: usize,
    ) {
        if !self.is_official_enemy_id(target, "2034014") || self.units[target].hp == 0 {
            return;
        }
        let actual_actor = self.memosprite_owner(actor).unwrap_or(actor);
        if self.units[target].enemy_state.as_hoolay_duel_ally != Some(actual_actor) {
            return;
        }
        let surge_stacks = self.units[actual_actor].as_hoolay_blood_surge_stacks;
        if surge_stacks == 0 {
            return;
        }
        let (tough_per_surge, heal_bp_per_surge) = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    duel_toughness_per_surge,
                    duel_heal_bp_per_surge,
                    ..
                } => (duel_toughness_per_surge, duel_heal_bp_per_surge),
                _ => return,
            },
            _ => return,
        };
        let extra_tough = tough_per_surge.saturating_mul(u16::from(surge_stacks));
        if extra_tough > 0 {
            self.as_boss_apply_direct_toughness_damage(actor, target, extra_tough, false);
        }
        let heal_bp = heal_bp_per_surge.saturating_mul(u32::from(surge_stacks));
        if heal_bp > 0 && self.units[actual_actor].hp > 0 {
            let heal = percentage_of(self.effective_max_hp(actual_actor), heal_bp).max(1);
            self.heal_unit(actual_actor, actual_actor, heal);
        }
    }

    pub(in crate::battle) fn as_hoolay_on_steadfast_broken(&mut self, actor: usize, boss: usize) {
        let (broken_vuln_bp, break_delay_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    steadfast_broken_vuln_bp,
                    steadfast_break_delay_bp,
                    ..
                } => (steadfast_broken_vuln_bp, steadfast_break_delay_bp),
                _ => return,
            },
            _ => return,
        };
        if !self.units[boss].enemy_state.as_hoolay_steadfast_broken {
            self.units[boss].enemy_state.as_hoolay_steadfast_broken = true;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_add(broken_vuln_bp);
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(actor),
                Some(boss),
            );
        }
        // Breaking AsHoolay immediately exits Moon Rage & Solo Duel.
        self.as_hoolay_exit_moon_rage(boss);
        if self.units[boss].hp > 0 && break_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(break_delay_bp));
            self.shift_gauge(actor, boss, delayed, false);
        }
        self.as_boss_trigger_team_break_reward(boss);
    }

    pub(in crate::battle) fn as_hoolay_on_recover_from_break(&mut self, boss: usize) {
        let broken_vuln_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    steadfast_broken_vuln_bp,
                    ..
                } => steadfast_broken_vuln_bp,
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].enemy_state.as_hoolay_steadfast_broken {
            self.units[boss].enemy_state.as_hoolay_steadfast_broken = false;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
            self.emit(
                EventKind::StatusExpired(StatusKind::Vulnerability),
                Some(boss),
                Some(boss),
            );
        }
        if !self.units[boss].enemy_state.moon_rage {
            self.units[boss].enemy_state.toughness_locked = true;
        }
        self.as_hoolay_refresh_dr(boss);
    }

    pub(in crate::battle) fn as_hoolay_on_phase_changed(&mut self, boss: usize, new_phase: u8) {
        let broken_vuln_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    steadfast_broken_vuln_bp,
                    ..
                } => steadfast_broken_vuln_bp,
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].enemy_state.as_hoolay_steadfast_broken {
            self.units[boss].enemy_state.as_hoolay_steadfast_broken = false;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
        }
        self.as_hoolay_exit_moon_rage(boss);
        self.units[boss].enemy_state.as_hoolay_bloodthirst = 0;
        self.units[boss].enemy_state.toughness_locked = true;
        if new_phase >= 2 {
            let living_enemies = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .count();
            if living_enemies < 5 {
                self.summon_specific_enemy(boss, "2032010", None);
                self.summon_specific_enemy(boss, "2032020", None);
            }
        }
        self.as_hoolay_refresh_dr(boss);
    }

    pub(in crate::battle) fn as_hoolay_on_ally_defeated(&mut self, dead_ally: usize) {
        let boss = self.enemies().find(|&unit| {
            self.units[unit].hp > 0
                && self.is_official_enemy_id(unit, "2034014")
                && self.units[unit].enemy_state.as_hoolay_duel_ally == Some(dead_ally)
        });
        if let Some(boss) = boss {
            self.as_hoolay_exit_moon_rage(boss);
        }
    }

    pub(in crate::battle) fn as_hoolay_on_non_boss_enemy_defeated(
        &mut self,
        actor: usize,
        dead_enemy: usize,
    ) {
        if self.is_official_enemy_id(dead_enemy, "2034014") {
            return;
        }
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2034014"))
        else {
            return;
        };
        let (tough_dmg, hp_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    wolf_death_toughness_dmg,
                    wolf_death_hp_bp,
                    ..
                } => (wolf_death_toughness_dmg, wolf_death_hp_bp),
                _ => return,
            },
            _ => return,
        };
        // Grant all living allies +1 Blood Surge (血涌).
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for ally in allies {
            self.units[ally].as_hoolay_blood_surge_stacks = self.units[ally]
                .as_hoolay_blood_surge_stacks
                .saturating_add(1);
        }
        // Deal HP & Toughness damage to AsHoolay (bypasses pre-MoonRage toughness lock).
        self.as_boss_apply_true_hp_damage(actor, boss, hp_bp);
        self.as_boss_apply_direct_toughness_damage(actor, boss, tough_dmg, true);
        if self.units[boss].hp > 0 {
            self.units[dead_enemy].enemy_state.dormant_summon = true;
            // Re-summon a Borisin wolf (alternating 2032010 / 2032020).
            let cursor = self.units[boss].enemy_state.as_hoolay_summon_cursor;
            self.units[boss].enemy_state.as_hoolay_summon_cursor = cursor.wrapping_add(1);
            let wolf_id = if cursor.is_multiple_of(2) {
                "2032010"
            } else {
                "2032020"
            };
            self.summon_specific_enemy(boss, wolf_id, None);
            // Grant +1 Bloodthirst to AsHoolay.
            self.as_hoolay_add_bloodthirst(boss, 1);
        }
    }

    // ---- Batch 34: 2035012 业火焚心的影将军 (AS Feixiao) ----
}
