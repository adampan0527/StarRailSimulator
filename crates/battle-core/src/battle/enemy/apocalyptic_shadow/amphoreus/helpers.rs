//! Apocalyptic Shadow Amphoreus boss wave-start and lifecycle hook helpers.

use crate::{
    EventKind, StatusKind,
    battle::{Battle, Kit, enemy::EnemyPassiveKind, support::percentage_of},
};

use super::Passive;

impl Battle<'_> {
    pub(in crate::battle) fn init_as_amphoreus_wave(&mut self, boss: usize, passive: Passive) {
        match passive {
            Passive::NikadorBoss {
                p1_armor_layers, ..
            } => {
                self.units[boss].enemy_state.war_armor_layers = p1_armor_layers;
                self.units[boss].enemy_state.war_armor_base_max = p1_armor_layers;
                for _ in 0..4 {
                    self.summon_specific_enemy(boss, "4012061", None);
                }
            }
            Passive::PolluxBoss {
                steadfast_dr_bp,
                locked_extra_dr_bp,
                ..
            } => {
                self.units[boss].enemy_state.toughness_locked = true;
                self.units[boss].enemy_state.damage_reduction_bp = steadfast_dr_bp
                    .saturating_add(locked_extra_dr_bp)
                    .min(9_000);
                self.summon_specific_enemy(boss, "4012076", None);
                self.summon_specific_enemy(boss, "4012077", None);
            }
            Passive::FlameReaverBoss { .. } => {
                self.units[boss].enemy_state.toughness_layers_remaining = 2;
                self.units[boss].enemy_state.layer_max_toughness =
                    self.plan.units[boss].kit.max_toughness();
            }
            Passive::JudgeBoss { .. } => {
                for _ in 0..2 {
                    self.summon_specific_enemy(boss, "406201002", None);
                }
            }
            _ => {}
        }
    }

    pub(in crate::battle) fn as_amphoreus_on_weakness_broken(
        &mut self,
        actor: usize,
        target: usize,
    ) -> bool {
        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsAmphoreus(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        match passive {
            Passive::NikadorBoss {
                broken_vuln_bp,
                break_delay_bp,
                ..
            }
            | Passive::PolluxBoss {
                broken_vuln_bp,
                break_delay_bp,
                ..
            }
            | Passive::JudgeBoss {
                broken_vuln_bp,
                break_delay_bp,
                ..
            } => {
                self.as_apply_steadfast_break(actor, target, broken_vuln_bp, break_delay_bp);
                true
            }
            Passive::FlameReaverBoss {
                broken_vuln_bp,
                break_delay_bp,
                ..
            } => {
                if self.units[target].enemy_state.toughness_layers_remaining > 1 {
                    self.units[target].enemy_state.toughness_layers_remaining -= 1;
                    let max_t = self.plan.units[target].kit.max_toughness();
                    self.set_toughness(actor, target, max_t);
                    self.units[target].frozen = None;
                    self.units[target].entanglement = None;
                    self.as_flame_reaver_enter_shackle_break(target);
                    self.shift_gauge(actor, target, 0, true);
                    return true;
                }
                self.as_apply_steadfast_break(actor, target, broken_vuln_bp, break_delay_bp);
                true
            }
            Passive::PolluxArm {
                break_boss_toughness,
                break_boss_hp_bp,
                fragrance_heal_bp,
            } => {
                if let Some(boss) = self.units[target].enemy_state.summon_owner
                    && self.units[boss].hp > 0
                {
                    let hp_loss = percentage_of(self.effective_max_hp(boss), break_boss_hp_bp);
                    self.units[boss].hp = self.units[boss].hp.saturating_sub(hp_loss).max(1);
                    if self.units[boss].toughness > 0 {
                        let next_t = self.units[boss]
                            .toughness
                            .saturating_sub(break_boss_toughness);
                        self.set_toughness(actor, boss, next_t);
                        if next_t == 0 {
                            self.on_enemy_weakness_broken(actor, boss);
                        }
                    }
                    if self.units[boss].enemy_state.enhanced_state {
                        let allies: Vec<_> =
                            self.allies().filter(|&u| self.units[u].hp > 0).collect();
                        for ally in allies {
                            let heal =
                                percentage_of(self.effective_max_hp(ally), fragrance_heal_bp)
                                    .max(1);
                            self.heal_unit(target, ally, heal);
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn as_amphoreus_on_break_recovered(&mut self, actor: usize) -> bool {
        let passive = match &self.plan.units[actor].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsAmphoreus(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        match passive {
            Passive::NikadorBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                p1_armor_layers,
                p2_armor_layers,
                ..
            } => {
                self.as_restore_steadfast(actor, steadfast_dr_bp, broken_vuln_bp);
                let layers = if self.units[actor].enemy_state.boss_phase >= 2 {
                    p2_armor_layers
                } else {
                    p1_armor_layers
                };
                self.units[actor].enemy_state.war_armor_layers = layers;
                true
            }
            Passive::PolluxBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                locked_extra_dr_bp,
                ..
            } => {
                self.as_restore_steadfast(actor, steadfast_dr_bp, broken_vuln_bp);
                self.units[actor].enemy_state.enhanced_state = false;
                self.units[actor].enemy_state.aux_counter = 0;
                self.units[actor].enemy_state.toughness_locked = true;
                self.units[actor].enemy_state.damage_reduction_bp = steadfast_dr_bp
                    .saturating_add(locked_extra_dr_bp)
                    .min(9_000);
                true
            }
            Passive::FlameReaverBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                self.as_restore_steadfast(actor, steadfast_dr_bp, broken_vuln_bp);
                self.units[actor].enemy_state.toughness_layers_remaining = 2;
                self.units[actor].enemy_state.enhanced_state = false;
                true
            }
            Passive::JudgeBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                self.as_restore_steadfast(actor, steadfast_dr_bp, broken_vuln_bp);
                true
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn as_amphoreus_on_defeated(
        &mut self,
        dead: usize,
        killer: usize,
    ) -> bool {
        let passive = match &self.plan.units[dead].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsAmphoreus(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        match passive {
            Passive::NikadorBoss { .. }
            | Passive::PolluxBoss { .. }
            | Passive::FlameReaverBoss { .. }
            | Passive::JudgeBoss { .. } => {
                self.as_dismiss_owned_summons(dead);
                true
            }
            Passive::NikadorConquered {
                death_boss_hp_bp,
                death_boss_toughness,
            } => {
                let cap = self.skill_point_cap();
                self.skill_points = self.skill_points.saturating_add(1).min(cap);
                if let Some(boss) = self.units[dead].enemy_state.summon_owner
                    && self.units[boss].hp > 0
                {
                    let loss = percentage_of(self.effective_max_hp(boss), death_boss_hp_bp);
                    self.units[boss].hp = self.units[boss].hp.saturating_sub(loss).max(1);
                    if self.units[boss].toughness > 0 {
                        let next_t = self.units[boss]
                            .toughness
                            .saturating_sub(death_boss_toughness);
                        self.set_toughness(killer, boss, next_t);
                        if next_t == 0 {
                            self.on_enemy_weakness_broken(killer, boss);
                        }
                    }
                }
                true
            }
            Passive::FlameReaverVessel => {
                if let Some(boss) = self.units[dead].enemy_state.summon_owner
                    && self.units[boss].hp > 0
                    && let Kit::OfficialEnemy(bkit) = &self.plan.units[boss].kit
                    && let EnemyPassiveKind::AsAmphoreus(Passive::FlameReaverBoss {
                        vessel_death_toughness,
                        vessel_death_hp_bp,
                        ..
                    }) = bkit.passive
                {
                    let loss = percentage_of(self.effective_max_hp(boss), vessel_death_hp_bp);
                    self.units[boss].hp = self.units[boss].hp.saturating_sub(loss).max(1);
                    if self.units[boss].enemy_state.enhanced_state {
                        self.units[boss].enemy_state.aux_counter =
                            self.units[boss].enemy_state.aux_counter.saturating_sub(1);
                    }
                    if self.units[boss].toughness > 0 {
                        let next_t = self.units[boss]
                            .toughness
                            .saturating_sub(vessel_death_toughness);
                        self.set_toughness(killer, boss, next_t);
                        if next_t == 0 {
                            self.on_enemy_weakness_broken(killer, boss);
                        }
                    }
                }
                true
            }
            Passive::JudgePheasant => {
                if let Some(boss) = self.units[dead].enemy_state.summon_owner
                    && self.units[boss].hp > 0
                    && let Kit::OfficialEnemy(bkit) = &self.plan.units[boss].kit
                    && let EnemyPassiveKind::AsAmphoreus(Passive::JudgeBoss {
                        summon_death_toughness,
                        ..
                    }) = bkit.passive
                {
                    self.as_judge_trigger_backlash(killer, boss, summon_death_toughness);
                }
                true
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn as_amphoreus_on_phase_changed(
        &mut self,
        target: usize,
        _new_phase: u8,
    ) -> bool {
        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsAmphoreus(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        match passive {
            Passive::NikadorBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                p2_armor_layers,
                ..
            } => {
                self.as_restore_steadfast(target, steadfast_dr_bp, broken_vuln_bp);
                self.units[target].enemy_state.war_armor_layers = p2_armor_layers;
                self.units[target].enemy_state.toughness_locked = true;
                true
            }
            Passive::PolluxBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                locked_extra_dr_bp,
                ..
            } => {
                self.as_restore_steadfast(target, steadfast_dr_bp, broken_vuln_bp);
                self.units[target].enemy_state.enhanced_state = false;
                self.units[target].enemy_state.aux_counter = 0;
                self.units[target].enemy_state.toughness_locked = true;
                self.units[target].enemy_state.damage_reduction_bp = steadfast_dr_bp
                    .saturating_add(locked_extra_dr_bp)
                    .min(9_000);
                true
            }
            Passive::FlameReaverBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                self.as_restore_steadfast(target, steadfast_dr_bp, broken_vuln_bp);
                self.units[target].enemy_state.toughness_layers_remaining = 2;
                self.units[target].enemy_state.enhanced_state = false;
                true
            }
            Passive::JudgeBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                self.as_restore_steadfast(target, steadfast_dr_bp, broken_vuln_bp);
                for _ in 0..2 {
                    self.summon_specific_enemy(target, "406201002", None);
                }
                true
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn as_amphoreus_on_attacked_by_ally(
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
                    EnemyPassiveKind::AsAmphoreus(p) => p,
                    _ => continue,
                },
                _ => continue,
            };
            if let Passive::NikadorBoss {
                armor_break_hp_bp,
                p1_armor_break_toughness,
                p2_armor_break_toughness,
                ..
            } = passive
                && self.units[enemy].enemy_state.war_armor_layers > 0
            {
                let step = 1u8.saturating_add(self.attack_sp_spent);
                self.units[enemy].enemy_state.war_armor_layers = self.units[enemy]
                    .enemy_state
                    .war_armor_layers
                    .saturating_sub(step);
                if self.units[enemy].enemy_state.war_armor_layers == 0 {
                    self.units[enemy].enemy_state.toughness_locked = false;
                    let loss = percentage_of(self.effective_max_hp(enemy), armor_break_hp_bp);
                    self.units[enemy].hp = self.units[enemy].hp.saturating_sub(loss).max(1);
                    let cap = self.skill_point_cap();
                    self.skill_points = self.skill_points.saturating_add(1).min(cap);
                    let t_dmg = if self.units[enemy].enemy_state.boss_phase >= 2 {
                        p2_armor_break_toughness
                    } else {
                        p1_armor_break_toughness
                    };
                    if self.units[enemy].toughness > 0 {
                        let next_t = self.units[enemy].toughness.saturating_sub(t_dmg);
                        self.set_toughness(attacker, enemy, next_t);
                        if next_t == 0 {
                            self.on_enemy_weakness_broken(attacker, enemy);
                        }
                    }
                }
            }
        }
    }

    pub(super) fn as_pollux_advance_dream(&mut self, boss: usize) {
        let (steadfast_dr_bp, dream_threshold) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsAmphoreus(Passive::PolluxBoss {
                    steadfast_dr_bp,
                    dream_threshold,
                    ..
                }) => (steadfast_dr_bp, dream_threshold),
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].enemy_state.enhanced_state {
            return;
        }
        self.units[boss].enemy_state.aux_counter =
            self.units[boss].enemy_state.aux_counter.saturating_add(1);
        if self.units[boss].enemy_state.aux_counter >= dream_threshold {
            self.units[boss].enemy_state.enhanced_state = true;
            self.units[boss].enemy_state.toughness_locked = false;
            self.units[boss].enemy_state.damage_reduction_bp = steadfast_dr_bp;
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(boss),
                Some(boss),
            );
        }
    }

    pub(super) fn as_flame_reaver_enter_shackle_break(&mut self, boss: usize) {
        self.units[boss].enemy_state.enhanced_state = true;
        self.units[boss].enemy_state.ai_flag = 1;
        self.as_flame_reaver_fill_vessels(boss);
        self.emit(
            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
            Some(boss),
            Some(boss),
        );
    }

    pub(super) fn as_flame_reaver_fill_vessels(&mut self, boss: usize) {
        let alive = self
            .enemies()
            .filter(|&u| {
                u != boss
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(boss)
            })
            .count();
        for _ in 0..4usize.saturating_sub(alive) {
            self.summon_specific_enemy(boss, "403202111", None);
        }
    }

    pub(super) fn as_judge_trigger_backlash(
        &mut self,
        source: usize,
        boss: usize,
        toughness_dmg: u16,
    ) {
        let backlash_vuln_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsAmphoreus(Passive::JudgeBoss {
                    backlash_vuln_bp, ..
                }) => backlash_vuln_bp,
                _ => return,
            },
            _ => return,
        };
        self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
            .enemy_state
            .incoming_vulnerability_bp
            .saturating_add(backlash_vuln_bp);
        if self.units[boss].toughness > 0 {
            let next_t = self.units[boss].toughness.saturating_sub(toughness_dmg);
            self.set_toughness(source, boss, next_t);
            if next_t == 0 {
                self.on_enemy_weakness_broken(source, boss);
            }
        }
    }
}
