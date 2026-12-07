//! Erxiang bosses (EvilLotus, Apoli, Guiji) skill resolution.

use crate::{
    DamageKind, Element, EventKind, StatusKind,
    battle::{
        Battle,
        combat_status::DebuffKind,
        enemy::{EnemyTurnFlow, OfficialEnemyKit},
        resolve::gauge_for,
        support::percentage_of,
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::erxiang) fn resolve_erxiang_bosses_b_skill(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::EvilLotusSpikeSingle { .. } | Skill::EvilLotusDrainAoe { .. } => {
                self.resolve_erxiang_bosses_b_skill_part1(actor, skill)
            }
            Skill::EvilLotusScatterPetals { .. } | Skill::EvilLotusCharge => {
                self.resolve_erxiang_bosses_b_skill_part2(actor, skill)
            }
            Skill::EvilLotusEmbraceAoe { .. }
            | Skill::ApoliHuntMark { .. }
            | Skill::ApoliHungerRoar { .. } => {
                self.resolve_erxiang_bosses_b_skill_part3(actor, skill)
            }
            Skill::ApoliMacroEcosystem { .. }
            | Skill::ApoliAllInMe { .. }
            | Skill::ApoliPhase1Ritual
            | Skill::GuijiFarceAoe { .. } => {
                self.resolve_erxiang_bosses_b_skill_part4(actor, skill)
            }
            Skill::GuijiMockingGaze { .. } | Skill::GuijiSetupPunchline { .. } => {
                self.resolve_erxiang_bosses_b_skill_part5(actor, skill)
            }
            Skill::GuijiDetonatePunchline { .. } | Skill::GuijiFateGamble => {
                self.resolve_erxiang_bosses_b_skill_part6(actor, skill)
            }
            Skill::GuijiExistenceOrb { .. } | Skill::GuijiShowtimeUltimate { .. } => {
                self.resolve_erxiang_bosses_b_skill_part7(actor, skill)
            }
        }
    }

    fn resolve_erxiang_bosses_b_skill_part1(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::EvilLotusSpikeSingle {
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let hits = [(target, multiplier_bp, sp_hit_milli)];
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        target,
                        &hits,
                        Element::Thunder,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::EvilLotusDrainAoe {
                drain_max_hp_bp,
                boss_heal_max_hp_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                let afflicted: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.can_enemy_target(unit)
                            && (self.units[unit].evil_lotus_happiness_stacks > 0
                                || self.units[unit].evil_lotus_puppet_turns > 0)
                    })
                    .collect();
                let mut total_heal = 0_u32;
                let boss_max_hp = self.effective_max_hp(actor);
                for unit in afflicted {
                    let drain = percentage_of(self.effective_max_hp(unit), drain_max_hp_bp).max(1);
                    let before = self.units[unit].hp;
                    let after = before.saturating_sub(drain);
                    let dealt = before.saturating_sub(after);
                    self.units[unit].hp = after;
                    if dealt > 0 {
                        self.emit(
                            EventKind::Damage {
                                kind: DamageKind::Direct,
                                amount: dealt,
                                hp_loss: dealt,
                                absorbed: 0,
                                critical: false,
                            },
                            Some(actor),
                            Some(unit),
                        );
                    }
                    if sp_hit_milli > 0 && self.units[unit].hp > 0 {
                        self.gain_energy(actor, unit, sp_hit_milli);
                    }
                    if after == 0 {
                        self.confirm_defeat(actor, unit);
                    }
                    let heal_piece = percentage_of(boss_max_hp, boss_heal_max_hp_bp).max(1);
                    total_heal = total_heal.saturating_add(heal_piece);
                }
                if total_heal > 0 && self.units[actor].hp > 0 {
                    self.heal_unit(actor, actor, total_heal);
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_bosses_b_skill_part2(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::EvilLotusScatterPetals {
                multiplier_bp,
                puppet_threshold,
                init_stacks,
                turn_start_stacks,
                target_count,
                crit_punchline_chance_bp,
                severance_crit_dmg_bp,
                severance_turns,
                puppet_turns,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                let mut candidates: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                candidates.sort_by_key(|&unit| {
                    (
                        self.units[unit].evil_lotus_puppet_turns > 0,
                        self.units[unit].evil_lotus_happiness_stacks > 0,
                    )
                });
                let count = usize::from(target_count.max(1)).min(candidates.len());
                let chosen = candidates[..count].to_vec();
                if let Some(&primary) = chosen.first() {
                    let hits: Vec<_> = chosen
                        .iter()
                        .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                        .collect();
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &hits,
                        Element::Thunder,
                        None,
                    );
                    for &unit in &chosen {
                        if self.units[unit].hp > 0 && self.units[unit].evil_lotus_puppet_turns == 0
                        {
                            let state = &mut self.units[unit];
                            state.evil_lotus_happiness_stacks = state
                                .evil_lotus_happiness_stacks
                                .saturating_add(init_stacks);
                            state.evil_lotus_happiness_threshold = puppet_threshold.max(1);
                            state.evil_lotus_happiness_turn_gain = turn_start_stacks;
                            state.evil_lotus_crit_punchline_chance_bp = crit_punchline_chance_bp;
                            state.evil_lotus_severance_crit_dmg_bp = severance_crit_dmg_bp;
                            state.evil_lotus_severance_duration = severance_turns.max(1);
                            state.evil_lotus_puppet_duration = puppet_turns.max(1);
                            self.emit(
                                EventKind::StatusApplied(StatusKind::TargetLock),
                                Some(actor),
                                Some(unit),
                            );
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::EvilLotusCharge => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.toughness_locked = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_bosses_b_skill_part3(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::EvilLotusEmbraceAoe {
                multiplier_bp,
                puppet_turns,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                let had_lock = self.units[actor].enemy_state.toughness_locked;
                self.units[actor].enemy_state.toughness_locked = false;
                if had_lock {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                let has_smile = self.units[actor].enemy_state.evil_lotus_smile_stacks > 0;
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    let hits: Vec<_> = targets
                        .iter()
                        .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                        .collect();
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &hits,
                        Element::Thunder,
                        None,
                    );
                    if has_smile {
                        for &unit in &targets {
                            self.evil_lotus_apply_puppet(actor, unit, puppet_turns.max(1));
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::ApoliHuntMark {
                element,
                multiplier_bp,
                sp_hit_milli,
                decay_threshold,
                phantom_turns,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    self.apoli_apply_decay_stack(actor, target, decay_threshold, phantom_turns);
                }
                EnemyTurnFlow::Continue
            }
            Skill::ApoliHungerRoar {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_bosses_b_skill_part4(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::ApoliMacroEcosystem {
                dmg_bonus_bp,
                dmg_turns,
                heal_ratio_bp,
                max_stacks,
            } => {
                let sprouts: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && self.is_official_enemy_id(unit, "5032010")
                    })
                    .collect();
                let devoured = sprouts.len();
                for sprout in sprouts {
                    // Devoured by Apoli (does not trigger kill-by-party HP loss / instability charge).
                    self.units[sprout].enemy_state.summon_owner = None;
                    self.units[sprout].hp = 0;
                    self.emit(EventKind::UnitDefeated, Some(actor), Some(sprout));
                }
                if devoured > 0 && self.units[actor].hp > 0 {
                    let count = u8::try_from(devoured).unwrap_or(u8::MAX);
                    let expires = self.units[actor]
                        .normal_turns
                        .saturating_add(dmg_turns.max(1));
                    let state = &mut self.units[actor].enemy_state;
                    state.temp_damage_stacks = state
                        .temp_damage_stacks
                        .saturating_add(count)
                        .min(max_stacks);
                    state.temp_damage_per_stack_bp = dmg_bonus_bp;
                    state.temp_damage_expires_after_turn =
                        state.temp_damage_expires_after_turn.max(expires);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                    let total_heal_bp = heal_ratio_bp.saturating_mul(u32::from(count));
                    let heal = percentage_of(self.effective_max_hp(actor), total_heal_bp);
                    if heal > 0 {
                        self.restore_hp_unmodified(actor, actor, heal);
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::ApoliAllInMe {
                element,
                multiplier_bp,
                sp_hit_milli,
                hp_drain_bp,
            } => {
                self.apoli_cast_all_in_me(actor, element, multiplier_bp, sp_hit_milli, hp_drain_bp);
                EnemyTurnFlow::Continue
            }
            Skill::ApoliPhase1Ritual => EnemyTurnFlow::Continue,
            Skill::GuijiFarceAoe {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_bosses_b_skill_part5(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::GuijiMockingGaze {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::GuijiSetupPunchline {
                total_stacks,
                sp_hit_milli,
            } => {
                self.units[actor].enemy_state.guiji_charged = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if !allies.is_empty() {
                    for i in 0..usize::from(total_stacks) {
                        let unit = allies[i % allies.len()];
                        self.units[unit].guiji_punchline_bomb_stacks = self.units[unit]
                            .guiji_punchline_bomb_stacks
                            .saturating_add(1);
                    }
                    for &unit in &allies {
                        if sp_hit_milli > 0 {
                            self.gain_energy(actor, unit, sp_hit_milli);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_bosses_b_skill_part6(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::GuijiDetonatePunchline {
                element,
                multiplier_bp,
                sp_hit_milli,
                stun_chance_bp,
                hp_drain_bp,
            } => {
                self.units[actor].enemy_state.guiji_charged = false;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let mut total_bombs = 0_u32;
                for &unit in &allies {
                    total_bombs = total_bombs
                        .saturating_add(u32::from(self.units[unit].guiji_punchline_bomb_stacks));
                    self.units[unit].guiji_punchline_bomb_stacks = 0;
                }
                let effective_mult = if total_bombs > 0 {
                    multiplier_bp
                } else {
                    multiplier_bp / 2
                };
                let targets: Vec<_> = allies
                    .iter()
                    .map(|&unit| (unit, effective_mult, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    if total_bombs > 0 {
                        for &unit in &allies {
                            if self.units[unit].hp == 0 {
                                continue;
                            }
                            if self.roll_status(actor, unit, stun_chance_bp, true) {
                                self.apply_debuff(
                                    actor,
                                    unit,
                                    DebuffKind::StrongReverberation,
                                    0,
                                    1,
                                );
                            }
                            if self.units[unit].shields.is_empty() && hp_drain_bp > 0 {
                                self.apply_prana_siphon(actor, unit, hp_drain_bp, 2);
                            }
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::GuijiFateGamble => {
                // Roll dice: allies gain 1 beneficial outcome (2 Punchline + 10 energy to first ally),
                // boss gains remaining dice buffs (+15% DMG for 2 turns, +20% action advance).
                self.add_punchline(actor, 2);
                let expires = self.units[actor].normal_turns.saturating_add(2);
                let state = &mut self.units[actor].enemy_state;
                state.temp_damage_stacks = state.temp_damage_stacks.saturating_add(1).min(5);
                state.temp_damage_per_stack_bp = 1_500;
                state.temp_damage_expires_after_turn =
                    state.temp_damage_expires_after_turn.max(expires);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.shift_gauge(actor, actor, gauge_for(2_000), true);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_bosses_b_skill_part7(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::GuijiExistenceOrb {
                element,
                multiplier_bp,
                sp_hit_milli,
                stun_chance_bp,
            } => {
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
                    let living: Vec<_> = allies
                        .into_iter()
                        .filter(|&u| self.units[u].hp > 0)
                        .collect();
                    if !living.is_empty() {
                        let pick =
                            usize::try_from(self.rng.below(living.len() as u64)).unwrap_or(0);
                        let victim = living[pick];
                        if self.roll_status(actor, victim, stun_chance_bp, true) {
                            self.apply_debuff(actor, victim, DebuffKind::StrongReverberation, 0, 1);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::GuijiShowtimeUltimate {
                element,
                multiplier_bp,
                sp_hit_milli,
                hp_drain_bp,
            } => {
                self.guiji_cast_showtime_ultimate(
                    actor,
                    element,
                    multiplier_bp,
                    sp_hit_milli,
                    hp_drain_bp,
                );
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
