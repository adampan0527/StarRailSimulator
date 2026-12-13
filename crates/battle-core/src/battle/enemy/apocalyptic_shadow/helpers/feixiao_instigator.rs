//! Apocalyptic Shadow Feixiao and Instigator boss helpers.

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EnemyDebuffKind;
use crate::battle::enemy::EnemyOnHit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

use crate::battle::resolve::gauge_for;

impl Battle<'_> {
    pub(in crate::battle) fn init_as_feixiao_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "2032042", None);
        self.summon_specific_enemy(boss, "2032052", None);
        self.summon_specific_enemy(boss, "2032062", None);
    }

    pub(in crate::battle) fn as_feixiao_on_cursed_ally_action(&mut self, actor: usize) {
        self.units[actor].as_feixiao_wolf_bloodlust = self.units[actor]
            .as_feixiao_wolf_bloodlust
            .saturating_add(1);
        self.units[actor].as_feixiao_cursed_turns =
            self.units[actor].as_feixiao_cursed_turns.saturating_sub(1);
        if self.units[actor].as_feixiao_wolf_bloodlust >= 2
            || self.units[actor].as_feixiao_cursed_turns == 0
        {
            self.units[actor].as_feixiao_cursed_turns = 0;
            self.units[actor].as_feixiao_wolf_bloodlust = 0;
            // 【吞天】: advance all alive allies by 100% and clear curse.
            let allies: Vec<_> = self
                .allies()
                .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
                .collect();
            for ally in allies {
                self.shift_gauge(actor, ally, 0, true);
            }
        }
    }

    pub(in crate::battle) fn as_feixiao_enhance_resonate(
        &mut self,
        actor: usize,
        delay_ratio_bp: u32,
    ) {
        self.units[actor].enemy_state.extra_action_enabled = true;
        self.units[actor].enemy_state.next_turn_delay_ratio_bp = Some(delay_ratio_bp);
        let cursor = self.units[actor].enemy_state.as_feixiao_resonance_cursor % 3;
        self.units[actor].enemy_state.as_feixiao_resonance_cursor = (cursor + 1) % 3;
        let part_id = match cursor {
            0 => "2032042",
            1 => "2032052",
            _ => "2032062",
        };
        if let Some(part) = self.enemies().find(|&u| {
            u != actor
                && self.units[u].hp > 0
                && self.units[u].enemy_state.summon_owner == Some(actor)
                && self.is_official_enemy_id(u, part_id)
        }) {
            let max_t = self.plan.units[part].kit.max_toughness();
            if self.units[part].toughness < max_t {
                self.set_toughness(actor, part, max_t);
            }
            self.units[part].enemy_state.as_feixiao_part_resonant = true;
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(part),
            );
        }
    }

    pub(in crate::battle) fn as_feixiao_charge_all_parts(
        &mut self,
        actor: usize,
        delay_ratio_bp: u32,
    ) {
        self.units[actor].enemy_state.as_feixiao_charging = true;
        self.units[actor].enemy_state.extra_action_enabled = false;
        self.units[actor].enemy_state.next_turn_delay_ratio_bp = Some(delay_ratio_bp);
        let parts: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != actor
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(actor)
            })
            .collect();
        for part in parts {
            let max_t = self.plan.units[part].kit.max_toughness();
            if self.units[part].toughness < max_t {
                self.set_toughness(actor, part, max_t);
            }
            self.units[part].enemy_state.as_feixiao_part_resonant = true;
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(part),
            );
        }
    }

    pub(in crate::battle) fn as_feixiao_tempest_ultimate(
        &mut self,
        actor: usize,
        element: Element,
        base_multiplier_bp: u32,
        per_part_multiplier_bp: u32,
        sp_hit_milli: u32,
    ) {
        self.units[actor].enemy_state.as_feixiao_charging = false;
        self.units[actor].enemy_state.extra_action_enabled = false;
        let parts: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != actor
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(actor)
            })
            .collect();
        let mut unbroken_count = 0_u32;
        let mut head_unbroken = false;
        let mut tail_unbroken = false;
        for &part in &parts {
            if self.units[part].toughness > 0 {
                unbroken_count = unbroken_count.saturating_add(1);
                if self.is_official_enemy_id(part, "2032042") {
                    head_unbroken = true;
                } else if self.is_official_enemy_id(part, "2032062") {
                    tail_unbroken = true;
                }
            }
            self.units[part].enemy_state.as_feixiao_part_resonant = false;
        }
        let total_mult_bp = base_multiplier_bp
            .saturating_add(per_part_multiplier_bp.saturating_mul(unbroken_count));
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let targets: Vec<_> = allies
            .iter()
            .map(|&unit| (unit, total_mult_bp, sp_hit_milli))
            .collect();
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
            for &ally in &allies {
                if self.units[ally].hp == 0 {
                    continue;
                }
                if head_unbroken {
                    self.apply_debuff(actor, ally, DebuffKind::Outrage, 0, 1);
                }
                if tail_unbroken {
                    self.apply_debuff(actor, ally, DebuffKind::Weaken, 2_000, 2);
                }
            }
        }
    }

    pub(in crate::battle) fn as_feixiao_wolf_curse(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    ) {
        self.units[actor].enemy_state.as_feixiao_skill09_prepare = false;
        self.units[actor].enemy_state.extra_action_enabled = false;
        if let Some(target) = self.select_official_enemy_target(actor) {
            self.resolve_official_enemy_single_hit(
                actor,
                target,
                element,
                multiplier_bp,
                sp_hit_milli,
                None,
            );
            if self.units[target].hp > 0 {
                self.units[target].as_feixiao_cursed_turns = 2;
                self.units[target].as_feixiao_wolf_bloodlust = 0;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn as_feixiao_part_attack(
        &mut self,
        actor: usize,
        part_kind: u8,
        element: Element,
        normal_mult_bp: u32,
        resonant_mult_bp: u32,
        blast: bool,
        sp_hit_milli: u32,
    ) {
        let resonant = self.units[actor].enemy_state.as_feixiao_part_resonant;
        self.units[actor].enemy_state.as_feixiao_part_resonant = false;
        let mult_bp = if resonant {
            resonant_mult_bp
        } else {
            normal_mult_bp
        };
        let on_hit = if resonant {
            match part_kind {
                0 => Some(EnemyOnHit::Outrage {
                    base_chance_bp: 10_000,
                    turns: 1,
                }),
                2 => Some(EnemyOnHit::Debuff {
                    kind: EnemyDebuffKind::Weaken,
                    base_chance_bp: 10_000,
                    magnitude_bp: 2_000,
                    turns: 2,
                }),
                _ => None,
            }
        } else {
            None
        };
        if blast {
            if let Some(primary) = self.select_official_enemy_target(actor) {
                let adj_mult_bp = mult_bp / 2;
                let targets = self.blast_enemy_targets(
                    primary,
                    mult_bp,
                    adj_mult_bp,
                    sp_hit_milli,
                    sp_hit_milli,
                );
                self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, on_hit);
            }
        } else {
            let allies: Vec<_> = self
                .allies()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect();
            let targets: Vec<_> = allies
                .iter()
                .map(|&unit| (unit, mult_bp, sp_hit_milli))
                .collect();
            if let Some(&(primary, _, _)) = targets.first() {
                self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, on_hit);
            }
        }
    }

    pub(in crate::battle) fn as_feixiao_on_boss_broken(
        &mut self,
        actor: usize,
        boss: usize,
        broken_vuln_bp: u32,
        break_delay_bp: u32,
        break_heal_bp: u32,
    ) {
        {
            let state = &mut self.units[boss].enemy_state;
            state.damage_reduction_bp = 0;
            state.as_feixiao_charging = false;
            if !state.as_feixiao_broken_vuln_active {
                state.as_feixiao_broken_vuln_active = true;
                state.incoming_vulnerability_bp = state
                    .incoming_vulnerability_bp
                    .saturating_add(broken_vuln_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::Vulnerability),
                    Some(actor),
                    Some(boss),
                );
            }
        }
        if self.units[boss].hp > 0 && break_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(u16::try_from(break_delay_bp).unwrap_or(3_500)));
            self.shift_gauge(actor, boss, delayed, false);
        }
        // Break all alive parts when Boss is broken.
        let parts: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != boss
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(boss)
            })
            .collect();
        for part in parts {
            self.units[part].enemy_state.as_feixiao_part_resonant = false;
            if self.units[part].toughness > 0 {
                self.set_toughness(actor, part, 0);
            }
        }
        // Apocalyptic Shadow Steadfast Safeguard break reward: cleanse control, heal, 100% advance.
        let allies: Vec<_> = self
            .allies()
            .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
            .collect();
        for ally in allies {
            self.cleanse_control(actor, ally);
            let heal = percentage_of(self.effective_max_hp(ally), break_heal_bp);
            if heal > 0 {
                self.heal_unit(actor, ally, heal);
            }
            self.shift_gauge(actor, ally, 0, true);
        }
    }

    pub(in crate::battle) fn as_feixiao_on_part_broken(&mut self, actor: usize, part: usize) {
        let was_resonant = self.units[part].enemy_state.as_feixiao_part_resonant;
        self.units[part].enemy_state.as_feixiao_part_resonant = false;
        let Some(boss) = self.units[part].enemy_state.summon_owner else {
            return;
        };
        if self.units[boss].hp == 0 {
            return;
        }
        let (part_break_toughness, resonance_break_advance_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsFeixiaoShadowGeneral {
                    part_break_toughness,
                    resonance_break_advance_bp,
                    ..
                } => (part_break_toughness, resonance_break_advance_bp),
                _ => return,
            },
            _ => return,
        };
        if was_resonant && resonance_break_advance_bp > 0 {
            let delta = gauge_for(u16::try_from(resonance_break_advance_bp).unwrap_or(1_000));
            let allies: Vec<_> = self
                .allies()
                .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
                .collect();
            for ally in allies {
                let next_gauge = self.units[ally].gauge_quanta.saturating_sub(delta);
                self.shift_gauge(actor, ally, next_gauge, true);
            }
        }
        if self.units[boss].toughness > 0 && !self.units[boss].enemy_state.toughness_locked {
            let next_t = self.units[boss]
                .toughness
                .saturating_sub(part_break_toughness);
            self.set_toughness(actor, boss, next_t);
            if next_t == 0 {
                self.on_enemy_weakness_broken(actor, boss);
            }
        }
    }

    // ---- Batch 34: 8015022 乘间抵隙的煽动者 (AS Instigator / Phantylia) ----

    pub(in crate::battle) fn init_as_instigator_wave(&mut self, _boss: usize) {}

    pub(in crate::battle) fn as_instigator_recompute_lotus_dr(&mut self, boss: usize) {
        if self.units[boss].hp == 0 {
            return;
        }
        let (unbroken_dr_bp, lotus_dr_per_unit_bp, max_lotus_dr_count) =
            match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AsInstigatorPhantylia {
                        unbroken_dr_bp,
                        lotus_dr_per_unit_bp,
                        max_lotus_dr_count,
                        ..
                    } => (unbroken_dr_bp, lotus_dr_per_unit_bp, max_lotus_dr_count),
                    _ => return,
                },
                _ => return,
            };
        let alive_lotuses = self
            .enemies()
            .filter(|&u| {
                u != boss
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(boss)
            })
            .count();
        let capped = u32::try_from(alive_lotuses)
            .unwrap_or(u32::from(max_lotus_dr_count))
            .min(u32::from(max_lotus_dr_count));
        let lotus_dr = lotus_dr_per_unit_bp.saturating_mul(capped);
        self.units[boss].enemy_state.as_instigator_lotus_dr_bp = lotus_dr;
        if self.units[boss].toughness > 0 {
            self.units[boss].enemy_state.damage_reduction_bp =
                unbroken_dr_bp.saturating_add(lotus_dr).min(9_000);
        }
    }

    pub(in crate::battle) fn as_instigator_summon_lotuses(&mut self, actor: usize, phase2: bool) {
        let abundance_id = if phase2 { "8012205" } else { "8012204" };
        self.summon_specific_enemy(actor, abundance_id, None);
        self.summon_specific_enemy(actor, abundance_id, None);
        self.summon_specific_enemy(actor, "8012214", None);
        self.summon_specific_enemy(actor, "8012214", None);
        if phase2 {
            self.units[actor].enemy_state.as_instigator_summon_times = self.units[actor]
                .enemy_state
                .as_instigator_summon_times
                .saturating_add(1);
        }
        // 【移花接木】: Boss enters Toughness Protection until any Lotus is defeated.
        self.units[actor].enemy_state.toughness_locked = true;
        self.as_instigator_recompute_lotus_dr(actor);
    }

    pub(in crate::battle) fn as_instigator_single_delay_trigger(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        delay_bp: u16,
        trigger_destruction: bool,
    ) {
        if let Some(target) = self.select_official_enemy_target(actor) {
            self.resolve_official_enemy_single_hit(
                actor,
                target,
                element,
                multiplier_bp,
                sp_hit_milli,
                Some(EnemyOnHit::ActionDelay {
                    base_chance_bp: 10_000,
                    delay_bp,
                }),
            );
            let lotuses: Vec<_> = self
                .enemies()
                .filter(|&u| {
                    u != actor
                        && self.units[u].hp > 0
                        && self.units[u].toughness > 0
                        && self.units[u].enemy_state.summon_owner == Some(actor)
                        && if trigger_destruction {
                            self.is_official_enemy_id(u, "8012214")
                        } else {
                            self.is_official_enemy_id(u, "8012204")
                                || self.is_official_enemy_id(u, "8012205")
                        }
                })
                .collect();
            for lotus in lotuses {
                if self.units[target].hp == 0 {
                    break;
                }
                if trigger_destruction {
                    self.apply_prana_siphon(lotus, target, 2_500, 2);
                } else {
                    self.units[target].energy_milli =
                        self.units[target].energy_milli.saturating_sub(5_000);
                }
            }
        }
    }

    pub(in crate::battle) fn as_instigator_phase2_all_delay_trigger(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        delay_bp: u16,
    ) {
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let targets: Vec<_> = allies
            .iter()
            .map(|&unit| (unit, multiplier_bp, 0))
            .collect();
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(
                actor,
                primary,
                &targets,
                element,
                Some(EnemyOnHit::ActionDelay {
                    base_chance_bp: 10_000,
                    delay_bp,
                }),
            );
            let lotuses: Vec<_> = self
                .enemies()
                .filter(|&u| {
                    u != actor
                        && self.units[u].hp > 0
                        && self.units[u].toughness > 0
                        && self.units[u].enemy_state.summon_owner == Some(actor)
                })
                .collect();
            for lotus in lotuses {
                if self.is_official_enemy_id(lotus, "8012214") {
                    if let Some(t) = self.select_official_enemy_target(lotus) {
                        self.apply_prana_siphon(lotus, t, 2_500, 2);
                    }
                } else if let Some(t) = self.select_official_enemy_target(lotus) {
                    self.units[t].energy_milli = self.units[t].energy_milli.saturating_sub(5_000);
                }
            }
        }
    }

    pub(in crate::battle) fn as_instigator_lock_allies(&mut self, actor: usize) {
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let has_lotus = self.enemies().any(|u| {
            u != actor
                && self.units[u].hp > 0
                && self.units[u].enemy_state.summon_owner == Some(actor)
        });
        if has_lotus && !allies.is_empty() {
            self.units[actor].enemy_state.multi_locked_targets = allies;
            self.units[actor].enemy_state.as_instigator_lotus_charge = true;
        }
    }

    pub(in crate::battle) fn as_instigator_calamity_ultimate(
        &mut self,
        actor: usize,
        element: Element,
        low_mult_bp: u32,
        high_mult_bp: u32,
        sp_hit_milli: u32,
    ) {
        let locked: Vec<_> = self.units[actor]
            .enemy_state
            .multi_locked_targets
            .iter()
            .copied()
            .filter(|&u| self.can_enemy_target(u))
            .collect();
        self.units[actor].enemy_state.multi_locked_targets.clear();
        self.units[actor].enemy_state.as_instigator_lotus_charge = false;
        let targets_list = if locked.is_empty() {
            self.allies()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect::<Vec<_>>()
        } else {
            locked
        };
        let mult_bp = if targets_list.len() >= 3 {
            high_mult_bp
        } else {
            low_mult_bp
        };
        let targets: Vec<_> = targets_list
            .iter()
            .map(|&unit| (unit, mult_bp, sp_hit_milli))
            .collect();
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
        }
    }

    pub(in crate::battle) fn as_instigator_abundance_lotus_act(
        &mut self,
        actor: usize,
        energy_drain_milli: u32,
        phase2: bool,
    ) {
        if phase2
            && let Some(boss) = self.units[actor].enemy_state.summon_owner
            && self.units[boss].hp > 0
            && self.units[boss].enemy_state.as_instigator_lotus_charge
        {
            self.as_instigator_calamity_ultimate(boss, Element::Imaginary, 55_000, 60_000, 30_000);
            return;
        }
        if let Some(target) = self.select_official_enemy_target(actor) {
            self.units[target].energy_milli = self.units[target]
                .energy_milli
                .saturating_sub(energy_drain_milli);
        }
    }

    pub(in crate::battle) fn as_instigator_destruction_lotus_act(
        &mut self,
        actor: usize,
        prana_bp: u32,
        prana_turns: u32,
        base_chance_bp: u32,
        sp_hit_milli: u32,
    ) {
        if let Some(boss) = self.units[actor].enemy_state.summon_owner
            && self.units[boss].hp > 0
            && self.units[boss].enemy_state.as_instigator_lotus_charge
        {
            self.as_instigator_calamity_ultimate(boss, Element::Imaginary, 55_000, 60_000, 30_000);
            return;
        }
        if let Some(target) = self.select_official_enemy_target(actor) {
            if sp_hit_milli > 0 {
                self.gain_energy(actor, target, sp_hit_milli);
            }
            if self.roll_effect(actor, target, base_chance_bp) {
                self.apply_prana_siphon(actor, target, prana_bp, prana_turns);
            }
        }
    }

    pub(in crate::battle) fn as_instigator_on_boss_broken(
        &mut self,
        actor: usize,
        boss: usize,
        broken_vuln_bp: u32,
        break_delay_bp: u32,
        break_heal_bp: u32,
    ) {
        {
            let state = &mut self.units[boss].enemy_state;
            state.damage_reduction_bp = 0;
            state.as_instigator_lotus_charge = false;
            state.multi_locked_targets.clear();
            if !state.as_instigator_broken_vuln_active {
                state.as_instigator_broken_vuln_active = true;
                state.incoming_vulnerability_bp = state
                    .incoming_vulnerability_bp
                    .saturating_add(broken_vuln_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::Vulnerability),
                    Some(actor),
                    Some(boss),
                );
            }
        }
        if self.units[boss].hp > 0 && break_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(u16::try_from(break_delay_bp).unwrap_or(5_000)));
            self.shift_gauge(actor, boss, delayed, false);
        }
        // Breaking Boss immediately breaks all alive Lotuses.
        let lotuses: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != boss
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(boss)
            })
            .collect();
        for lotus in lotuses {
            if self.units[lotus].toughness > 0 {
                self.set_toughness(actor, lotus, 0);
                self.on_enemy_weakness_broken(actor, lotus);
            }
        }
        // Apocalyptic Shadow Steadfast Safeguard break reward: cleanse control, heal, 100% advance.
        let allies: Vec<_> = self
            .allies()
            .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
            .collect();
        for ally in allies {
            self.cleanse_control(actor, ally);
            let heal = percentage_of(self.effective_max_hp(ally), break_heal_bp);
            if heal > 0 {
                self.heal_unit(actor, ally, heal);
            }
            self.shift_gauge(actor, ally, 0, true);
        }
    }

    pub(in crate::battle) fn as_instigator_on_lotus_defeated(
        &mut self,
        actor: usize,
        lotus: usize,
    ) {
        let Some(boss) = self.units[lotus].enemy_state.summon_owner else {
            return;
        };
        if self.units[boss].hp == 0 {
            return;
        }
        // 【移花接木】: Defeating any Lotus removes Toughness Protection on Boss.
        self.units[boss].enemy_state.toughness_locked = false;
        self.as_instigator_recompute_lotus_dr(boss);
        // If all Lotuses are defeated, cancel pending 【空劫】 charge.
        let any_lotus_alive = self.enemies().any(|u| {
            u != boss
                && self.units[u].hp > 0
                && self.units[u].enemy_state.summon_owner == Some(boss)
        });
        if !any_lotus_alive {
            self.units[boss].enemy_state.as_instigator_lotus_charge = false;
            self.units[boss].enemy_state.multi_locked_targets.clear();
        }
        let (abundance_max_stacks, destruction_max_stacks) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsInstigatorPhantylia {
                    abundance_max_stacks,
                    destruction_max_stacks,
                    ..
                } => (abundance_max_stacks, destruction_max_stacks),
                _ => return,
            },
            _ => return,
        };
        let passive = match &self.plan.units[lotus].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => return,
        };
        let (boss_hp_bp, boss_toughness) = match passive {
            EnemyPassiveKind::AsInstigatorAbundanceLotus {
                death_boss_hp_bp,
                death_boss_toughness,
                death_team_energy_milli,
                ..
            } => {
                // 【丰饶增益】: +1 stack if team has not locked into 【毁灭增益】.
                if self.as_instigator_destruction_stacks == 0 {
                    self.as_instigator_abundance_stacks = self
                        .as_instigator_abundance_stacks
                        .saturating_add(1)
                        .min(abundance_max_stacks);
                }
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
                    .collect();
                for ally in allies {
                    self.gain_energy(actor, ally, death_team_energy_milli);
                }
                (death_boss_hp_bp, death_boss_toughness)
            }
            EnemyPassiveKind::AsInstigatorDestructionLotus {
                death_boss_hp_bp,
                death_boss_toughness,
                death_team_heal_bp,
                ..
            } => {
                // 【毁灭增益】: +1 stack if team has not locked into 【丰饶增益】.
                if self.as_instigator_abundance_stacks == 0 {
                    self.as_instigator_destruction_stacks = self
                        .as_instigator_destruction_stacks
                        .saturating_add(1)
                        .min(destruction_max_stacks);
                }
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
                    .collect();
                for ally in allies {
                    while self.dispel_one(actor, ally) {}
                    let heal = percentage_of(self.effective_max_hp(ally), death_team_heal_bp);
                    if heal > 0 {
                        self.heal_unit(actor, ally, heal);
                    }
                }
                (death_boss_hp_bp, death_boss_toughness)
            }
            _ => return,
        };
        // Deal fixed HP damage and toughness damage to Boss.
        let fixed_dmg = percentage_of(self.effective_max_hp(boss), boss_hp_bp).max(1);
        let before = self.units[boss].hp;
        let after = before.saturating_sub(fixed_dmg);
        self.units[boss].hp = after;
        self.enemy_hp_lost = self.enemy_hp_lost.saturating_add(before - after);
        self.emit(
            EventKind::Damage {
                kind: DamageKind::Additional,
                amount: fixed_dmg,
                hp_loss: before - after,
                absorbed: 0,
                critical: false,
            },
            Some(actor),
            Some(boss),
        );
        if after == 0 && !self.try_boss_phase_transition(boss) {
            self.confirm_defeat(actor, boss);
            return;
        }
        if self.units[boss].hp > 0
            && self.units[boss].toughness > 0
            && !self.units[boss].enemy_state.toughness_locked
        {
            let next_t = self.units[boss].toughness.saturating_sub(boss_toughness);
            self.set_toughness(actor, boss, next_t);
            if next_t == 0 {
                self.on_enemy_weakness_broken(actor, boss);
            }
        }
    }
}
