//! Official enemy turn lifecycle and shared mechanic helpers (batch 6).

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::SummonTurn;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn apply_sun_mark(&mut self, caster: usize, target: usize) {
        if self.units[target].hp == 0 || !self.is_party_unit(target) {
            return;
        }
        let (
            sp_cost_milli,
            sun_detonate_bp,
            mix_lose_hp_bp,
            entangle_chance_bp,
            entangle_turns,
            entangle_delay_bp,
            entangle_dot_bp,
        ) = match &self.plan.units[caster].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SunGriffinMark {
                    sp_cost_milli,
                    sun_detonate_bp,
                    mix_lose_hp_bp,
                    entangle_chance_bp,
                    entangle_turns,
                    entangle_delay_bp,
                    entangle_dot_bp,
                } => (
                    sp_cost_milli,
                    sun_detonate_bp,
                    mix_lose_hp_bp,
                    entangle_chance_bp,
                    entangle_turns,
                    entangle_delay_bp,
                    entangle_dot_bp,
                ),
                _ => return,
            },
            _ => return,
        };
        if self.units[target].moon_mark_owner.is_some() {
            self.units[target].sun_mark_owner = None;
            self.units[target].moon_mark_owner = None;
            self.apply_mixed_sun_moon_detonation(
                caster,
                target,
                sp_cost_milli,
                mix_lose_hp_bp,
                entangle_chance_bp,
                entangle_turns,
                entangle_delay_bp,
                entangle_dot_bp,
            );
        } else if self.units[target].sun_mark_owner.is_some() {
            self.units[target].sun_mark_owner = None;
            let energy_target = self.memosprite_owner(target).unwrap_or(target);
            self.units[energy_target].energy_milli = self.units[energy_target]
                .energy_milli
                .saturating_sub(sp_cost_milli);
            self.strike(
                caster,
                target,
                DamageKind::FollowUp,
                Hit {
                    element: Element::Fire,
                    multiplier_bp: sun_detonate_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(caster),
                Some(target),
            );
        } else {
            self.units[target].sun_mark_owner = Some(caster);
            self.emit(
                EventKind::StatusApplied(StatusKind::TargetLock),
                Some(caster),
                Some(target),
            );
        }
    }

    pub(in crate::battle) fn apply_moon_mark(&mut self, caster: usize, target: usize) {
        if self.units[target].hp == 0 || !self.is_party_unit(target) {
            return;
        }
        let (
            sp_cost_milli,
            mix_lose_hp_bp,
            entangle_chance_bp,
            entangle_turns,
            entangle_delay_bp,
            entangle_dot_bp,
            moon_detonate_bp,
        ) = match &self.plan.units[caster].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::MoonUnicornMark {
                    sp_cost_milli,
                    mix_lose_hp_bp,
                    entangle_chance_bp,
                    entangle_turns,
                    entangle_delay_bp,
                    entangle_dot_bp,
                    moon_detonate_bp,
                } => (
                    sp_cost_milli,
                    mix_lose_hp_bp,
                    entangle_chance_bp,
                    entangle_turns,
                    entangle_delay_bp,
                    entangle_dot_bp,
                    moon_detonate_bp,
                ),
                _ => return,
            },
            _ => return,
        };
        if self.units[target].sun_mark_owner.is_some() {
            self.units[target].sun_mark_owner = None;
            self.units[target].moon_mark_owner = None;
            self.apply_mixed_sun_moon_detonation(
                caster,
                target,
                sp_cost_milli,
                mix_lose_hp_bp,
                entangle_chance_bp,
                entangle_turns,
                entangle_delay_bp,
                entangle_dot_bp,
            );
        } else if self.units[target].moon_mark_owner.is_some() {
            self.units[target].moon_mark_owner = None;
            self.strike(
                caster,
                target,
                DamageKind::FollowUp,
                Hit {
                    element: Element::Quantum,
                    multiplier_bp: moon_detonate_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            if self.units[target].hp > 0 && self.roll_effect(caster, target, entangle_chance_bp) {
                self.apply_enemy_entanglement(caster, target, entangle_delay_bp, entangle_dot_bp);
            }
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(caster),
                Some(target),
            );
        } else {
            self.units[target].moon_mark_owner = Some(caster);
            self.emit(
                EventKind::StatusApplied(StatusKind::TargetLock),
                Some(caster),
                Some(target),
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn apply_mixed_sun_moon_detonation(
        &mut self,
        caster: usize,
        target: usize,
        sp_cost_milli: u32,
        mix_lose_hp_bp: u32,
        entangle_chance_bp: u32,
        _entangle_turns: u32,
        entangle_delay_bp: u16,
        entangle_dot_bp: u16,
    ) {
        let max_hp = self.effective_max_hp(target);
        let true_dmg = percentage_of(max_hp, mix_lose_hp_bp);
        if true_dmg > 0 {
            self.strike(
                caster,
                target,
                DamageKind::TrueDamage,
                Hit {
                    element: Element::Quantum,
                    multiplier_bp: 10_000,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::FixedDirectDamage(true_dmg),
                },
            );
        }
        let energy_target = self.memosprite_owner(target).unwrap_or(target);
        self.units[energy_target].energy_milli = self.units[energy_target]
            .energy_milli
            .saturating_sub(sp_cost_milli);
        if self.units[target].hp > 0 && self.roll_effect(caster, target, entangle_chance_bp) {
            self.apply_enemy_entanglement(caster, target, entangle_delay_bp, entangle_dot_bp);
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::TargetLock),
            Some(caster),
            Some(target),
        );
    }

    pub(in crate::battle) fn end_manta_passive_up_countdown(&mut self) {
        self.enemy_manta_countdown = None;
        self.manta_passive_up_threshold_reduction = 0;
        self.manta_passive_up_transfer_bp = 0;
        self.manta_passive_up_virus_turns = 0;
        self.manta_passive_up_virus_trigger_bp = 0;
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            // Remove Virus_Monster DoT when PassiveUp_Sub is destroyed.
            self.units[enemy].manta_virus_pool = 0;
            self.units[enemy].manta_virus_turns = 0;
            let is_manta = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, EnemyPassiveKind::LadyOfCrashingWaves { .. })
            );
            if is_manta && self.units[enemy].enemy_state.enhanced_state {
                let state = &mut self.units[enemy].enemy_state;
                state.enhanced_state = false;
                state.ai_flag = 1;
                state.extra_action_enabled = true;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(enemy),
                    Some(enemy),
                );
            }
        }
    }

    pub(in crate::battle) fn on_enemy_toughness_recovered(&mut self, actor: usize) {
        let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit else {
            return;
        };
        match kit.passive {
            EnemyPassiveKind::Safeguard {
                damage_reduction_bp,
                ..
            } => {
                let had_vuln = self.units[actor].enemy_state.incoming_vulnerability_bp > 0;
                self.units[actor].enemy_state.incoming_vulnerability_bp = 0;
                self.units[actor].enemy_state.damage_reduction_bp = damage_reduction_bp;
                if had_vuln {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::Vulnerability),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
            EnemyPassiveKind::StoveHeating { .. } => {
                let state = &mut self.units[actor].enemy_state;
                state.aux_flag = false;
                state.ai_flag = 1;
                state.extra_action_enabled = true;
            }
            EnemyPassiveKind::JuvenileStingSplit { .. }
            | EnemyPassiveKind::SamJuvenileSting { .. } => {
                self.units[actor].enemy_state.aux_flag = true;
            }
            EnemyPassiveKind::PalettePeacock {
                all_res_bonus_bp, ..
            } => {
                let was_colorful = {
                    let state = &mut self.units[actor].enemy_state;
                    state.all_res_bonus_bp = all_res_bonus_bp;
                    let had = std::mem::replace(&mut state.peacock_colorful, false);
                    if had {
                        state.min_toughness_one = true;
                        state.extra_action_enabled = false;
                        state.dynamic_weaknesses = [false; Element::COUNT];
                        state.dynamic_res_delta_bp = [0; Element::COUNT];
                        state.peacock_pigments.clear();
                    }
                    had
                };
                if was_colorful {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
            }
            _ => {}
        }
    }

    pub(in crate::battle) fn check_enemy_dot_charge_monitors(&mut self) {
        let any_ally_has_dot = self
            .party_units()
            .any(|unit| self.can_enemy_target(unit) && self.has_any_dot(unit));
        if any_ally_has_dot {
            return;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 || self.enemy_turn == Some(enemy) {
                continue;
            }
            let is_monitor = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::DotChargeMonitor
            );
            if is_monitor && self.units[enemy].enemy_state.enhanced_state {
                self.cancel_enemy_dot_charge(enemy);
            }
        }
    }

    pub(in crate::battle) fn cancel_enemy_dot_charge(&mut self, enemy: usize) {
        let state = &mut self.units[enemy].enemy_state;
        state.ai_flag = 7;
        let was_enhanced = std::mem::replace(&mut state.enhanced_state, false);
        let locked = std::mem::take(&mut state.multi_locked_targets);
        for unit in locked {
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(enemy),
                Some(unit),
            );
        }
        if was_enhanced {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(enemy),
                Some(enemy),
            );
        }
    }

    pub(in crate::battle) fn on_enemy_attack_completed(&mut self, actor: usize) {
        if self.units[actor].hp > 0
            && let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
            && let EnemyPassiveKind::PerformancePoint {
                damage_per_stack_bp,
                max_stacks,
            } = kit.passive
        {
            let state = &mut self.units[actor].enemy_state;
            if state.performance_points > 0 {
                state.performance_points = 0;
                state.performance_point_damage_bp = 0;
                if !state.enhanced_state && state.total_damage_bonus_bp() == 0 {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
            } else {
                state.performance_points = 1_u8.min(max_stacks);
                state.performance_point_damage_bp = damage_per_stack_bp;
                state.performance_point_transferred = false;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
        }
        if self.units[actor].hp > 0
            && self.units[actor].enemy_state.moon_rage
            && let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
            && let EnemyPassiveKind::MoonRage {
                after_attack_heal_max_hp_bp,
                ..
            } = kit.passive
            && after_attack_heal_max_hp_bp > 0
        {
            let amount = percentage_of(self.effective_max_hp(actor), after_attack_heal_max_hp_bp);
            self.heal_unit(actor, actor, amount);
        }
        if self.units[actor].hp > 0
            && self.units[actor].enemy_state.deadlock_target.is_some()
            && self.units[actor].enemy_state.deadlock_powerup_bp > 0
        {
            let per_stack = self.units[actor].enemy_state.deadlock_powerup_bp;
            self.units[actor]
                .enemy_state
                .add_temp_damage_stack(per_stack, u8::MAX, u32::MAX);
        }
        if self.units[actor].hp > 0 && self.is_official_enemy_id(actor, "4033030") {
            self.trigger_griffin_shadow_followups(actor);
        }
        self.as_hoolay_on_enemy_attack();
        if self.enemy_moon_rage_active {
            self.on_hoolay_enemy_attack_in_moon_rage();
            return;
        }
        let threshold = self.enemies().find_map(|enemy| {
            if self.units[enemy].hp == 0 {
                return None;
            }
            let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit else {
                return None;
            };
            match kit.passive {
                EnemyPassiveKind::MoonRage { threshold, .. } if threshold > 0 => Some(threshold),
                EnemyPassiveKind::HoolayWarhead {
                    moon_rage_threshold,
                    ..
                } if moon_rage_threshold > 0 => Some(moon_rage_threshold),
                _ => None,
            }
        });
        let Some(threshold) = threshold else {
            return;
        };
        self.enemy_bloodlust_stacks = self.enemy_bloodlust_stacks.saturating_add(1);
        if self.enemy_bloodlust_stacks >= threshold {
            self.enter_enemy_moon_rage();
        }
    }

    pub(in crate::battle) fn enter_enemy_moon_rage(&mut self) {
        self.enemy_bloodlust_stacks = 0;
        self.enemy_moon_rage_active = true;
        self.enemy_moon_rage_countdown = Some(SummonTurn::with_action_advance(
            "moon_rage",
            70_000_000,
            false,
        ));
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let boss_phase = self.units[enemy].enemy_state.boss_phase;
            let rage_spec = match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::MoonRage { speed_bonus_bp, .. } => {
                        Some((speed_bonus_bp, None))
                    }
                    EnemyPassiveKind::HoolayWarhead {
                        phase1_speed_bp,
                        phase2_speed_bp,
                        start_bloodlust,
                        ..
                    } => {
                        let speed = if boss_phase >= 2 {
                            phase2_speed_bp
                        } else {
                            phase1_speed_bp
                        };
                        Some((speed, Some(start_bloodlust)))
                    }
                    _ => None,
                },
                _ => None,
            };
            if let Some((speed_bonus_bp, hoolay_start_bloodlust)) = rage_spec {
                let state = &mut self.units[enemy].enemy_state;
                let was_raging = state.moon_rage;
                state.moon_rage = true;
                state.speed_ratio_bonus_bp = speed_bonus_bp;
                if let Some(start_bloodlust) = hoolay_start_bloodlust {
                    state.hoolay_bloodlust = start_bloodlust;
                    if boss_phase >= 2 {
                        state.ai_flag = 5;
                    }
                }
                if !was_raging {
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(enemy),
                        Some(enemy),
                    );
                }
                if hoolay_start_bloodlust.is_some() {
                    self.advance(enemy, 10_000);
                }
            }
        }
    }

    pub(in crate::battle) fn end_enemy_moon_rage(&mut self) {
        self.enemy_moon_rage_active = false;
        self.enemy_moon_rage_countdown = None;
        self.enemy_bloodlust_stacks = 0;
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            let is_hoolay = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::HoolayWarhead { .. })
            );
            let state = &mut self.units[enemy].enemy_state;
            if state.moon_rage {
                state.moon_rage = false;
                state.speed_ratio_bonus_bp = 0;
                state.hoolay_bloodlust = 0;
                if is_hoolay {
                    state.ai_flag = 1;
                }
                if self.units[enemy].hp > 0 {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(enemy),
                        Some(enemy),
                    );
                }
            }
        }
    }

    pub(in crate::battle) fn activate_initial_war_armor_halos(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        let mut activated = false;
        for enemy in enemies {
            if self.units[enemy].hp > 0
                && self.units[enemy].enemy_state.has_war_armor()
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(
                            kit.passive,
                            EnemyPassiveKind::WarArmor {
                                choir_halo_bonus_layers,
                                ..
                            } if choir_halo_bonus_layers > 0
                        )
                )
            {
                self.units[enemy].enemy_state.war_armor_halo_active = true;
                activated = true;
                break;
            }
        }
        if activated {
            self.refresh_war_armor_halos(true);
        }
    }

    pub(in crate::battle) fn refresh_war_armor_halos(&mut self, add_current_delta: bool) {
        let enemies: Vec<_> = self.enemies().collect();
        let active_choirs: Vec<(usize, u8)> = enemies
            .iter()
            .copied()
            .filter_map(|enemy| {
                if self.units[enemy].hp == 0
                    || !self.units[enemy].enemy_state.war_armor_halo_active
                    || !self.units[enemy].enemy_state.has_war_armor()
                {
                    return None;
                }
                match &self.plan.units[enemy].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::WarArmor {
                            choir_halo_bonus_layers,
                            ..
                        } if choir_halo_bonus_layers > 0 => Some((enemy, choir_halo_bonus_layers)),
                        _ => None,
                    },
                    _ => None,
                }
            })
            .collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let has_war_armor_passive = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(
                        kit.passive,
                        EnemyPassiveKind::WarArmor { .. } | EnemyPassiveKind::NikadorBoss { .. }
                    )
            );
            if !has_war_armor_passive {
                continue;
            }
            let new_bonus = active_choirs
                .iter()
                .filter(|&&(source, _)| source != enemy)
                .map(|&(_, bonus)| bonus)
                .max()
                .unwrap_or(0);
            let state = &mut self.units[enemy].enemy_state;
            let old_bonus = state.war_armor_halo_bonus;
            state.war_armor_halo_bonus = new_bonus;
            if add_current_delta && new_bonus > old_bonus && state.war_armor_layers > 0 {
                let delta = new_bonus - old_bonus;
                let max_layers = state.effective_war_armor_max();
                state.war_armor_layers =
                    state.war_armor_layers.saturating_add(delta).min(max_layers);
            } else {
                let max_layers = state.effective_war_armor_max();
                state.war_armor_layers = state.war_armor_layers.min(max_layers);
            }
        }
    }
}
