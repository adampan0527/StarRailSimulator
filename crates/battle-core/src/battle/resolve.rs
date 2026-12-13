use crate::{
    Action, DamageKind, Event, EventKind, StatusKind,
    damage::DamageTarget,
    fixture::{Element, GAUGE_FULL},
};

use super::{
    Battle, ExtraToughness, Status, combat_status::DebuffKind, periodic::DotScale,
    support::OffenseBuffs,
};

/// Official HSR Moon Rage countdown (`BattleEvent 20011`) speed on the action bar (90 SPD = 111.11 AV).
pub(super) const MOON_RAGE_COUNTDOWN_SPEED_MICROS: u64 = 90_000_000;

pub(super) struct Hit {
    pub(super) element: Element,
    pub(super) multiplier_bp: u32,
    pub(super) toughness: u16,
    pub(super) origin: Option<Action>,
    pub(super) scale: DamageScale,
}

#[derive(Clone, Copy)]
pub(super) struct DamageRecipient {
    pub(super) unit: usize,
    pub(super) share_bp: u16,
    pub(super) reduction_bp: u32,
}

pub(super) struct DamageView {
    pub(super) target: DamageTarget,
    pub(super) attack: u32,
    pub(super) defense: u32,
    pub(super) bonus: OffenseBuffs,
    pub(super) critical: bool,
}

pub(super) struct DamageEvent {
    pub(super) kind: DamageKind,
    pub(super) critical: DamageCritical,
    pub(super) origin: Option<Action>,
    pub(super) assisted_by: Option<usize>,
    pub(super) from_break: bool,
    pub(super) defense_ignore_bp: u16,
}

#[derive(Clone, Copy)]
pub(super) enum DamageCritical {
    Never,
    Chance(u32),
    Guaranteed,
}

#[derive(Clone)]
pub(super) struct SuperBreakTarget {
    pub(super) target: usize,
    pub(super) element: Element,
    pub(super) toughness_segments: Vec<SuperBreakSegment>,
}

#[derive(Clone, Copy)]
pub(super) struct SuperBreakSegment {
    pub(super) base: u16,
    pub(super) personal_efficiency_bp: u32,
    pub(super) full_toughness: bool,
    pub(super) unbroken: bool,
    pub(super) fixed_provider: Option<usize>,
    pub(super) precise_conversion: bool,
}

impl SuperBreakSegment {
    pub(super) fn scaled(self, team_bp: u64, off_element_bp: u16) -> u16 {
        (self.scaled_hundredths(team_bp, off_element_bp) / 100) as u16
    }

    pub(super) fn scaled_hundredths(self, team_bp: u64, off_element_bp: u16) -> u32 {
        if self.fixed_provider.is_some() {
            return u32::from(self.base);
        }
        let efficiency_bp = 10_000 + u64::from(self.personal_efficiency_bp) + team_bp;
        let weakness_bp = if self.full_toughness {
            10_000
        } else {
            off_element_bp
        };
        (u64::from(self.base) * efficiency_bp * u64::from(weakness_bp) / 1_000_000)
            .min(u64::from(u16::MAX) * 100) as u32
    }

    pub(super) fn converted_hundredths(self, buffs: OffenseBuffs) -> u32 {
        if self.unbroken && !buffs.unbroken_super_break {
            return 0;
        }
        if let Some(owner) = self.fixed_provider
            && buffs.fixed_toughness_providers & (1 << owner) == 0
        {
            return 0;
        }
        let value = self.scaled_hundredths(
            u64::from(buffs.toughness_efficiency_bp),
            buffs.off_element_toughness_bp,
        );
        if self.precise_conversion || self.unbroken {
            value
        } else {
            value / 100 * 100
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum SuperBreakConversion {
    None,
    Attack,
    FollowUp(u16),
}

#[derive(Clone, Copy)]
pub(super) enum DamageScale {
    Attack,
    AttackWithElation(u16),
    BreakScaledAttack {
        break_ratio_bp: u16,
        break_cap_bp: u16,
    },
    Defense,
    StackedAttack {
        multiplier_bp: u32,
        defense_ignore_bp: u16,
    },
    MaxHp,
    AttackAndDefense(u16),
    AttackAndMaxHp {
        max_hp_bp: u16,
        flat_base_bp: u64,
    },
    TargetHpCapped(u16),
    TargetHpCappedBySourceHp {
        caster_hp_cap_multiplier: u16,
    },
    Elation {
        punchline: u32,
        factor_bp: u16,
        allow_provider_elation: bool,
    },
    FixedBase(u64),
    FixedDirectDamage(u32),
}

impl DamageScale {
    pub(super) fn base_bp(
        self,
        attack: u32,
        defense: u32,
        source_hp: u32,
        target_hp: u32,
        multiplier_bp: u32,
    ) -> u64 {
        let ratio = u64::from(multiplier_bp);
        match self {
            Self::Attack | Self::AttackWithElation(_) | Self::BreakScaledAttack { .. } => {
                u64::from(attack) * ratio
            }
            Self::Defense => u64::from(defense) * ratio,
            Self::StackedAttack { multiplier_bp, .. } => {
                u64::from(attack) * u64::from(multiplier_bp)
            }
            Self::MaxHp => u64::from(source_hp) * ratio,
            Self::AttackAndDefense(defense_bp) => {
                u64::from(attack) * ratio + u64::from(defense) * u64::from(defense_bp)
            }
            Self::AttackAndMaxHp {
                max_hp_bp,
                flat_base_bp,
            } => {
                u64::from(attack) * ratio
                    + u64::from(source_hp) * u64::from(max_hp_bp)
                    + flat_base_bp
            }
            Self::TargetHpCapped(cap_bp) => {
                (u64::from(target_hp) * ratio).min(u64::from(attack) * u64::from(cap_bp))
            }
            Self::TargetHpCappedBySourceHp {
                caster_hp_cap_multiplier,
            } => (u64::from(target_hp).saturating_mul(ratio)).min(
                u64::from(source_hp)
                    .saturating_mul(u64::from(caster_hp_cap_multiplier))
                    .saturating_mul(10_000),
            ),
            Self::Elation { .. } | Self::FixedDirectDamage(_) => 0,
            Self::FixedBase(base_bp) => base_bp,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct PeriodicHit {
    pub element: Element,
    pub damage: DotScale,
    pub stacks: u8,
    pub ratio_bp: u16,
    pub origin: Action,
}

pub(super) struct ElationHit {
    pub element: Element,
    pub multiplier_bp: u32,
    pub punchline: u32,
    pub toughness: u16,
    pub origin: Action,
    pub factor_bp: u16,
    pub assisted_by: Option<usize>,
}

pub(super) struct CounterAttack {
    pub element: Element,
    pub multiplier_bp: u16,
    pub defense_multiplier_bp: u16,
    pub toughness: u16,
    pub splash: Option<(u16, u16)>,
    pub energy_milli: u32,
}

#[derive(Clone)]
pub(super) struct FollowUpAttack {
    pub element: Element,
    pub multiplier_bp: u16,
    pub toughness: u16,
    pub energy_milli: u32,
    pub first_hit: Option<(u16, u16)>,
}

#[derive(Clone, Copy)]
pub(super) struct FollowUpBounces {
    pub hit_count: u8,
    pub multiplier_bp: u16,
    pub toughness_half_units: u16,
}

#[derive(Clone, Copy)]
pub(super) struct JointFollowUpAttack {
    pub element: Element,
    pub multiplier_bp: u32,
    pub toughness: u16,
    pub energy_milli: u32,
}

#[derive(Clone)]
pub(super) struct FollowUp {
    pub(super) actor: usize,
    pub(super) targets: FollowUpTargets,
    pub(super) origin: Action,
    pub(super) attack: FollowUpAttack,
}

#[derive(Clone)]
pub(super) enum PendingAttack {
    FollowUp(FollowUp),
    ElationSkillFromBanger {
        actor: usize,
    },
    TriggeredSkill {
        actor: usize,
        target: usize,
    },
    TriggeredElationSkill {
        actor: usize,
        punchline: u32,
    },
    JointFollowUp {
        participants: [(usize, JointFollowUpAttack); 2],
        origin: Action,
        restores_skill_points: u8,
    },
}

#[derive(Clone, Copy)]
pub(super) enum FollowUpTargets {
    All,
    Single(usize),
    Special,
    SingleBlast {
        target: usize,
        adjacent: (u16, u16),
    },
    CounterBlast {
        target: Option<usize>,
        adjacent: (u16, u16),
        bounces: Option<FollowUpBounces>,
    },
    Random {
        first_target: Option<usize>,
        hit_count: u8,
        adjacent_multiplier_bp: Option<u16>,
    },
    SingleOrRandom(Option<usize>),
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct DamageTargetAura {
    pub(super) vulnerability_bp: u32,
    // The damage formula combines DEF reduction and ignore, and RES reduction and penetration.
    pub(super) defense_down_bp: u32,
    pub(super) resistance_down_bp: u32,
}

impl Battle<'_> {
    pub(super) fn apply_attack_bonus(&mut self, actor: usize, magnitude_bp: u32, turns: u32) {
        let state = &mut self.units[actor];
        state.attack_bonus = Some((magnitude_bp, state.normal_turns + turns));
    }

    pub(super) fn add_crit_rate_stacks(&mut self, actor: usize, stack_bp: u32, max_stacks: u8) {
        let rate = &mut self.units[actor].crit_rate_bonus_bp;
        *rate = (*rate + stack_bp).min(stack_bp * u32::from(max_stacks));
    }

    pub(super) fn resists_debuff(&mut self, target: usize) -> bool {
        self.immune_to_debuffs(target)
            || self.use_survival_response_guard(target)
            || self
                .mechanics(target)
                .is_some_and(|mechanics| mechanics.prevent_debuff(self, target))
    }

    pub(super) fn resists_enemy_control(&mut self, actor: usize, target: usize) -> bool {
        if !self.enemies().contains(&actor) || !self.is_party_unit(target) {
            return false;
        }
        if self.immune_to_debuffs(target) {
            return true;
        }
        if let Some(owner) = self.memosprite_owner(target)
            && self
                .mechanics(owner)
                .is_some_and(|rules| rules.memosprite_immune_to_enemy_control(self, owner))
        {
            return true;
        }
        if self
            .mechanics(target)
            .is_some_and(|rules| rules.immune_to_enemy_control(self, target))
        {
            return true;
        }
        self.allies().any(|owner| {
            self.is_targetable(owner)
                && self.mechanics(owner).is_some_and(|mechanics| {
                    mechanics.block_enemy_control(self, owner, actor, target)
                })
        })
    }

    pub(super) fn roll_effect(&mut self, actor: usize, target: usize, base_chance_bp: u32) -> bool {
        self.roll_status(actor, target, base_chance_bp, false)
    }

    pub(super) fn effective_effect_hit_rate_bp(&self, actor: usize) -> u32 {
        let aura = self
            .allies()
            .filter(|&ally| actor < self.plan.ally_count && self.units[ally].hp > 0)
            .filter_map(|ally| self.mechanics(ally))
            .map(|mechanics| mechanics.effect_hit_rate_aura_bp())
            .fold(0_u32, u32::saturating_add);
        let personal = self.mechanics(actor).map_or(0, |mechanics| {
            mechanics.effect_hit_rate_bonus_bp(self, actor)
        });
        self.plan.units[actor]
            .stats
            .effect_hit_rate_bp
            .saturating_add(aura)
            .saturating_add(personal)
    }

    pub(super) fn roll_status(
        &mut self,
        actor: usize,
        target: usize,
        base_chance_bp: u32,
        control: bool,
    ) -> bool {
        if control && base_chance_bp > 0 && self.resists_enemy_control(actor, target) {
            return false;
        }
        let hit_rate = self.effective_effect_hit_rate_bp(actor);
        let resist_aura_bp = self
            .allies()
            .filter(|&ally| target < self.plan.ally_count && self.units[ally].hp > 0)
            .filter_map(|ally| self.mechanics(ally).map(|mechanics| (ally, mechanics)))
            .map(|(ally, mechanics)| mechanics.effect_resistance_aura_bp(self, ally, target))
            .fold(0_u32, u32::saturating_add);
        let resistance_down = self.units[target]
            .debuffs
            .iter()
            .filter_map(|status| match status.kind {
                DebuffKind::EffectResistanceDown => Some(status.bp),
                DebuffKind::Epiphany {
                    effect_resistance_down_bp,
                    ..
                } => Some(u32::from(effect_resistance_down_bp)),
                _ => None,
            })
            .fold(0_u32, u32::saturating_add);
        let personal_resistance = self.mechanics(target).map_or(0, |mechanics| {
            mechanics.effect_resistance_bonus_bp(self, target)
        });
        let resistance = self.plan.units[target]
            .stats
            .effect_resistance_bp
            .saturating_add(resist_aura_bp)
            .saturating_add(personal_resistance)
            .saturating_add(self.support_effect_resistance(target))
            .saturating_sub(resistance_down);
        let control_resistance = if control {
            self.mechanics(target)
                .map_or(0, |mechanics| mechanics.control_resistance_bp())
        } else {
            0
        };
        let chance = u128::from(base_chance_bp)
            * (10_000 + u128::from(hit_rate))
            * u128::from(10_000_u32.saturating_sub(resistance))
            * u128::from(10_000_u32.saturating_sub(control_resistance))
            / 10_000_u128.pow(3);
        self.roll_fixed(u32::try_from(chance).unwrap_or(u32::MAX))
    }

    pub(super) fn roll_fixed(&mut self, chance: u32) -> bool {
        let chance = u64::from(chance);
        chance >= 10_000 || (chance > 0 && self.rng.below(10_000) < chance)
    }

    pub(super) fn apply_speed_up(&mut self, actor: usize, target: usize, bp: u32, turns: u32) {
        self.apply_status(actor, target, StatusKind::SpeedUp, bp, turns);
    }

    pub(super) fn advance_immediate(&mut self, actor: usize) {
        self.advance_ally_immediate(actor, actor);
    }

    pub(super) fn advance_ally_immediate(&mut self, actor: usize, target: usize) {
        self.shift_gauge(actor, target, 0, true);
    }

    pub(super) fn advance(&mut self, actor: usize, bp: u16) {
        self.advance_ally(actor, actor, bp);
    }

    pub(super) fn advance_ally(&mut self, source: usize, target: usize, bp: u16) {
        let remaining = self.gauge_quanta(target).saturating_sub(gauge_for(bp));
        self.shift_gauge(source, target, remaining, remaining == 0);
    }

    pub(super) fn random_index(&mut self, contenders: usize) -> usize {
        if contenders < 2 {
            0
        } else {
            self.rng.below(contenders as u64) as usize
        }
    }

    pub(super) fn random_living_enemy(&mut self) -> Option<usize> {
        let live: Vec<_> = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        let index = self.random_index(live.len());
        live.get(index).copied()
    }

    pub(super) fn shift_gauge(
        &mut self,
        actor: usize,
        target: usize,
        after_quanta: u64,
        advanced_to_front: bool,
    ) {
        if self.has_fixed_zero_speed(target)
            || self.units[target].enemy_state.action_suspended
            || (self.enemies().contains(&target)
                && (self.is_official_enemy_id(target, "4032060")
                    || self.is_official_enemy_id(target, "4032070"))
                && actor != target
                && !self.is_official_enemy_id(actor, "4035010"))
            || (advanced_to_front || after_quanta < self.gauge_quanta(target))
                && self.ally_advance_blocked(actor, target)
        {
            return;
        }
        let is_advance = advanced_to_front || after_quanta < self.gauge_quanta(target);
        let before_quanta = if self.territory_owner == Some(target)
            && let Some(countdown) = &mut self.units[target].countdown
        {
            countdown.advanced_to_front = advanced_to_front;
            std::mem::replace(&mut countdown.gauge_quanta, after_quanta)
        } else if let Some(owner) = self.memosprite_owner(target)
            && let Some(summon) = &mut self.units[owner].summon_turn
        {
            summon.advanced_to_front = advanced_to_front;
            std::mem::replace(&mut summon.gauge_quanta, after_quanta)
        } else {
            self.units[target].advanced_to_front = advanced_to_front;
            std::mem::replace(&mut self.units[target].gauge_quanta, after_quanta)
        };
        self.emit(
            EventKind::GaugeShifted {
                before_quanta,
                after_quanta,
            },
            Some(actor),
            Some(target),
        );
        if is_advance
            && self.is_party_unit(target)
            && self.units[target].anti_creator_time_lock_value > 0
        {
            let step = self.units[target]
                .anti_creator_time_lock_advance_step
                .max(1);
            self.anti_creator_reduce_time_lock(actor, target, step);
        }
    }

    pub(super) fn delay_action(&mut self, source: usize, target: usize, delay_bp: u16) {
        if self.enemies().contains(&target)
            && (self.units[target].enemy_state.sunday_time_pause_active
                || self.units[target].enemy_state.pollux_delay_immune
                || (self.is_official_enemy_id(target, "2034014")
                    && self.units[target].enemy_state.moon_rage))
            && self.is_party_unit(source)
        {
            return;
        }
        let delayed = self
            .gauge_quanta(target)
            .saturating_add(gauge_for(delay_bp));
        self.shift_gauge(source, target, delayed, false);
    }

    pub(super) fn apply_imprisonment(&mut self, actor: usize, target: usize, break_effect_bp: u32) {
        if self.apply_break_slow(actor, target) {
            let extra_delay = gauge_for(3_000) / 10_000 * (10_000 + u64::from(break_effect_bp));
            let delayed = self.gauge_quanta(target) + extra_delay;
            self.shift_gauge(actor, target, delayed, false);
        }
    }

    pub(super) fn set_toughness(&mut self, actor: usize, target: usize, after: u16) {
        let state = &mut self.units[target];
        let before = std::mem::replace(&mut state.toughness, after);
        if after > before {
            state.toughness_reduction_remainder = 0;
        }
        if before == 0 && after > 0 {
            state.rebloom_spent = false;
        }
        self.emit(
            EventKind::Toughness { before, after },
            Some(actor),
            Some(target),
        );
        if before == 0
            && after > 0
            && let Some(extra) = self.live_extra_toughness(target)
        {
            self.set_extra_toughness(extra.source, target, extra.maximum);
        }
    }

    pub(super) fn grant_extra_toughness(&mut self, source: usize, target: usize, maximum: u16) {
        if maximum == 0 {
            return;
        }
        self.units[target].extra_toughness = Some(ExtraToughness {
            source,
            remaining: 0,
            maximum,
        });
        self.set_extra_toughness(source, target, maximum);
    }

    pub(super) fn live_extra_toughness(&self, target: usize) -> Option<ExtraToughness> {
        self.units[target]
            .extra_toughness
            .filter(|extra| self.is_targetable(extra.source))
    }

    pub(super) fn set_extra_toughness(&mut self, actor: usize, target: usize, after: u16) {
        if let Some(pool) = &mut self.units[target].extra_toughness {
            let before = std::mem::replace(&mut pool.remaining, after);
            if before != after {
                self.emit(
                    EventKind::CloudflameLuster { before, after },
                    Some(actor),
                    Some(target),
                );
            }
        }
    }

    pub(super) fn apply_status(
        &mut self,
        actor: usize,
        target: usize,
        status: StatusKind,
        magnitude: u32,
        turns: u32,
    ) {
        if status == StatusKind::Vulnerability && self.resists_debuff(target) {
            return;
        }
        let state = &mut self.units[target];
        state.statuses[status.index()] = Some(Status {
            source: actor,
            magnitude,
            expires_after_turn: state.normal_turns + turns,
        });
        if status == StatusKind::Vulnerability {
            self.record_enemy_debuff(target);
        }
        self.emit(EventKind::StatusApplied(status), Some(actor), Some(target));
    }

    pub(super) fn finish_turn(&mut self, actor: usize) {
        self.expire_certified_banger(actor);
        self.expire_debuffs(actor);
        self.expire_shields(actor);
        self.expire_ally_buffs(actor);
        self.expire_invigoration(actor);
        self.expire_survival_response(actor);
        let state = &mut self.units[actor];
        state.finished_turns = state.normal_turns;
        state.outrage_target = None;
        if state.scholar_fire_damage_bp > 0
            && state.scholar_fire_expires_after_turn <= state.normal_turns
        {
            state.scholar_fire_damage_bp = 0;
            state.scholar_fire_expires_after_turn = 0;
        }
        if state.deadlock_win_bonus_bp > 0
            && state.deadlock_win_expires_after_turn <= state.normal_turns
        {
            state.deadlock_win_bonus_bp = 0;
            state.deadlock_win_expires_after_turn = 0;
        }
        if state.enemy_state.temp_damage_stacks > 0
            && state.enemy_state.temp_damage_expires_after_turn <= state.normal_turns
        {
            state.enemy_state.temp_damage_stacks = 0;
            state.enemy_state.temp_damage_per_stack_bp = 0;
            state.enemy_state.temp_damage_expires_after_turn = 0;
        }
        if state
            .attack_bonus
            .is_some_and(|(_, expires)| expires <= state.normal_turns)
        {
            state.attack_bonus = None;
        }
        for kind in StatusKind::ALL {
            let state = &mut self.units[actor];
            if let Some(status) = state.statuses[kind.index()]
                && status.expires_after_turn <= state.normal_turns
            {
                state.statuses[kind.index()] = None;
                self.emit(
                    EventKind::StatusExpired(kind),
                    Some(status.source),
                    Some(actor),
                );
            }
        }
        self.notify_ordinary_turn_finished(actor);
        self.notify_battle_turn_finished(actor, false);
        if self.is_party_unit(actor) {
            self.expire_zandar_antinomy_at_turn_end(actor);
            self.expire_pom_pom_king_labor_joy_at_turn_end(actor);
            self.murata_painter_on_ally_turn_end(actor);
            self.evil_lotus_on_ally_turn_end(actor);
            let aventurine = self.enemies().find(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.aventurine_gamble_active
                    && !self.units[unit].enemy_state.aventurine_gamble_phase2
                    && self.units[unit]
                        .enemy_state
                        .aventurine_gamble_scores
                        .iter()
                        .any(|&(ally, _)| ally == actor)
            });
            if let Some(boss) = aventurine {
                self.resolve_aventurine_gamble(boss);
            }
        }
    }

    pub(super) fn gain_energy(&mut self, actor: usize, target: usize, amount_milli: u32) {
        let cap = self.plan.units[target].kit.max_energy_milli();
        if cap == 0 {
            if amount_milli > 0 {
                self.notify_external_energy(actor, target);
            }
            return;
        }
        let gain = self.adjusted_energy_gain(target, amount_milli);
        self.restore_energy_flat(actor, target, gain);
    }

    pub(super) fn adjusted_energy_gain(&self, target: usize, amount_milli: u32) -> u32 {
        let bonus_bp = self.mechanics(target).map_or(0, |mechanics| {
            mechanics.energy_regeneration_bonus_bp(self, target)
        });
        let glory_err_bp = u32::from(self.units[target].nikador_glory_stacks) * 2_000;
        let ratio = self.plan.units[target]
            .stats
            .energy_regeneration_bp
            .saturating_add(bonus_bp)
            .saturating_add(glory_err_bp);
        saturating_stat(u64::from(amount_milli) * u64::from(ratio) / 10_000)
    }

    pub(super) fn set_energy(&mut self, actor: usize, target: usize, after_milli: u32) {
        let before_milli = std::mem::replace(&mut self.units[target].energy_milli, after_milli);
        if before_milli != after_milli {
            self.emit(
                EventKind::Energy {
                    before_milli,
                    after_milli,
                },
                Some(actor),
                Some(target),
            );
            let cap = self.plan.units[target].kit.max_energy_milli();
            if target < self.plan.ally_count && after_milli > before_milli {
                if self.units[target].anti_creator_time_lock_value > 0 {
                    self.anti_creator_reduce_time_lock(actor, target, 1);
                }
                if self.is_targetable(target)
                    && let Some(mechanics) = self.mechanics(target)
                {
                    mechanics.on_energy_gained(self, target, after_milli - before_milli);
                }
                for owner in self.allies() {
                    if self.is_targetable(owner)
                        && let Some(mechanics) = self.mechanics(owner)
                    {
                        mechanics.on_ally_energy_restored(self, owner, after_milli - before_milli);
                    }
                }
            }
            if target < self.plan.ally_count && before_milli < cap && after_milli >= cap {
                for owner in self.allies() {
                    if self.units[owner].hp > 0
                        && let Some(mechanics) = self.mechanics(owner)
                    {
                        mechanics.on_ally_energy_full(self, owner, target);
                    }
                }
            }
        }
    }

    pub(super) fn fill_energy(&mut self, actor: usize) {
        self.set_energy(actor, actor, self.plan.units[actor].kit.max_energy_milli());
    }

    pub(super) fn emit(&mut self, kind: EventKind, source: Option<usize>, target: Option<usize>) {
        if let Some(events) = &mut self.log {
            events.push(Event {
                av_micros: self.av_micros,
                wave_index: self.wave_index,
                source_id: source.map(|unit| self.plan.units[unit].id.clone()),
                target_id: target.map(|unit| self.plan.units[unit].id.clone()),
                kind,
            });
        }
    }
}

pub(super) fn combine_damage_factors(first_bp: u32, second_bp: u32) -> u32 {
    (u64::from(first_bp) * u64::from(second_bp) / 10_000).min(u64::from(u32::MAX)) as u32
}

pub(super) fn saturating_stat(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

pub(super) fn gauge_for(basis_points: u16) -> u64 {
    GAUGE_FULL / 10_000 * u64::from(basis_points)
}
