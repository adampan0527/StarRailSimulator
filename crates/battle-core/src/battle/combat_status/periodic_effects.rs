//! Heal-over-time, break DoT, entanglement, elation control, and beast venom helpers.

use crate::{Action, DamageKind, EventKind, StatusKind, fixture::Element};

use super::{
    super::{Battle, resolve::gauge_for},
    BreakDot, DebuffKind, Entanglement, HealOverTime,
};

impl Battle<'_> {
    pub(in crate::battle) fn apply_heal_over_time(
        &mut self,
        source: usize,
        target: usize,
        turns: u32,
        origin: Action,
    ) {
        self.refresh_heal_over_time(source, target, turns, origin, false);
    }

    pub(in crate::battle) fn apply_shared_heal_over_time(
        &mut self,
        source: usize,
        target: usize,
        turns: u32,
        origin: Action,
    ) {
        self.refresh_heal_over_time(source, target, turns, origin, true);
    }

    pub(in crate::battle) fn refresh_heal_over_time(
        &mut self,
        source: usize,
        target: usize,
        turns: u32,
        origin: Action,
        shared: bool,
    ) {
        if !self.is_targetable(target) {
            return;
        }
        let heals = &mut self.units[target].heals_over_time;
        let status = HealOverTime {
            source,
            origin,
            turns,
        };
        if let Some(existing) = heals
            .iter_mut()
            .find(|heal| heal.source == source && (shared || heal.origin == origin))
        {
            *existing = status;
        } else if turns > 0 {
            heals.push(status);
        }
    }

    pub(in crate::battle) fn tick_heals_over_time(&mut self, target: usize) {
        let heals = self.units[target].heals_over_time.clone();
        for heal in heals {
            if let Some(mechanics) = self.mechanics(heal.source) {
                mechanics.heal_over_time(self, heal.source, target, heal.origin);
            }
        }
        let heals = &mut self.units[target].heals_over_time;
        for heal in heals.iter_mut() {
            heal.turns = heal.turns.saturating_sub(1);
        }
        heals.retain(|heal| heal.turns > 0);
    }

    pub(in crate::battle) fn apply_break_dot(
        &mut self,
        source: usize,
        target: usize,
        element: Element,
        origin: Action,
    ) {
        if self.resists_debuff(target) {
            return;
        }
        let status = BreakDot {
            source,
            origin,
            element,
            turns: 2,
        };
        let dots = &mut self.units[target].break_dots;
        if let Some(dot) = dots.iter_mut().find(|dot| dot.element == element) {
            *dot = status;
        } else {
            dots.push(status);
        }
        self.record_enemy_debuff(target);
    }

    pub(in crate::battle) fn tick_break_dots(&mut self, target: usize) {
        let dots = self.units[target].break_dots.clone();
        for dot in dots {
            if self.units[target].hp == 0 {
                return;
            }
            self.break_status_hit(
                dot.source,
                target,
                dot.element,
                dot.origin,
                DamageKind::DamageOverTime,
            );
        }
        self.units[target].break_dots.retain_mut(|dot| {
            dot.turns = dot.turns.saturating_sub(1);
            dot.turns > 0
        });
    }

    pub(in crate::battle) fn apply_entanglement(
        &mut self,
        source: usize,
        target: usize,
        origin: Action,
        break_effect_bp: u32,
    ) {
        if self.resists_enemy_control(source, target) || self.resists_debuff(target) {
            return;
        }
        self.units[target].entanglement = Some(Entanglement {
            source,
            origin,
            stacks: 1,
            skill_damage_bp: None,
        });
        self.abort_black_tide_revenge_if_triggered(target);
        self.record_enemy_debuff(target);
        self.emit(
            EventKind::StatusApplied(StatusKind::Entangled),
            Some(source),
            Some(target),
        );
        let delay = gauge_for(2_000) / 10_000 * (10_000 + u64::from(break_effect_bp));
        self.shift_gauge(
            source,
            target,
            self.units[target].gauge_quanta + delay,
            false,
        );
    }

    pub(in crate::battle) fn apply_enemy_entanglement(
        &mut self,
        source: usize,
        target: usize,
        delay_bp: u16,
        damage_multiplier_bp: u16,
    ) {
        if self.resists_enemy_control(source, target) || self.resists_debuff(target) {
            return;
        }
        self.units[target].entanglement = Some(Entanglement {
            source,
            origin: Action::Basic,
            stacks: 1,
            skill_damage_bp: Some(damage_multiplier_bp),
        });
        self.record_enemy_debuff(target);
        self.emit(
            EventKind::StatusApplied(StatusKind::Entangled),
            Some(source),
            Some(target),
        );
        self.delay_action(source, target, delay_bp);
    }

    pub(in crate::battle) fn stack_entanglement(&mut self, target: usize) {
        if let Some(status) = &mut self.units[target].entanglement {
            status.stacks = (status.stacks + 1).min(5);
        }
    }

    pub(in crate::battle) fn tick_entanglement(&mut self, target: usize) {
        let Some(status) = self.units[target].entanglement.take() else {
            return;
        };
        if let Some(multiplier_bp) = status.skill_damage_bp {
            self.secondary_hit(
                status.source,
                target,
                Element::Quantum,
                multiplier_bp.saturating_mul(status.stacks),
                DamageKind::Additional,
                status.origin,
            );
        } else {
            self.break_status_hit_scaled(
                status.source,
                target,
                Element::Quantum,
                status.origin,
                DamageKind::Additional,
                6_000 * status.stacks,
            );
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::Entangled),
            Some(status.source),
            Some(target),
        );
    }

    pub(in crate::battle) fn apply_elation_control(
        &mut self,
        source: usize,
        target: usize,
        sp_chance_bp: u32,
    ) -> bool {
        // Replace any existing ElationControl on target (single active instance).
        let existing: Vec<_> = self.units[target]
            .debuffs
            .iter()
            .filter_map(|status| match status.kind {
                DebuffKind::ElationControl { sp_chance_bp } => Some((status.source, sp_chance_bp)),
                _ => None,
            })
            .collect();
        for (old_source, old_chance) in existing {
            self.remove_debuff(
                old_source,
                target,
                DebuffKind::ElationControl {
                    sp_chance_bp: old_chance,
                },
            );
        }
        self.store_debuff(
            source,
            target,
            DebuffKind::ElationControl { sp_chance_bp },
            0,
            None,
        )
    }

    pub(in crate::battle) fn has_elation_control(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| matches!(status.kind, DebuffKind::ElationControl { .. }))
    }

    pub(in crate::battle) fn remove_elation_control(&mut self, target: usize) -> bool {
        let matches: Vec<_> = self.units[target]
            .debuffs
            .iter()
            .filter_map(|status| match status.kind {
                DebuffKind::ElationControl { sp_chance_bp } => Some((status.source, sp_chance_bp)),
                _ => None,
            })
            .collect();
        if matches.is_empty() {
            return false;
        }
        for (source, sp_chance_bp) in matches {
            self.remove_debuff(source, target, DebuffKind::ElationControl { sp_chance_bp });
        }
        true
    }

    pub(in crate::battle) fn clear_elation_control_from(&mut self, source: usize) {
        let targets: Vec<_> = self.party_units().collect();
        for target in targets {
            let matches: Vec<_> = self.units[target]
                .debuffs
                .iter()
                .filter_map(|status| match status.kind {
                    DebuffKind::ElationControl { sp_chance_bp } if status.source == source => {
                        Some(sp_chance_bp)
                    }
                    _ => None,
                })
                .collect();
            for sp_chance_bp in matches {
                self.remove_debuff(source, target, DebuffKind::ElationControl { sp_chance_bp });
            }
        }
    }

    pub(in crate::battle) fn trigger_elation_control_on_basic(&mut self, actor: usize) {
        let matches: Vec<_> = self.units[actor]
            .debuffs
            .iter()
            .filter_map(|status| match status.kind {
                DebuffKind::ElationControl { sp_chance_bp } => Some((status.source, sp_chance_bp)),
                _ => None,
            })
            .collect();
        for (source, sp_chance_bp) in matches {
            if sp_chance_bp >= 10_000 || self.rng.below(10_000) < u64::from(sp_chance_bp) {
                self.restore_skill_points(actor, 1);
            }
            self.remove_debuff(source, actor, DebuffKind::ElationControl { sp_chance_bp });
        }
    }

    pub(in crate::battle) fn apply_beast_venom(
        &mut self,
        source: usize,
        target: usize,
        fatigue_bp: u32,
        turns: u32,
    ) -> bool {
        self.apply_debuff(source, target, DebuffKind::BeastVenom, fatigue_bp, turns)
    }

    pub(in crate::battle) fn has_beast_venom(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind == DebuffKind::BeastVenom)
    }

    pub(in crate::battle) fn remove_beast_venom(&mut self, target: usize) -> bool {
        let sources: Vec<_> = self.units[target]
            .debuffs
            .iter()
            .filter(|status| status.kind == DebuffKind::BeastVenom)
            .map(|status| status.source)
            .collect();
        if sources.is_empty() {
            return false;
        }
        for source in sources {
            self.remove_debuff(source, target, DebuffKind::BeastVenom);
        }
        true
    }

    pub(in crate::battle) fn clear_beast_venom_from(
        &mut self,
        source: usize,
        advance_action: bool,
    ) {
        let targets: Vec<_> = self.party_units().collect();
        for target in targets {
            let has_from = self.units[target]
                .debuffs
                .iter()
                .any(|status| status.kind == DebuffKind::BeastVenom && status.source == source);
            if has_from {
                self.remove_debuff(source, target, DebuffKind::BeastVenom);
                if advance_action && self.units[target].hp > 0 {
                    self.advance(target, 10_000);
                }
            }
        }
    }

    pub(in crate::battle) fn cleanse_beast_venom_on_elation(&mut self, actor: usize) {
        if self.remove_beast_venom(actor) && self.units[actor].hp > 0 {
            self.advance(actor, 10_000);
        }
    }

    pub(in crate::battle) fn apply_beast_paralyze(
        &mut self,
        source: usize,
        target: usize,
        turns: u32,
    ) -> bool {
        self.apply_debuff(source, target, DebuffKind::BeastParalyze, 0, turns)
    }

    pub(in crate::battle) fn consume_beast_paralyze(&mut self, target: usize) -> bool {
        let Some(source) = self.units[target]
            .debuffs
            .iter()
            .find(|status| status.kind == DebuffKind::BeastParalyze)
            .map(|status| status.source)
        else {
            return false;
        };
        self.remove_debuff(source, target, DebuffKind::BeastParalyze);
        true
    }

    pub(in crate::battle) fn is_ultimate_disabled_by_debuff(&self, actor: usize) -> bool {
        self.units[actor].debuffs.iter().any(|status| {
            matches!(
                status.kind,
                DebuffKind::BeastVenom | DebuffKind::BeastParalyze
            )
        })
    }
}
