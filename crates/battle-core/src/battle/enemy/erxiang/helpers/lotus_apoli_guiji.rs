//! Evil Lotus, Apoli, and Guiji boss helpers.

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::SummonTurn;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;
use crate::fixture::Element;
use crate::fixture::GAUGE_FULL;

use crate::battle::resolve::gauge_for;

impl Battle<'_> {
    pub(in crate::battle) fn evil_lotus_init_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "5022010", None);
        self.summon_specific_enemy(boss, "5022010", None);
    }

    pub(in crate::battle) fn evil_lotus_grant_severance(&mut self, ally: usize) {
        let crit_dmg_bp = self.units[ally].evil_lotus_severance_crit_dmg_bp;
        let duration = self.units[ally].evil_lotus_severance_duration.max(1);
        self.units[ally].evil_lotus_severance_turns = u8::try_from(duration).unwrap_or(2);
        self.apply_ally_buff(
            ally,
            ally,
            crate::battle::support::AllyBuffKind::CritDamage,
            crit_dmg_bp,
            duration,
        );
    }

    pub(in crate::battle) fn evil_lotus_apply_puppet(
        &mut self,
        caster: usize,
        target: usize,
        turns: u8,
    ) {
        if self.units[target].hp == 0 || self.units[target].evil_lotus_severance_turns > 0 {
            return;
        }
        self.units[target].evil_lotus_happiness_stacks = 0;
        self.units[target].evil_lotus_puppet_turns = turns.max(1);
        self.emit(
            EventKind::StatusApplied(StatusKind::Fear),
            Some(caster),
            Some(target),
        );
    }

    pub(in crate::battle) fn evil_lotus_on_ally_turn_start(&mut self, actor: usize) {
        if self.units[actor].hp == 0 {
            return;
        }
        if self.units[actor].evil_lotus_happiness_stacks > 0 {
            let gain = self.units[actor].evil_lotus_happiness_turn_gain;
            self.units[actor].evil_lotus_happiness_stacks = self.units[actor]
                .evil_lotus_happiness_stacks
                .saturating_add(gain);
            if let Some(boss) = self
                .enemies()
                .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5024010"))
            {
                self.summon_specific_enemy(boss, "5022010", None);
            }
        }
        if self.units[actor].evil_lotus_puppet_turns > 0 {
            let source = self
                .enemies()
                .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5024010"))
                .unwrap_or(actor);
            let use_outrage = self.rng.below(2) == 0;
            let control = if use_outrage {
                DebuffKind::Outrage
            } else {
                DebuffKind::Dominated {
                    damage_ratio_bp: 10_000,
                }
            };
            self.apply_debuff(source, actor, control, 0, 1);
            let crit_chance = self.units[actor].evil_lotus_crit_punchline_chance_bp;
            let punchlines = if (self.rng.below(10_000) as u32) < crit_chance {
                4
            } else {
                2
            };
            self.grant_punchline_from_enemy(source, punchlines);
        }
    }

    pub(in crate::battle) fn evil_lotus_on_ally_attack(&mut self, actor: usize) {
        if self.units[actor].evil_lotus_happiness_stacks == 0 || self.units[actor].hp == 0 {
            return;
        }
        self.units[actor].evil_lotus_happiness_stacks -= 1;
        if self.units[actor].evil_lotus_happiness_stacks == 0 {
            self.evil_lotus_grant_severance(actor);
        }
    }

    pub(in crate::battle) fn evil_lotus_on_ally_turn_end(&mut self, actor: usize) {
        if self.units[actor].evil_lotus_happiness_stacks > 0
            && self.units[actor].evil_lotus_happiness_stacks
                >= self.units[actor].evil_lotus_happiness_threshold
        {
            let duration = self.units[actor].evil_lotus_puppet_duration;
            let source = self
                .enemies()
                .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5024010"))
                .unwrap_or(actor);
            self.evil_lotus_apply_puppet(source, actor, duration);
        }
        if self.units[actor].evil_lotus_puppet_turns > 0 {
            self.units[actor].evil_lotus_puppet_turns -= 1;
        }
        if self.units[actor].evil_lotus_severance_turns > 0 {
            self.units[actor].evil_lotus_severance_turns -= 1;
        }
    }

    pub(in crate::battle) fn evil_lotus_on_bud_defeated(&mut self, bud: usize) {
        let punchline = match &self.plan.units[bud].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::EvilLotusBudMockery { death_punchline } => death_punchline,
                _ => 5,
            },
            _ => 5,
        };
        if punchline > 0 {
            self.grant_punchline_from_enemy(bud, punchline);
        }
        if let Some(owner) = self.units[bud].enemy_state.summon_owner
            && self.units[owner].hp > 0
        {
            self.units[bud].enemy_state.dormant_summon = true;
        }
    }

    pub(in crate::battle) fn evil_lotus_on_enemy_defeated(&mut self) {
        let bosses: Vec<_> = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5024010"))
            .collect();
        for boss in bosses {
            let (threshold, vuln_bp, vuln_turns) = match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::EvilLotusLaughStop {
                        defeat_threshold,
                        vuln_bp,
                        vuln_turns,
                        ..
                    } => (defeat_threshold.max(1), vuln_bp, vuln_turns.max(1)),
                    _ => continue,
                },
                _ => continue,
            };
            self.units[boss].enemy_state.evil_lotus_defeat_counter = self.units[boss]
                .enemy_state
                .evil_lotus_defeat_counter
                .saturating_add(1);
            if self.units[boss].enemy_state.evil_lotus_defeat_counter >= threshold {
                self.units[boss].enemy_state.evil_lotus_defeat_counter = 0;
                if self.units[boss].enemy_state.evil_lotus_smile_stacks > 0 {
                    self.units[boss].enemy_state.evil_lotus_smile_stacks = 0;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(boss),
                        Some(boss),
                    );
                }
                let living_enemies: Vec<_> =
                    self.enemies().filter(|&u| self.units[u].hp > 0).collect();
                for enemy in living_enemies {
                    self.apply_debuff(boss, enemy, DebuffKind::Vulnerability, vuln_bp, vuln_turns);
                }
            }
        }
    }

    pub(in crate::battle) fn init_apoli_wave(&mut self, apoli: usize) {
        let phase1_speed = match &self.plan.units[apoli].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::ApoliFallenBlood {
                    phase1_mitosis_speed,
                    ..
                } => phase1_mitosis_speed,
                _ => return,
            },
            _ => return,
        };
        self.enemy_apoli_mitosis_countdown = Some(SummonTurn {
            name: "apoli_mitosis",
            speed_micros: u64::from(phase1_speed) * 1_000_000,
            gauge_quanta: GAUGE_FULL,
            can_advance: false,
            advanced_to_front: false,
        });
        self.enemy_apoli_instability_countdown = None;
    }

    pub(in crate::battle) fn resolve_apoli_mitosis_turn(&mut self) {
        let Some(countdown) = &mut self.enemy_apoli_mitosis_countdown else {
            return;
        };
        countdown.gauge_quanta = GAUGE_FULL;
        countdown.advanced_to_front = false;
        let Some(apoli) = self
            .enemies()
            .find(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "5034010"))
        else {
            self.enemy_apoli_mitosis_countdown = None;
            return;
        };
        self.apoli_summon_sprouts(apoli, 2);
    }

    pub(in crate::battle) fn apoli_summon_sprouts(&mut self, apoli: usize, max_to_spawn: usize) {
        let dormant_slots: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != apoli
                    && self.units[u].hp == 0
                    && self.units[u].enemy_state.dormant_summon
                    && self.is_official_enemy_id(u, "5032010")
            })
            .take(max_to_spawn)
            .collect();
        for slot in dormant_slots {
            self.activate_dormant_summon(apoli, slot, false, None);
        }
    }

    pub(in crate::battle) fn resolve_apoli_instability_turn(&mut self) {
        let Some(countdown) = &mut self.enemy_apoli_instability_countdown else {
            return;
        };
        countdown.gauge_quanta = GAUGE_FULL;
        countdown.advanced_to_front = false;
        let Some(apoli) = self
            .enemies()
            .find(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "5034010"))
        else {
            self.enemy_apoli_instability_countdown = None;
            return;
        };
        let (per_charge_bp, break_dmg_bp) = match &self.plan.units[apoli].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::ApoliFallenBlood {
                    instability_per_charge_bp,
                    barrier_break_dmg_bp,
                    ..
                } => (instability_per_charge_bp, barrier_break_dmg_bp),
                _ => return,
            },
            _ => return,
        };
        if self.units[apoli].enemy_state.apoli_barrier_hp == 0 {
            self.enemy_apoli_instability_countdown = None;
            return;
        }
        let charges = std::mem::take(&mut self.units[apoli].enemy_state.apoli_instability_charges);
        if charges == 0 {
            return;
        }
        let barrier_dmg = percentage_of(
            self.units[apoli].enemy_state.apoli_barrier_max,
            per_charge_bp.saturating_mul(u32::from(charges)),
        );
        if barrier_dmg > 0 {
            let after = self.units[apoli]
                .enemy_state
                .apoli_barrier_hp
                .saturating_sub(barrier_dmg);
            self.units[apoli].enemy_state.apoli_barrier_hp = after;
            if after == 0 {
                self.apoli_break_barrier(apoli, apoli, break_dmg_bp);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn apoli_on_damaged(
        &mut self,
        attacker: usize,
        apoli: usize,
        kind: DamageKind,
        hp_loss: u32,
        phase1_hit_advance_bp: u32,
        barrier_hp_threshold_bp: u32,
        barrier_dr_bp: u32,
        barrier_speed_bp: u32,
        barrier_break_dmg_bp: u32,
    ) {
        if self.is_party_unit(attacker) {
            let sprouts: Vec<_> = self
                .enemies()
                .filter(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "5032010"))
                .collect();
            let in_phase1 = self.units[apoli].enemy_state.boss_phase <= 1;
            let is_new_attack =
                self.units[apoli].enemy_state.last_hit_attack_index != self.attack_index;
            if is_new_attack {
                self.units[apoli].enemy_state.last_hit_attack_index = self.attack_index;
            }
            for sprout in sprouts {
                self.units[sprout].enemy_state.locked_target = Some(attacker);
                if in_phase1 && is_new_attack && phase1_hit_advance_bp > 0 {
                    let advance = u16::try_from(phase1_hit_advance_bp).unwrap_or(u16::MAX);
                    self.shift_gauge(apoli, sprout, gauge_for(advance), true);
                }
            }
        }
        let phase = self.units[apoli].enemy_state.boss_phase;
        if self.units[apoli].enemy_state.apoli_barrier_hp > 0 {
            // While Blood-Brain Barrier is active, incoming damage chips the barrier.
            // Because 98% DR reduces hp_loss, recover approximate pre-DR damage; Elation deals 3x barrier damage.
            let dr_factor = 10_000_u32.saturating_sub(barrier_dr_bp).max(100);
            let pre_dr = u32::try_from(u64::from(hp_loss) * 10_000 / u64::from(dr_factor))
                .unwrap_or(u32::MAX);
            let barrier_chip = if kind == DamageKind::Elation {
                pre_dr.saturating_mul(3)
            } else {
                pre_dr
            };
            let after = self.units[apoli]
                .enemy_state
                .apoli_barrier_hp
                .saturating_sub(barrier_chip);
            self.units[apoli].enemy_state.apoli_barrier_hp = after;
            if after == 0 {
                self.apoli_break_barrier(attacker, apoli, barrier_break_dmg_bp);
            }
            return;
        }
        if self.units[apoli].enemy_state.apoli_barrier_triggered_phase < phase {
            let max_hp = self.effective_max_hp(apoli).max(1);
            if u64::from(self.units[apoli].hp) * 10_000
                <= u64::from(max_hp) * u64::from(barrier_hp_threshold_bp)
            {
                let barrier_max = percentage_of(max_hp, 3_500).max(1);
                let state = &mut self.units[apoli].enemy_state;
                state.apoli_barrier_triggered_phase = phase;
                state.apoli_barrier_max = barrier_max;
                state.apoli_barrier_hp = barrier_max;
                state.apoli_instability_charges = 0;
                state.toughness_locked = true;
                state.damage_reduction_bp = barrier_dr_bp;
                if phase >= 2 {
                    state.speed_ratio_bonus_bp =
                        state.speed_ratio_bonus_bp.saturating_add(barrier_speed_bp);
                }
                self.enemy_apoli_instability_countdown = Some(SummonTurn {
                    name: "apoli_instability",
                    speed_micros: 100 * 1_000_000,
                    gauge_quanta: GAUGE_FULL,
                    can_advance: false,
                    advanced_to_front: false,
                });
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(apoli),
                    Some(apoli),
                );
            }
        }
    }

    pub(in crate::battle) fn apoli_break_barrier(
        &mut self,
        attacker: usize,
        apoli: usize,
        break_dmg_bp: u32,
    ) {
        let barrier_speed_bp = match &self.plan.units[apoli].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::ApoliFallenBlood {
                    barrier_speed_bp, ..
                } => barrier_speed_bp,
                _ => 0,
            },
            _ => 0,
        };
        let phase = self.units[apoli].enemy_state.boss_phase;
        let state = &mut self.units[apoli].enemy_state;
        state.apoli_barrier_hp = 0;
        state.apoli_barrier_max = 0;
        state.apoli_instability_charges = 0;
        state.toughness_locked = false;
        state.damage_reduction_bp = 0;
        if phase >= 2 {
            state.speed_ratio_bonus_bp =
                state.speed_ratio_bonus_bp.saturating_sub(barrier_speed_bp);
        }
        self.enemy_apoli_instability_countdown = None;
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(attacker),
            Some(apoli),
        );
        if self.units[apoli].hp > 0 && break_dmg_bp > 0 {
            let dmg = percentage_of(self.effective_max_hp(apoli), break_dmg_bp).max(1);
            let before = self.units[apoli].hp;
            let applied = before.min(dmg);
            self.units[apoli].hp = before.saturating_sub(applied);
            self.emit(
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    amount: applied,
                    hp_loss: applied,
                    absorbed: 0,
                    critical: false,
                },
                Some(attacker),
                Some(apoli),
            );
            if self.units[apoli].hp == 0 && !self.try_boss_phase_transition(apoli) {
                self.confirm_defeat(attacker, apoli);
            }
        }
    }

    pub(in crate::battle) fn apoli_on_sprout_defeated(&mut self, attacker: usize, sprout: usize) {
        let Some(apoli) = self.enemies().find(|&u| {
            u != sprout && self.units[u].hp > 0 && self.is_official_enemy_id(u, "5034010")
        }) else {
            return;
        };
        let hp_loss_bp = match &self.plan.units[apoli].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::ApoliFallenBlood {
                    sprout_death_hp_loss_bp,
                    ..
                } => sprout_death_hp_loss_bp,
                _ => return,
            },
            _ => return,
        };
        if self.units[apoli].enemy_state.apoli_barrier_hp > 0 {
            self.units[apoli].enemy_state.apoli_instability_charges = self.units[apoli]
                .enemy_state
                .apoli_instability_charges
                .saturating_add(1);
        }
        if hp_loss_bp > 0 && self.units[apoli].hp > 0 {
            let loss = percentage_of(self.effective_max_hp(apoli), hp_loss_bp).max(1);
            let before = self.units[apoli].hp;
            let applied = before.min(loss);
            self.units[apoli].hp = before.saturating_sub(applied);
            self.emit(
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    amount: applied,
                    hp_loss: applied,
                    absorbed: 0,
                    critical: false,
                },
                Some(attacker),
                Some(apoli),
            );
            if self.units[apoli].hp == 0 && !self.try_boss_phase_transition(apoli) {
                self.confirm_defeat(attacker, apoli);
            }
        }
    }

    pub(in crate::battle) fn apoli_apply_decay_stack(
        &mut self,
        source: usize,
        target: usize,
        threshold: u8,
        phantom_turns: u8,
    ) {
        if !self.is_party_unit(target)
            || self.units[target].hp == 0
            || self.units[target].apoli_phantom_turns > 0
        {
            return;
        }
        self.units[target].apoli_decay_stacks =
            self.units[target].apoli_decay_stacks.saturating_add(1);
        if self.units[target].apoli_decay_stacks >= threshold.max(1) {
            self.units[target].apoli_decay_stacks = 0;
            self.units[target].apoli_phantom_turns = phantom_turns.max(1);
            self.units[target].departed = true;
            self.emit(
                EventKind::StatusApplied(StatusKind::Imprisoned),
                Some(source),
                Some(target),
            );
        }
    }

    pub(in crate::battle) fn apoli_cast_all_in_me(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hp_drain_bp: u32,
    ) {
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let targets: Vec<_> = allies
            .iter()
            .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
            .collect();
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
            if hp_drain_bp > 0 {
                for &unit in &allies {
                    if self.units[unit].hp > 0 && self.roll_status(actor, unit, 10_000, false) {
                        self.apply_prana_siphon(actor, unit, hp_drain_bp, 2);
                    }
                }
            }
        }
    }

    pub(in crate::battle) fn init_guiji_wave(&mut self, _guiji: usize) {
        self.enemy_guiji_guest_countdown = Some(SummonTurn {
            name: "guiji_guest",
            speed_micros: 90 * 1_000_000,
            gauge_quanta: GAUGE_FULL,
            can_advance: false,
            advanced_to_front: false,
        });
        self.enemy_guiji_showtime_countdown = None;
    }

    pub(in crate::battle) fn resolve_guiji_guest_turn(&mut self) {
        let Some(countdown) = &mut self.enemy_guiji_guest_countdown else {
            return;
        };
        countdown.gauge_quanta = GAUGE_FULL;
        countdown.advanced_to_front = false;
        let Some(guiji) = self
            .enemies()
            .find(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "8015030"))
        else {
            self.enemy_guiji_guest_countdown = None;
            return;
        };
        let dormant_slots: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != guiji
                    && self.units[u].hp == 0
                    && self.units[u].enemy_state.dormant_summon
                    && self.is_official_enemy_id(u, "8012040")
            })
            .take(2)
            .collect();
        for slot in dormant_slots {
            self.activate_dormant_summon(guiji, slot, false, None);
        }
    }

    pub(in crate::battle) fn resolve_guiji_showtime_turn(&mut self) {
        let Some(countdown) = &mut self.enemy_guiji_showtime_countdown else {
            return;
        };
        countdown.gauge_quanta = GAUGE_FULL;
        countdown.advanced_to_front = false;
        let Some(guiji) = self
            .enemies()
            .find(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "8015030"))
        else {
            self.enemy_guiji_showtime_countdown = None;
            return;
        };
        let (p2_mult, p3_mult, p3_drain, sp_milli) = match &self.plan.units[guiji].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::GuijiAsatPramad {
                    showtime_p2_multiplier_bp,
                    showtime_p3_multiplier_bp,
                    showtime_p3_hp_drain_bp,
                    showtime_sp_hit_milli,
                } => (
                    showtime_p2_multiplier_bp,
                    showtime_p3_multiplier_bp,
                    showtime_p3_hp_drain_bp,
                    showtime_sp_hit_milli,
                ),
                _ => return,
            },
            _ => return,
        };
        // Cleanse control debuffs & weakness break state on Guiji.
        self.units[guiji].frozen = None;
        self.units[guiji].entanglement = None;
        self.units[guiji].debuffs.retain(|d| !d.kind.is_control());
        let max_tough = self.plan.units[guiji].kit.max_toughness();
        if self.units[guiji].toughness < max_tough {
            self.set_toughness(guiji, guiji, max_tough);
        }
        let phase = self.units[guiji].enemy_state.boss_phase;
        if phase >= 3 {
            self.guiji_cast_showtime_ultimate(guiji, Element::Quantum, p3_mult, sp_milli, p3_drain);
        } else {
            self.guiji_cast_showtime_ultimate(guiji, Element::Quantum, p2_mult, sp_milli, 0);
        }
    }

    pub(in crate::battle) fn guiji_cast_showtime_ultimate(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hp_drain_bp: u32,
    ) {
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let targets: Vec<_> = allies
            .iter()
            .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
            .collect();
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
            if hp_drain_bp > 0 {
                for &unit in &allies {
                    if self.units[unit].hp > 0 && self.units[unit].shields.is_empty() {
                        self.apply_prana_siphon(actor, unit, hp_drain_bp, 2);
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Batch 32: Apocalyptic Shadow Bosses (8015012, 8025011, 1004014)
    // -------------------------------------------------------------------------
}
