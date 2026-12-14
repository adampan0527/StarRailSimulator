//! Action-value scheduling, turn advancement, enemy turns, and wave transitions.

use std::sync::Arc;

use crate::{
    EventKind, Outcome,
    fixture::{GAUGE_FULL, TURN_LIMIT},
};

use super::super::{
    Battle, SummonTurn, TurnSlot, enemy,
    periodic::{DotTiming, SpecialDotTrigger},
    setup::Kit,
};

fn tick_countdown(countdown: &mut Option<SummonTurn>, delta: u64) {
    if let Some(countdown) = countdown {
        countdown.gauge_quanta = countdown
            .gauge_quanta
            .saturating_sub(delta * countdown.speed_micros);
    }
}

impl Battle<'_> {
    pub(in crate::battle) fn scheduled_turns(&self) -> impl Iterator<Item = (u64, bool, TurnSlot)> {
        let units = self
            .turn_candidates()
            .filter(|&unit| {
                self.territory_owner != Some(unit)
                    && self.units[unit].anti_creator_time_lock_value == 0
            })
            .map(|unit| {
                let state = &self.units[unit];
                (
                    state.gauge_quanta.div_ceil(self.speed_micros(unit)),
                    !state.advanced_to_front,
                    TurnSlot::Unit(unit),
                )
            });
        let summons = self.allies().filter_map(|owner| {
            let state = &self.units[owner];
            let summon = state
                .summon_turn
                .filter(|_| state.hp > 0 && self.in_territory(owner))?;
            Some((
                summon
                    .gauge_quanta
                    .div_ceil(self.summon_speed_micros(owner, summon)),
                !summon.advanced_to_front,
                TurnSlot::Summon(owner),
            ))
        });
        let countdowns = self.allies().filter_map(|owner| {
            let countdown = self.units[owner]
                .countdown
                .filter(|_| self.in_territory(owner))?;
            Some((
                countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                !countdown.advanced_to_front,
                TurnSlot::Countdown(owner),
            ))
        });
        let enemy_countdowns = [
            (self.enemy_moon_rage_countdown, TurnSlot::EnemyCountdown),
            (self.enemy_manta_countdown, TurnSlot::EnemyMantaCountdown),
            (self.enemy_zandar_countdown, TurnSlot::EnemyZandarCountdown),
            (
                self.enemy_sparkle_con_countdown,
                TurnSlot::EnemySparkleConCountdown,
            ),
            (
                self.enemy_pom_pom_king_countdown,
                TurnSlot::EnemyPomPomKingCountdown,
            ),
            (
                self.enemy_apoli_mitosis_countdown,
                TurnSlot::EnemyApoliMitosisCountdown,
            ),
            (
                self.enemy_apoli_instability_countdown,
                TurnSlot::EnemyApoliInstabilityCountdown,
            ),
            (
                self.enemy_guiji_guest_countdown,
                TurnSlot::EnemyGuijiGuestCountdown,
            ),
            (
                self.enemy_guiji_showtime_countdown,
                TurnSlot::EnemyGuijiShowtimeCountdown,
            ),
            (
                self.enemy_as_kafka_reveal_countdown,
                TurnSlot::EnemyAsKafkaRevealCountdown,
            ),
        ]
        .into_iter()
        .filter_map(|(countdown, slot)| {
            countdown.map(|c| {
                (
                    c.gauge_quanta.div_ceil(c.speed_micros),
                    !c.advanced_to_front,
                    slot,
                )
            })
        });
        let aha = self
            .aha
            .as_ref()
            .zip(self.aha_speed_micros())
            .map(|(aha, speed)| (aha.gauge_quanta.div_ceil(speed), true, TurnSlot::Aha));
        units
            .chain(summons)
            .chain(countdowns)
            .chain(enemy_countdowns)
            .chain(aha)
    }

    pub(in crate::battle) fn advance_to_decision(&mut self) {
        while self.outcome == Outcome::Ongoing {
            self.start_extra_turn();
            if let Some(actor) = self.ordinary_actor {
                if !self.try_resolve_automatic_action(actor) {
                    return;
                }
                continue;
            }
            if self.normal_turns == TURN_LIMIT {
                self.end(Outcome::TurnLimit);
                return;
            }
            let Some((delta, _, slot)) = self.scheduled_turns().min() else {
                self.end(Outcome::Defeat);
                return;
            };
            self.advance_gauges(delta);
            let Some(actor) = self.resolve_non_unit_slot(slot) else {
                continue;
            };
            self.units[actor].normal_turns += 1;
            self.units[actor].advanced_to_front = false;
            self.emit(EventKind::TurnStarted, Some(actor), None);
            self.aquila_on_any_turn_started(actor);

            match &self.plan.units[actor].kit {
                Kit::Ally(_) | Kit::Official(_) => self.begin_ally_turn(actor),
                Kit::Memosprite { .. } => {
                    unreachable!("memosprites use their owner's summon slot")
                }
                Kit::Enemy(_) | Kit::OfficialEnemy(_) | Kit::Dummy { .. } => {
                    self.enemy_turn = Some(actor);
                    self.resolve_enemy_turn(actor);
                    self.enemy_turn = None;
                    self.resolve_wave_or_end();
                }
            }
        }
    }

    fn try_resolve_automatic_action(&mut self, actor: usize) -> bool {
        let Some(automatic_action) = self
            .mechanics(actor)
            .and_then(|rules| rules.prepare_automatic_action(self, actor))
        else {
            return false;
        };
        let actions = self.legal_actions();
        // Keep an ultimate window open if there is a choice to make.
        let [command] = actions.as_slice() else {
            return false;
        };
        command.action == automatic_action && self.resolve_command(command).is_ok()
    }

    fn advance_gauges(&mut self, delta: u64) {
        self.av_micros += delta;
        if let Some(speed) = self.aha_speed_micros()
            && let Some(aha) = &mut self.aha
        {
            aha.gauge_quanta = aha.gauge_quanta.saturating_sub(delta * speed);
        }
        tick_countdown(&mut self.enemy_moon_rage_countdown, delta);
        tick_countdown(&mut self.enemy_manta_countdown, delta);
        tick_countdown(&mut self.enemy_zandar_countdown, delta);
        tick_countdown(&mut self.enemy_sparkle_con_countdown, delta);
        tick_countdown(&mut self.enemy_pom_pom_king_countdown, delta);
        tick_countdown(&mut self.enemy_apoli_mitosis_countdown, delta);
        tick_countdown(&mut self.enemy_apoli_instability_countdown, delta);
        tick_countdown(&mut self.enemy_guiji_guest_countdown, delta);
        tick_countdown(&mut self.enemy_guiji_showtime_countdown, delta);
        tick_countdown(&mut self.enemy_as_kafka_reveal_countdown, delta);
        for unit in self.allies().chain(self.enemies()) {
            if self.available_for_ordinary_turn(unit)
                && self.territory_owner != Some(unit)
                && self.units[unit].anti_creator_time_lock_value == 0
            {
                let consumed = delta * self.speed_micros(unit);
                self.units[unit].gauge_quanta =
                    self.units[unit].gauge_quanta.saturating_sub(consumed);
            }
        }
        self.normal_turns += 1;
        self.turn_sequence += 1;
        for enemy in self.enemies() {
            self.units[enemy]
                .enemy_state
                .serpent_retaliated_this_turn
                .clear();
        }
        for owner in self.allies() {
            if !self.in_territory(owner) {
                continue;
            }
            let state = &self.units[owner];
            if state.hp > 0
                && let Some(summon) = state.summon_turn
            {
                let consumed = delta * self.summon_speed_micros(owner, summon);
                if let Some(timer) = &mut self.units[owner].summon_turn {
                    timer.gauge_quanta = timer.gauge_quanta.saturating_sub(consumed);
                }
            }
            tick_countdown(&mut self.units[owner].countdown, delta);
        }
    }

    fn resolve_non_unit_slot(&mut self, slot: TurnSlot) -> Option<usize> {
        match slot {
            TurnSlot::Unit(actor) => return Some(actor),
            TurnSlot::Countdown(owner) => {
                self.units[owner].countdown = None;
                if let Some(mechanics) = self.mechanics(owner) {
                    mechanics.on_countdown_turn(self, owner);
                }
            }
            TurnSlot::EnemyCountdown => {
                self.end_enemy_moon_rage();
                self.resolve_moon_rage_countdown_end();
            }
            TurnSlot::EnemyMantaCountdown => self.end_manta_passive_up_countdown(),
            TurnSlot::EnemyZandarCountdown => self.resolve_zandar_event_turn(),
            TurnSlot::EnemySparkleConCountdown => self.resolve_sparkle_con_countdown_turn(),
            TurnSlot::EnemyPomPomKingCountdown => self.resolve_pom_pom_king_order_turn(),
            TurnSlot::EnemyApoliMitosisCountdown => self.resolve_apoli_mitosis_turn(),
            TurnSlot::EnemyApoliInstabilityCountdown => self.resolve_apoli_instability_turn(),
            TurnSlot::EnemyGuijiGuestCountdown => self.resolve_guiji_guest_turn(),
            TurnSlot::EnemyGuijiShowtimeCountdown => self.resolve_guiji_showtime_turn(),
            TurnSlot::EnemyAsKafkaRevealCountdown => self.as_kafka_resolve_reveal_turn(),
            TurnSlot::Aha => self.resolve_natural_aha_turn(),
            TurnSlot::Summon(owner) => self.resolve_summon_slot(owner),
        }
        self.resolve_wave_or_end();
        None
    }

    fn resolve_summon_slot(&mut self, owner: usize) {
        if let Some(summon) = &mut self.units[owner].summon_turn {
            summon.gauge_quanta = GAUGE_FULL;
            summon.advanced_to_front = false;
        }
        let parent_debuff_targets = self.begin_debuff_action();
        let mut action_actor = None;
        if let Some(sprite) = self.memosprite(owner) {
            self.units[sprite].normal_turns += 1;
            self.emit(EventKind::TurnStarted, Some(sprite), None);
            if !self.thaw(sprite) {
                self.notify_active_ability(sprite);
                if let Some(mechanics) = self.mechanics(owner) {
                    mechanics.on_summon_turn(self, owner);
                    action_actor = Some(sprite);
                }
                self.notify_memosprite_turn_finished(sprite);
            }
            self.finish_turn(sprite);
        } else if let Some(mechanics) = self.mechanics(owner) {
            mechanics.on_summon_turn(self, owner);
            action_actor = Some(owner);
        }
        self.finish_debuff_action(owner, parent_debuff_targets);
        if let Some(actor) = action_actor {
            self.notify_unit_action_finished(actor);
        }
    }

    fn begin_ally_turn(&mut self, actor: usize) {
        self.tick_heals_over_time(actor);
        self.dot_timing = DotTiming::TurnStart(actor);
        self.tick_skill_dots(actor);
        self.tick_pollux_thirst_blood(actor);
        self.murata_painter_on_ally_turn_start(actor);
        self.finish_dot_batch(DotTiming::TurnStart(actor));
        self.dot_timing = DotTiming::Other;
        self.check_enemy_dot_charge_monitors();
        self.tick_entanglement(actor);
        if self.units[actor].hp == 0 {
            self.resolve_wave_or_end();
            return;
        }
        self.evil_lotus_on_ally_turn_start(actor);
        self.notify_ally_turn_opening(actor, false);
        if self.thaw(actor)
            || self.consume_strong_reverberation(actor)
            || self.consume_beast_paralyze(actor)
            || self.process_ally_fear_turn_start(actor)
            || self.process_ally_alien_dream_turn_start(actor)
            || self.process_ally_dominated_turn_start(actor)
        {
            self.finish_turn(actor);
            self.resolve_wave_or_end();
            return;
        }
        for owner in self.allies() {
            if let Some(mechanics) = self.mechanics(owner) {
                mechanics.on_turn_start(self, owner, actor);
            }
        }
        self.equipment_on_turn_start(actor);
        self.units[actor].outrage_target = if self.has_outrage(actor) {
            let living_enemies: Vec<_> = self
                .enemies()
                .filter(|&unit| self.is_targetable(unit))
                .collect();
            if living_enemies.is_empty() {
                None
            } else {
                let idx = self.rng.below(living_enemies.len() as u64) as usize;
                Some(living_enemies[idx])
            }
        } else {
            None
        };
        self.ordinary_actor = Some(actor);
    }

    pub(in crate::battle) fn resolve_enemy_turn(&mut self, actor: usize) -> bool {
        let sublimation_blocks_action = self.expire_sublimation(actor);
        self.on_official_enemy_turn_start(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.on_enemy_turn_opening(self, owner, actor);
            }
        }
        self.dot_timing = DotTiming::TurnStart(actor);
        self.tick_shocks(actor);
        self.tick_skill_dots(actor);
        self.tick_break_dots(actor);
        self.trigger_special_dots(actor, SpecialDotTrigger::TurnStart);
        self.finish_dot_batch(DotTiming::TurnStart(actor));
        self.dot_timing = DotTiming::Other;
        self.tick_entanglement(actor);
        if self.units[actor].hp == 0 {
            return false;
        }
        let mut completed_action = false;
        let mut acted = false;
        if !self.thaw(actor) {
            let kit = &self.plan.units[actor].kit;
            if self.units[actor].toughness == 0 {
                let extends_break = self.allies().any(|owner| {
                    self.mechanics(owner)
                        .is_some_and(|rules| rules.prevent_toughness_recovery(self, owner, actor))
                });
                if extends_break {
                    if self.units[actor].hp > 0 {
                        self.finish_turn(actor);
                    }
                    return false;
                }
                let recover_toughness = if self.units[actor].enemy_state.layer_max_toughness > 0 {
                    self.units[actor].enemy_state.layer_max_toughness
                } else {
                    kit.max_toughness()
                };
                self.set_toughness(actor, actor, recover_toughness);
                self.on_enemy_toughness_recovered(actor);
                self.on_enemy_break_recovered(actor);
            }
            self.reset_gauge(actor);
            let strong_reverb_blocks_action = self.consume_strong_reverberation(actor);
            if sublimation_blocks_action || strong_reverb_blocks_action {
                self.expire_official_enemy_buffs(actor);
                self.finish_turn(actor);
                return false;
            }
            completed_action = true;
            let parent_debuff_targets = self.begin_debuff_action();
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.on_enemy_turn_start(self, owner, actor);
                }
            }
            match kit {
                Kit::Enemy(enemy) => {
                    self.resolve_enemy(actor, enemy);
                    acted = true;
                }
                Kit::OfficialEnemy(enemy) => {
                    let enemy = Arc::clone(enemy);
                    self.on_official_enemy_allow_action(actor, &enemy);
                    let mut remaining = if self.units[actor].enemy_state.extra_action_enabled {
                        enemy.actions_per_turn.max(1)
                    } else {
                        1
                    };
                    while remaining > 0
                        && self.units[actor].hp > 0
                        && self.units[actor].toughness > 0
                        && !self.is_crowd_controlled(actor)
                        && self.allies().any(|ally| self.units[ally].hp > 0)
                    {
                        remaining -= 1;
                        match self.resolve_official_enemy(actor, &enemy, remaining > 0) {
                            enemy::EnemyTurnFlow::Continue => {}
                            enemy::EnemyTurnFlow::GrantExtra(extra) => {
                                remaining = remaining.saturating_add(extra);
                            }
                            enemy::EnemyTurnFlow::EndTurn => {
                                remaining = 0;
                            }
                        }
                        acted = true;
                    }
                    self.expire_official_enemy_buffs(actor);
                }
                _ => {}
            }
            self.finish_debuff_action(actor, parent_debuff_targets);
        }
        self.finish_turn(actor);
        self.on_official_enemy_turn_end(actor);
        if acted {
            self.notify_unit_action_finished(actor);
        }
        completed_action
    }

    pub(in crate::battle) fn immediately_act_enemies(&mut self, territory_owner: usize) -> u8 {
        let mut turns = self
            .scheduled_turns()
            .filter(|&(_, _, slot)| {
                matches!(slot, TurnSlot::Unit(unit) if self.enemies().contains(&unit))
            })
            .collect::<Vec<_>>();
        turns.sort_unstable();
        let mut resolved = 0;
        for (_, _, slot) in turns {
            let TurnSlot::Unit(enemy) = slot else {
                continue;
            };
            if self.territory_owner != Some(territory_owner) {
                break;
            }
            if !self.is_targetable(enemy) {
                continue;
            }
            self.turn_sequence += 1;
            self.units[enemy].normal_turns += 1;
            self.units[enemy].advanced_to_front = false;
            self.emit(EventKind::TurnStarted, Some(enemy), None);
            let previous = self.enemy_turn.replace(enemy);
            let completed_action = self.resolve_enemy_turn(enemy);
            self.enemy_turn = previous;
            resolved += u8::from(completed_action);
        }
        resolved
    }

    pub(in crate::battle) fn resolve_wave_or_end(&mut self) {
        if self.outcome != Outcome::Ongoing {
            return;
        }
        // Energy recovery and resource expiration can queue attacks without an attacking action.
        self.resolve_follow_ups();
        loop {
            if !self.allies().any(|unit| {
                self.units[unit].hp > 0
                    && !self.is_ally_in_morbid_dream(unit)
                    && !self.units[unit].aquila_black_erosion
                    && self.units[unit].apoli_phantom_turns == 0
            }) {
                self.end(Outcome::Defeat);
                return;
            }
            if self.enemies().any(|unit| self.units[unit].hp > 0) {
                return;
            }
            if self.wave_index + 1 == self.plan.wave_ends.len() {
                self.end(Outcome::Victory);
                return;
            }
            self.wave_index += 1;
            self.enemy_bloodlust_stacks = 0;
            self.enemy_moon_rage_active = false;
            self.enemy_moon_rage_countdown = None;
            self.enemy_manta_countdown = None;
            self.enemy_zandar_countdown = None;
            self.enemy_sparkle_con_countdown = None;
            self.enemy_pom_pom_king_countdown = None;
            self.enemy_apoli_mitosis_countdown = None;
            self.enemy_apoli_instability_countdown = None;
            self.enemy_guiji_guest_countdown = None;
            self.enemy_guiji_showtime_countdown = None;
            self.enemy_as_kafka_reveal_countdown = None;
            self.manta_passive_up_threshold_reduction = 0;
            self.manta_passive_up_transfer_bp = 0;
            self.manta_passive_up_virus_turns = 0;
            self.manta_passive_up_virus_trigger_bp = 0;
            self.active_manta_virus_transfer = None;
            self.as_instigator_abundance_stacks = 0;
            self.as_instigator_destruction_stacks = 0;
            self.emit(EventKind::WaveStarted, None, None);
            self.notify_wave_start();
        }
    }
}
