//! Toughness reduction, Weakness Break, and Super Break resolution.

use crate::Action;
use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::resolve::DamageCritical;
use crate::battle::resolve::DamageEvent;
use crate::battle::resolve::SuperBreakConversion;
use crate::battle::resolve::SuperBreakSegment;
use crate::battle::resolve::SuperBreakTarget;
use crate::battle::resolve::gauge_for;
use crate::damage;
use crate::fixture::BREAK_DELAY_BP;
use crate::fixture::Element;
use crate::fixture::GAUGE_FULL;
use crate::fixture::Stats;

impl Battle<'_> {
    pub(in crate::battle) fn toughness_support(&self, actor: usize) -> (u64, u16) {
        if !self.is_party_unit(actor) {
            return (0, 0);
        }
        self.allies()
            .filter(|&owner| self.is_targetable(owner))
            .filter_map(|owner| self.mechanics(owner).map(|rules| (owner, rules)))
            .fold((0, 0), |(efficiency, off_element), (owner, rules)| {
                (
                    efficiency + u64::from(rules.ally_toughness_bonus_bp(self, owner, actor)),
                    off_element.max(rules.off_element_toughness_bp(self, owner, actor)),
                )
            })
    }

    pub(in crate::battle) fn apply_attack_toughness(
        &mut self,
        actor: usize,
        target: usize,
        impact: (Element, SuperBreakSegment),
        origin: Option<Action>,
        source: Stats,
        conversion: SuperBreakConversion,
    ) {
        if self.units[target].hp == 0 || self.units[target].enemy_state.toughness_locked {
            return;
        }
        let (element, mut segment) = impact;
        let normal_before = self.units[target].toughness;
        let extra = self
            .live_extra_toughness(target)
            .filter(|pool| pool.remaining > 0);
        segment.full_toughness |= normal_before == 0 && extra.is_some();
        let (team_toughness_bp, off_element_bp) = self.toughness_support(actor);
        let reduction = if segment.precise_conversion {
            let precision = segment.scaled_hundredths(team_toughness_bp, off_element_bp);
            let carried = precision + u32::from(self.units[target].toughness_reduction_remainder);
            let reduction = (carried / 100).min(u32::from(u16::MAX)) as u16;
            let remaining =
                u32::from(normal_before) + extra.map_or(0, |pool| u32::from(pool.remaining));
            // Carry fractional reductions between hits while a toughness pool is still live.
            self.units[target].toughness_reduction_remainder = if u32::from(reduction) < remaining {
                (carried % 100) as u8
            } else {
                0
            };
            reduction
        } else {
            segment.scaled(team_toughness_bp, off_element_bp)
        };
        if reduction == 0 {
            return;
        }
        let convert = if self.tracks_super_break
            && !matches!(conversion, SuperBreakConversion::None)
            && self.is_party_unit(actor)
            && self.enemies().contains(&target)
            && self.is_targetable(target)
            && (normal_before == 0
                || self.allies().any(|owner| {
                    self.is_targetable(owner)
                        && self
                            .mechanics(owner)
                            .is_some_and(|rules| rules.allows_unbroken_super_break(self, owner))
                }))
            && let Some(origin) = origin
        {
            segment.unbroken = normal_before > 0;
            self.record_super_break_segment(target, element, segment);
            Some(origin)
        } else {
            None
        };
        if normal_before > 0 {
            if self.units[target].enemy_state.toughness_layers_remaining > 0 {
                self.apply_layered_toughness_reduction(
                    actor, target, element, origin, source, reduction,
                );
            } else {
                let min_floor = u16::from(self.units[target].enemy_state.min_toughness_one);
                let after = normal_before.saturating_sub(reduction).max(min_floor);
                self.set_toughness(actor, target, after);
                self.notify_toughness_reduced(actor, target, origin, normal_before - after);
                if after == 0 {
                    self.resolve_weakness_break(actor, target, element, origin, source);
                }
            }
        }
        let overflow = reduction.saturating_sub(normal_before);
        if self.is_targetable(target)
            && overflow > 0
            && let Some(pool) = extra
        {
            let after = pool.remaining.saturating_sub(overflow);
            self.set_extra_toughness(actor, target, after);
            self.notify_toughness_reduced(actor, target, origin, pool.remaining - after);
            if after == 0 {
                self.resolve_weakness_break(actor, target, element, origin, source);
            }
        }
        if self.units[target].toughness_reduction_remainder > 0
            && self.units[target].toughness == 0
            && self
                .live_extra_toughness(target)
                .is_none_or(|pool| pool.remaining == 0)
        {
            self.units[target].toughness_reduction_remainder = 0;
        }
        if let (Some(origin), SuperBreakConversion::FollowUp(bp)) = (convert, conversion)
            && self.is_targetable(target)
        {
            self.resolve_super_break_segments(
                (actor, source),
                origin,
                (target, element),
                &[segment],
                (actor, bp),
            );
        }
    }

    /// Adds fixed, weakness-ignoring toughness measured in hundredths of the combat scale.
    pub(in crate::battle) fn fixed_attack_toughness(
        &mut self,
        (provider, actor): (usize, usize),
        target: usize,
        element: Element,
        origin: Action,
        toughness_hundredths: u16,
    ) {
        let mut source = self.plan.units[actor].stats;
        if let Some(rules) = self.mechanics(actor) {
            source.break_effect_bp = source
                .break_effect_bp
                .saturating_add(rules.break_effect_bonus_bp(self, actor));
        }
        self.apply_attack_toughness(
            actor,
            target,
            (
                element,
                SuperBreakSegment {
                    base: toughness_hundredths,
                    personal_efficiency_bp: 0,
                    full_toughness: true,
                    unbroken: false,
                    fixed_provider: Some(provider),
                    precise_conversion: true,
                },
            ),
            Some(origin),
            source,
            SuperBreakConversion::Attack,
        );
    }

    pub(in crate::battle) fn notify_toughness_reduced(
        &mut self,
        actor: usize,
        target: usize,
        origin: Option<Action>,
        reduced: u16,
    ) {
        if origin.is_none() || !self.is_party_unit(actor) || !self.enemies().contains(&target) {
            return;
        }
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.on_toughness_reduced(self, owner, actor, reduced);
            }
        }
    }

    pub(in crate::battle) fn resolve_weakness_break(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        origin: Option<Action>,
        source: crate::fixture::Stats,
    ) {
        self.emit(EventKind::WeaknessBroken, Some(actor), Some(target));
        self.on_enemy_weakness_broken(actor, target);
        self.resolve_damage(
            actor,
            target,
            element,
            DamageEvent {
                kind: DamageKind::WeaknessBreak,
                critical: DamageCritical::Never,
                origin,
                assisted_by: None,
                from_break: true,
                defense_ignore_bp: 0,
            },
            |view| {
                let mut adjusted = source;
                adjusted.break_effect_bp = adjusted
                    .break_effect_bp
                    .saturating_add(view.bonus.break_effect_bp);
                damage::weakness_break(adjusted, view.target, element, 10_000)
            },
        );
        if !self.is_party_unit(actor) && self.units[target].enemy_state.vanity_crown.is_some() {
            self.units[target].enemy_state.vanity_crown = None;
            self.units[target].enemy_state.vanity_attack_damage = 0;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(target),
            );
        }
        if self.units[target].hp > 0 {
            let delayed = self.units[target].gauge_quanta + gauge_for(BREAK_DELAY_BP);
            self.shift_gauge(actor, target, delayed, false);
            if source.level == 80
                && let Some(action) = origin
            {
                let break_effect = self.effective_break_effect(actor);
                match element {
                    Element::Ice if self.roll_status(actor, target, 15_000, true) => {
                        self.apply_break_freeze(actor, target, action);
                    }
                    Element::Thunder => self.apply_break_shock(actor, target, action),
                    Element::Quantum if self.roll_status(actor, target, 15_000, true) => {
                        self.apply_entanglement(actor, target, action, break_effect);
                    }
                    Element::Imaginary if self.roll_status(actor, target, 15_000, true) => {
                        self.apply_imprisonment(actor, target, break_effect);
                    }
                    Element::Wind | Element::Physical | Element::Fire
                        if self.roll_effect(actor, target, 15_000) =>
                    {
                        self.apply_break_dot(actor, target, element, action)
                    }
                    _ => {}
                }
            }
        }
        if let Some(action) = origin {
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.on_weakness_break(self, owner, actor, target, action);
                }
            }
        }
        self.equipment_on_weakness_break(actor, target);
    }

    pub(in crate::battle) fn record_half_hp_crossing(&mut self, target: usize, hp_before: u32) {
        let (hp, max_hp) = self.hp(target);
        if self.enemies().contains(&target)
            && hp_before > max_hp / 2
            && hp <= max_hp / 2
            && !self.crossed_half.contains(&target)
        {
            self.crossed_half.push(target);
        }
    }

    pub(in crate::battle) fn record_super_break_segment(
        &mut self,
        target: usize,
        element: Element,
        segment: SuperBreakSegment,
    ) {
        if let Some(group) = self
            .super_break_targets
            .iter_mut()
            .find(|group| group.target == target && group.element == element)
        {
            group.toughness_segments.push(segment);
        } else {
            self.super_break_targets.push(SuperBreakTarget {
                target,
                element,
                toughness_segments: vec![segment],
            });
        }
    }

    pub(in crate::battle) fn resolve_super_breaks(
        &mut self,
        actor: usize,
        origin: Action,
        targets: &[SuperBreakTarget],
    ) {
        if targets.is_empty() {
            return;
        }
        let mut source = self.plan.units[actor].stats;
        if let Some(rules) = self.mechanics(actor) {
            source.break_effect_bp = source
                .break_effect_bp
                .saturating_add(rules.break_effect_bonus_bp(self, actor));
        }
        for group in targets {
            let SuperBreakTarget {
                target,
                element,
                toughness_segments,
            } = group;
            for owner in self.allies() {
                if !self.is_targetable(*target) || !self.is_targetable(owner) {
                    continue;
                }
                let Some(rules) = self.mechanics(owner) else {
                    continue;
                };
                let multiplier = rules.super_break_multiplier_bp(self, owner, actor, *target);
                if multiplier == 0 {
                    continue;
                }
                self.resolve_super_break_segments(
                    (actor, source),
                    origin,
                    (*target, *element),
                    toughness_segments,
                    (owner, multiplier),
                );
            }
        }
    }

    pub(in crate::battle) fn resolve_super_break_segments(
        &mut self,
        (actor, source): (usize, Stats),
        origin: Action,
        (target, element): (usize, Element),
        segments: &[SuperBreakSegment],
        (owner, multiplier): (usize, u16),
    ) {
        let provider = self.mechanics(owner);
        let hp_before = self.units[target].hp;
        let mut event = Self::break_damage_event(origin, DamageKind::SuperBreak);
        event.assisted_by = Some(owner);
        self.resolve_damage(actor, target, element, event, |view| {
            let mut adjusted = source;
            adjusted.break_effect_bp = adjusted
                .break_effect_bp
                .saturating_add(view.bonus.break_effect_bp);
            let toughness = segments
                .iter()
                .map(|segment| segment.converted_hundredths(view.bonus))
                .fold(0, u32::saturating_add);
            let toughness = if view.target.toughness > 0 {
                (u64::from(toughness) * 9 / 10) as u32
            } else {
                toughness
            };
            let multiplier = provider.as_ref().map_or(multiplier, |rules| {
                rules.super_break_multiplier_for_effect(multiplier, adjusted.break_effect_bp)
            });
            damage::super_break(adjusted, view.target, element, toughness, multiplier)
        });
        self.record_half_hp_crossing(target, hp_before);
    }

    pub(in crate::battle) fn skip_frozen_turn(
        &mut self,
        actor: usize,
        target: usize,
        thawed: bool,
    ) {
        self.shift_gauge(
            actor,
            target,
            if thawed { GAUGE_FULL / 2 } else { GAUGE_FULL },
            false,
        );
    }

    pub(in crate::battle) fn break_shock_hit(
        &mut self,
        actor: usize,
        target: usize,
        origin: Action,
    ) {
        self.break_status_hit(
            actor,
            target,
            Element::Thunder,
            origin,
            DamageKind::DamageOverTime,
        );
    }

    pub(in crate::battle) fn break_status_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        origin: Action,
        kind: DamageKind,
    ) {
        self.break_status_hit_scaled(actor, target, element, origin, kind, 10_000);
    }

    pub(in crate::battle) fn break_dot_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        origin: Action,
        ratio_bp: u16,
    ) {
        self.break_status_hit_scaled(
            actor,
            target,
            element,
            origin,
            DamageKind::DamageOverTime,
            ratio_bp,
        );
    }

    /// Deals damage from a break effect without causing another break or applying its statuses.
    pub(in crate::battle) fn break_status_hit_scaled(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        origin: Action,
        kind: DamageKind,
        ratio_bp: u16,
    ) {
        let event = Self::break_damage_event(origin, kind);
        self.resolve_break_status_hit(actor, target, element, event, u32::from(ratio_bp), u16::MAX);
    }

    pub(in crate::battle) fn break_hit_capped(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        origin: Action,
        ratio_bp: u16,
        max_toughness: u16,
    ) {
        let event = Self::break_damage_event(origin, DamageKind::WeaknessBreak);
        self.resolve_break_status_hit(
            actor,
            target,
            element,
            event,
            u32::from(ratio_bp),
            max_toughness,
        );
    }

    /// Resolves an added Break hit and its weakness-ignoring Toughness as part of the current attack.
    pub(in crate::battle) fn attack_break_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        origin: Action,
        ratio_bp: u32,
        toughness: u16,
    ) {
        let hp_before = self.units[target].hp;
        let event = Self::break_damage_event(origin, DamageKind::WeaknessBreak);
        self.resolve_break_status_hit(actor, target, element, event, ratio_bp, u16::MAX);
        let mut source = self.plan.units[actor].stats;
        let mut personal_efficiency_bp = 0;
        if let Some(rules) = self.mechanics(actor) {
            source.break_effect_bp = source
                .break_effect_bp
                .saturating_add(rules.break_effect_bonus_bp(self, actor));
            personal_efficiency_bp =
                rules.toughness_bonus_bp(self, actor, Some(origin), DamageKind::WeaknessBreak);
        }
        let segment = SuperBreakSegment {
            base: toughness,
            personal_efficiency_bp,
            full_toughness: true,
            unbroken: false,
            fixed_provider: None,
            precise_conversion: false,
        };
        self.apply_attack_toughness(
            actor,
            target,
            (element, segment),
            Some(origin),
            source,
            SuperBreakConversion::Attack,
        );
        self.record_half_hp_crossing(target, hp_before);
    }

    pub(in crate::battle) fn break_damage_event(origin: Action, kind: DamageKind) -> DamageEvent {
        DamageEvent {
            kind,
            critical: DamageCritical::Never,
            origin: Some(origin),
            assisted_by: None,
            from_break: true,
            defense_ignore_bp: 0,
        }
    }

    pub(in crate::battle) fn resolve_break_status_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        event: DamageEvent,
        ratio_bp: u32,
        max_toughness: u16,
    ) {
        if self.units[target].hp == 0 {
            return;
        }
        let mut source = self.plan.units[actor].stats;
        if let Some(mechanics) = self.mechanics(actor) {
            source.break_effect_bp = source
                .break_effect_bp
                .saturating_add(mechanics.break_effect_bonus_bp(self, actor));
        }
        let initial_break = event.kind == DamageKind::WeaknessBreak;
        self.resolve_damage(actor, target, element, event, |view| {
            let mut adjusted = source;
            adjusted.break_effect_bp = adjusted
                .break_effect_bp
                .saturating_add(view.bonus.break_effect_bp);
            if initial_break {
                let mut defender = view.target;
                defender.max_toughness = defender.max_toughness.min(max_toughness);
                damage::weakness_break(adjusted, defender, element, ratio_bp)
            } else {
                damage::break_status(adjusted, view.target, element, ratio_bp)
            }
        });
    }

    fn apply_layered_toughness_reduction(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        origin: Option<Action>,
        source: Stats,
        reduction: u16,
    ) {
        let mut remaining_red = reduction;
        while remaining_red > 0
            && self.units[target].hp > 0
            && !self.units[target].enemy_state.toughness_locked
            && self.units[target].toughness > 0
        {
            let cur = self.units[target].toughness;
            let used = remaining_red.min(cur);
            let after = cur - used;
            remaining_red -= used;
            self.set_toughness(actor, target, after);
            self.notify_toughness_reduced(actor, target, origin, used);
            if after == 0 {
                self.resolve_weakness_break(actor, target, element, origin, source);
                let layers = self.units[target]
                    .enemy_state
                    .toughness_layers_remaining
                    .saturating_sub(1);
                self.units[target].enemy_state.toughness_layers_remaining = layers;
                if layers > 0 && self.units[target].hp > 0 {
                    let layer_max = self.units[target].enemy_state.layer_max_toughness;
                    if layer_max > 0 {
                        self.set_toughness(actor, target, layer_max);
                    }
                } else {
                    break;
                }
            }
        }
    }
}
