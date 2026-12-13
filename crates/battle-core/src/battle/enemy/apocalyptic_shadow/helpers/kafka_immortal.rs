//! Apocalyptic Shadow Kafka and Phantylia/Immortal helpers.

use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

use crate::battle::resolve::gauge_for;

impl Battle<'_> {
    pub(in crate::battle) fn as_kafka_init_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "8003020", None);
        self.summon_specific_enemy(boss, "8003010", None);
        self.as_kafka_refresh_dr(boss);
    }

    pub(in crate::battle) fn as_kafka_refresh_dr(&mut self, boss: usize) {
        if self.units[boss].hp == 0 {
            return;
        }
        let (steadfast_dr_bp, per_summon_dr_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsKafkaDominator {
                    steadfast_dr_bp,
                    per_summon_dr_bp,
                    ..
                } => (steadfast_dr_bp, per_summon_dr_bp),
                _ => return,
            },
            _ => return,
        };
        let living_summons = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            })
            .count() as u32;
        let base_dr = if self.units[boss].enemy_state.as_kafka_steadfast_broken {
            0
        } else {
            steadfast_dr_bp
        };
        let total_dr = base_dr
            .saturating_add(living_summons.saturating_mul(per_summon_dr_bp))
            .min(9_500);
        self.units[boss].enemy_state.damage_reduction_bp = total_dr;
    }

    pub(in crate::battle) fn as_kafka_on_steadfast_broken(&mut self, actor: usize, boss: usize) {
        let (broken_vuln_bp, break_delay_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsKafkaDominator {
                    steadfast_broken_vuln_bp,
                    steadfast_break_delay_bp,
                    ..
                } => (steadfast_broken_vuln_bp, steadfast_break_delay_bp),
                _ => return,
            },
            _ => return,
        };
        if !self.units[boss].enemy_state.as_kafka_steadfast_broken {
            self.units[boss].enemy_state.as_kafka_steadfast_broken = true;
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
        self.as_kafka_refresh_dr(boss);
        if self.units[boss].hp > 0 && break_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(break_delay_bp));
            self.shift_gauge(actor, boss, delayed, false);
        }
        self.as_boss_trigger_team_break_reward(boss);
    }

    pub(in crate::battle) fn as_kafka_on_recover_from_break(&mut self, boss: usize) {
        let broken_vuln_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsKafkaDominator {
                    steadfast_broken_vuln_bp,
                    ..
                } => steadfast_broken_vuln_bp,
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].enemy_state.as_kafka_steadfast_broken {
            self.units[boss].enemy_state.as_kafka_steadfast_broken = false;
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
        self.as_kafka_refresh_dr(boss);
    }

    pub(in crate::battle) fn as_kafka_on_phase_changed(&mut self, boss: usize, new_phase: u8) {
        let broken_vuln_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsKafkaDominator {
                    steadfast_broken_vuln_bp,
                    ..
                } => steadfast_broken_vuln_bp,
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].enemy_state.as_kafka_steadfast_broken {
            self.units[boss].enemy_state.as_kafka_steadfast_broken = false;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
        }
        self.units[boss].enemy_state.kafka_pursuit_charges = 1;
        self.units[boss].enemy_state.as_kafka_ai_flag_wait = 1;
        if new_phase >= 2 {
            // Clear Phase 1 summons without triggering summon-death penalty, then summon Phase 2 elites.
            let old_summons: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != boss
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.summon_owner == Some(boss)
                })
                .collect();
            for summon in old_summons {
                self.units[summon].enemy_state.summon_owner = None;
                self.units[summon].hp = 0;
                self.units[summon].enemy_state.dormant_summon = true;
            }
            self.summon_specific_enemy(boss, "3003010", None);
            self.summon_specific_enemy(boss, "3013010", None);
        }
        self.as_kafka_refresh_dr(boss);
    }

    pub(in crate::battle) fn as_kafka_on_summon_broken(&mut self, actor: usize, summon: usize) {
        let Some(owner) = self.units[summon].enemy_state.summon_owner else {
            return;
        };
        if !self.is_official_enemy_id(owner, "2004014") {
            return;
        }
        let summon_break_delay_bp = match &self.plan.units[owner].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsKafkaDominator {
                    summon_break_delay_bp,
                    ..
                } => summon_break_delay_bp,
                _ => return,
            },
            _ => return,
        };
        self.units[summon].enemy_state.as_kafka_summon_madness = false;
        if self.units[summon].hp > 0 && summon_break_delay_bp > 0 {
            let delayed = self.units[summon]
                .gauge_quanta
                .saturating_add(gauge_for(summon_break_delay_bp));
            self.shift_gauge(actor, summon, delayed, false);
        }
    }

    pub(in crate::battle) fn as_kafka_on_summon_defeated(
        &mut self,
        actor: usize,
        dead_summon: usize,
    ) {
        let Some(owner) = self.units[dead_summon].enemy_state.summon_owner else {
            return;
        };
        if owner == dead_summon
            || self.units[owner].hp == 0
            || !self.is_official_enemy_id(owner, "2004014")
        {
            return;
        }
        let (toughness_dmg, bloodshot_vuln_bp, bloodshot_speed_bp) =
            match &self.plan.units[owner].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AsKafkaDominator {
                        summon_death_toughness_dmg,
                        bloodshot_vuln_bp,
                        bloodshot_speed_bp,
                        ..
                    } => (
                        summon_death_toughness_dmg,
                        bloodshot_vuln_bp,
                        bloodshot_speed_bp,
                    ),
                    _ => return,
                },
                _ => return,
            };
        // Transfer dead summon's weaknesses to surviving summon & grant Bloodshot Eyes (血眼).
        let dead_weaknesses = match &self.plan.units[dead_summon].kit {
            Kit::OfficialEnemy(kit) => kit.weakness,
            _ => [false; Element::COUNT],
        };
        let survivor = self.enemies().find(|&unit| {
            unit != owner
                && unit != dead_summon
                && self.units[unit].hp > 0
                && self.units[unit].enemy_state.summon_owner == Some(owner)
        });
        if let Some(survivor) = survivor {
            for (idx, &has_weak) in dead_weaknesses.iter().enumerate() {
                if has_weak {
                    self.units[survivor].enemy_state.dynamic_weaknesses[idx] = true;
                }
            }
            if !self.units[survivor].enemy_state.as_kafka_summon_frenzy {
                let st = &mut self.units[survivor].enemy_state;
                st.as_kafka_summon_frenzy = true;
                st.incoming_vulnerability_bp = st
                    .incoming_vulnerability_bp
                    .saturating_add(bloodshot_vuln_bp);
                st.speed_ratio_bonus_bp =
                    st.speed_ratio_bonus_bp.saturating_add(bloodshot_speed_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(owner),
                    Some(survivor),
                );
            }
        }
        self.as_kafka_refresh_dr(owner);
        self.as_boss_apply_direct_toughness_damage(actor, owner, toughness_dmg, false);
    }

    pub(in crate::battle) fn as_kafka_resolve_reveal_turn(&mut self) {
        self.enemy_as_kafka_reveal_countdown = None;
        let Some(kafka) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2004014"))
        else {
            let allies: Vec<_> = self.allies().collect();
            for ally in allies {
                self.units[ally].as_kafka_suggestion = false;
            }
            return;
        };
        let suggested: Vec<_> = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0 && self.units[unit].as_kafka_suggestion)
            .collect();
        for ally in suggested {
            self.units[ally].as_kafka_suggestion = false;
            self.apply_debuff(
                kafka,
                ally,
                DebuffKind::Dominated {
                    damage_ratio_bp: 15_000,
                },
                0,
                1,
            );
        }
    }

    // ---- 2024016 弗有垂暮的不老仙 (AsImmortal*) ----

    pub(in crate::battle) fn as_immortal_init_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "2022010", None);
        self.summon_specific_enemy(boss, "2022060", None);
        self.summon_specific_enemy(boss, "2022070", None);
        self.summon_specific_enemy(boss, "2022080", None);
        self.as_immortal_sync_steadfast(boss);
    }

    pub(in crate::battle) fn as_immortal_sync_steadfast(&mut self, boss: usize) {
        if self.units[boss].hp == 0 {
            return;
        }
        let (steadfast_dr_bp, broken_vuln_bp, p2_lieutenant_dr_bp) =
            match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AsImmortalDeer {
                        steadfast_dr_bp,
                        steadfast_broken_vuln_bp,
                        p2_lieutenant_dr_bp,
                        ..
                    } => (
                        steadfast_dr_bp,
                        steadfast_broken_vuln_bp,
                        p2_lieutenant_dr_bp,
                    ),
                    _ => return,
                },
                _ => return,
            };
        let broken = self.units[boss].enemy_state.as_immortal_steadfast_broken;
        let living_lieutenants = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && self.units[unit].enemy_state.as_immortal_lieutenant
            })
            .count() as u32;
        let base_dr = if broken { 0 } else { steadfast_dr_bp };
        let boss_dr = base_dr
            .saturating_add(living_lieutenants.saturating_mul(p2_lieutenant_dr_bp))
            .min(9_500);
        self.units[boss].enemy_state.damage_reduction_bp = boss_dr;

        // Sync Steadfast Safeguard DR / Broken Vulnerability to living summons.
        let summons: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            })
            .collect();
        for summon in summons {
            let st = &mut self.units[summon].enemy_state;
            if broken {
                st.damage_reduction_bp = 0;
                st.incoming_vulnerability_bp = broken_vuln_bp;
            } else {
                st.damage_reduction_bp = steadfast_dr_bp;
                st.incoming_vulnerability_bp = 0;
            }
        }
    }

    pub(in crate::battle) fn as_immortal_on_steadfast_broken(&mut self, actor: usize, boss: usize) {
        let (broken_vuln_bp, break_delay_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    steadfast_broken_vuln_bp,
                    steadfast_break_delay_bp,
                    ..
                } => (steadfast_broken_vuln_bp, steadfast_break_delay_bp),
                _ => return,
            },
            _ => return,
        };
        if !self.units[boss].enemy_state.as_immortal_steadfast_broken {
            self.units[boss].enemy_state.as_immortal_steadfast_broken = true;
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
        self.as_immortal_sync_steadfast(boss);
        if self.units[boss].hp > 0 && break_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(break_delay_bp));
            self.shift_gauge(actor, boss, delayed, false);
        }
        self.as_boss_trigger_team_break_reward(boss);
    }

    pub(in crate::battle) fn as_immortal_on_recover_from_break(&mut self, boss: usize) {
        let (stance_layers, broken_vuln_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    stance_layers,
                    steadfast_broken_vuln_bp,
                    ..
                } => (stance_layers, steadfast_broken_vuln_bp),
                _ => return,
            },
            _ => return,
        };
        self.units[boss].enemy_state.toughness_layers_remaining = stance_layers;
        if self.units[boss].enemy_state.as_immortal_steadfast_broken {
            self.units[boss].enemy_state.as_immortal_steadfast_broken = false;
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
        self.as_immortal_sync_steadfast(boss);
    }

    pub(in crate::battle) fn as_immortal_on_phase_changed(&mut self, boss: usize, new_phase: u8) {
        let (stance_layers, broken_vuln_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    stance_layers,
                    steadfast_broken_vuln_bp,
                    ..
                } => (stance_layers, steadfast_broken_vuln_bp),
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].enemy_state.as_immortal_steadfast_broken {
            self.units[boss].enemy_state.as_immortal_steadfast_broken = false;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
        }
        {
            let st = &mut self.units[boss].enemy_state;
            st.toughness_layers_remaining = stance_layers;
            st.as_immortal_ultra_charge = 0;
            st.as_immortal_can_use_ultra = false;
            st.temp_defense_bonus_bp = 0;
            st.temp_defense_expires_after_turn = 0;
        }
        if new_phase >= 2 {
            // Clear Phase 1 summons without death penalty, summon Phase 2 Lieutenants + Twigs.
            let old_summons: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != boss
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.summon_owner == Some(boss)
                })
                .collect();
            for summon in old_summons {
                self.units[summon].enemy_state.summon_owner = None;
                self.units[summon].enemy_state.as_immortal_lieutenant = false;
                self.units[summon].hp = 0;
                self.units[summon].enemy_state.dormant_summon = true;
            }
            self.summon_specific_enemy(boss, "2023010", None);
            self.summon_specific_enemy(boss, "2023030", None);
            self.summon_specific_enemy(boss, "2022090", None);
            self.summon_specific_enemy(boss, "2022100", None);
            let boss_weaknesses = match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => kit.weakness,
                _ => [false; Element::COUNT],
            };
            let lieutenants: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != boss
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.summon_owner == Some(boss)
                        && (self.is_official_enemy_id(unit, "2023010")
                            || self.is_official_enemy_id(unit, "2023030"))
                })
                .collect();
            for lt in lieutenants {
                self.units[lt].enemy_state.as_immortal_lieutenant = true;
                // SkillP05 泄力: transfer boss weaknesses to Lieutenants.
                for (idx, &has_weak) in boss_weaknesses.iter().enumerate() {
                    if has_weak {
                        self.units[lt].enemy_state.dynamic_weaknesses[idx] = true;
                    }
                }
            }
        }
        self.as_immortal_sync_steadfast(boss);
    }

    pub(in crate::battle) fn as_immortal_on_fruit_twig_acted(&mut self) {
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2024016"))
        else {
            return;
        };
        if self.units[boss].enemy_state.boss_phase < 2 {
            return;
        }
        let ultra_charge_max = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    ultra_charge_max, ..
                } => ultra_charge_max,
                _ => return,
            },
            _ => return,
        };
        let charges = self.units[boss]
            .enemy_state
            .as_immortal_ultra_charge
            .saturating_add(1);
        self.units[boss].enemy_state.as_immortal_ultra_charge = charges;
        if charges >= ultra_charge_max {
            self.units[boss].enemy_state.as_immortal_can_use_ultra = true;
            self.advance(boss, 10_000);
        }
    }

    pub(in crate::battle) fn as_immortal_on_enemy_turn_start(&mut self, actor: usize) {
        if self.units[actor].hp == 0 || self.is_official_enemy_id(actor, "2024016") {
            return;
        }
        if self.is_official_enemy_id(actor, "2022090") {
            return;
        }
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2024016"))
        else {
            return;
        };
        let flower_alive = self
            .enemies()
            .any(|unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2022090"));
        if !flower_alive {
            return;
        }
        let aura_heal_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer { aura_heal_bp, .. } => aura_heal_bp,
                _ => return,
            },
            _ => return,
        };
        let heal = percentage_of(self.effective_max_hp(actor), aura_heal_bp).max(1);
        self.heal_unit(boss, actor, heal);
    }

    pub(in crate::battle) fn as_immortal_outrage_dr_bp(
        &self,
        actual_actor: usize,
        target: usize,
    ) -> u32 {
        if self.units[actual_actor].outrage_target.is_none()
            || self.is_official_enemy_id(target, "2022070")
        {
            return 0;
        }
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2024016"))
        else {
            return 0;
        };
        let wind_twig_alive = self
            .enemies()
            .any(|unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2022070"));
        if !wind_twig_alive {
            return 0;
        }
        match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    aura_outrage_dr_bp, ..
                } => aura_outrage_dr_bp,
                _ => 0,
            },
            _ => 0,
        }
    }

    pub(in crate::battle) fn as_immortal_on_enemy_hit_by_ally(&mut self, target: usize) {
        if self.units[target].hp == 0 || self.is_official_enemy_id(target, "2022080") {
            return;
        }
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2024016"))
        else {
            return;
        };
        let leaf_twig_alive = self
            .enemies()
            .any(|unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2022080"));
        if !leaf_twig_alive {
            return;
        }
        let aura_advance_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    aura_advance_bp, ..
                } => aura_advance_bp,
                _ => return,
            },
            _ => return,
        };
        if aura_advance_bp > 0 {
            self.advance(target, aura_advance_bp);
        }
    }

    pub(in crate::battle) fn as_immortal_on_summon_defeated(
        &mut self,
        actor: usize,
        dead_summon: usize,
    ) {
        let Some(owner) = self.units[dead_summon].enemy_state.summon_owner else {
            return;
        };
        if owner == dead_summon
            || self.units[owner].hp == 0
            || !self.is_official_enemy_id(owner, "2024016")
        {
            return;
        }
        let (min_tough, min_hp_bp, lt_tough, lt_hp_bp) = match &self.plan.units[owner].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    minion_death_toughness_dmg,
                    minion_death_hp_bp,
                    lieutenant_death_toughness_dmg,
                    lieutenant_death_hp_bp,
                    ..
                } => (
                    minion_death_toughness_dmg,
                    minion_death_hp_bp,
                    lieutenant_death_toughness_dmg,
                    lieutenant_death_hp_bp,
                ),
                _ => return,
            },
            _ => return,
        };
        let is_lieutenant = self.units[dead_summon].enemy_state.as_immortal_lieutenant;
        self.units[dead_summon].enemy_state.as_immortal_lieutenant = false;

        // SkillP04 滋养之力: defeating a Twig grants killer +1 stack (+10% DMG dealt).
        let is_twig = self.is_official_enemy_id(dead_summon, "2022070")
            || self.is_official_enemy_id(dead_summon, "2022080")
            || self.is_official_enemy_id(dead_summon, "2022090")
            || self.is_official_enemy_id(dead_summon, "2022100");
        let killer = self.memosprite_owner(actor).unwrap_or(actor);
        if is_twig && self.allies().contains(&killer) && self.units[killer].hp > 0 {
            self.units[killer].as_immortal_nourish_stacks = self.units[killer]
                .as_immortal_nourish_stacks
                .saturating_add(1);
        }

        if is_lieutenant {
            // SkillP05 泄力: transfer Lieutenant weaknesses to boss and remaining Lieutenants.
            let dead_weaknesses = match &self.plan.units[dead_summon].kit {
                Kit::OfficialEnemy(kit) => kit.weakness,
                _ => [false; Element::COUNT],
            };
            for (idx, &has_weak) in dead_weaknesses.iter().enumerate() {
                if has_weak {
                    self.units[owner].enemy_state.dynamic_weaknesses[idx] = true;
                }
            }
            let other_lts: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != owner
                        && unit != dead_summon
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.as_immortal_lieutenant
                })
                .collect();
            for other_lt in other_lts {
                for (idx, &has_weak) in dead_weaknesses.iter().enumerate() {
                    if has_weak {
                        self.units[other_lt].enemy_state.dynamic_weaknesses[idx] = true;
                    }
                }
            }
        }

        let (tough_dmg, hp_bp) = if is_lieutenant {
            (lt_tough, lt_hp_bp)
        } else {
            (min_tough, min_hp_bp)
        };
        self.as_boss_apply_true_hp_damage(actor, owner, hp_bp);
        self.as_boss_apply_direct_toughness_damage(actor, owner, tough_dmg, false);

        // Immediately summon a replacement Twig if boss is still alive and in battle.
        if self.units[owner].hp > 0 && actor != owner {
            self.units[dead_summon].enemy_state.dormant_summon = true;
            const TWIGS: [&str; 4] = ["2022070", "2022080", "2022090", "2022100"];
            let start = self.units[owner].enemy_state.as_immortal_summon_cursor as usize;
            let before_living = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .count();
            for offset in 0..TWIGS.len() {
                let idx = (start + offset) % TWIGS.len();
                self.summon_specific_enemy(owner, TWIGS[idx], None);
                let after_living = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                if after_living > before_living {
                    self.units[owner].enemy_state.as_immortal_summon_cursor =
                        ((idx + 1) % TWIGS.len()) as u8;
                    break;
                }
            }
            self.as_immortal_sync_steadfast(owner);
        }
    }

    // ---- 2034014 雷奔云谲的恶狼主 (AsHoolay*) ----
}
