//! Official enemy targeting and attack action completion helpers.

mod bounce;
mod single;
mod split;

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn select_official_enemy_target(
        &mut self,
        actor: usize,
    ) -> Option<usize> {
        let taunt = self.allies().find(|&owner| {
            self.is_targetable(owner)
                && self
                    .mechanics(owner)
                    .is_some_and(|rules| rules.taunts_enemy(self, owner, actor))
        });
        if taunt.is_some() {
            return taunt;
        }
        if let Some(locked) = self.units[actor].enemy_state.locked_target
            && self.can_enemy_target(locked)
        {
            return Some(locked);
        }
        let prefers_team_lock = matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(kit) if kit.prefers_team_target_lock
        );
        if prefers_team_lock && let Some(team_locked) = self.team_locked_ally() {
            return Some(team_locked);
        }
        self.random_enemy_target()
    }

    pub(in crate::battle) fn on_ally_attacked_by_enemy(&mut self, target: usize) {
        if self.units[target].hp == 0 || !self.is_party_unit(target) {
            return;
        }
        self.stack_entanglement(target);
        let mut triggers: Vec<(usize, u32)> = Vec::new();
        let mut expired_sources: Vec<usize> = Vec::new();
        let mut index = 0;
        while index < self.units[target].debuffs.len() {
            let status = &mut self.units[target].debuffs[index];
            if let DebuffKind::DetonateMark { charges } = &mut status.kind {
                triggers.push((status.source, status.bp));
                *charges = charges.saturating_sub(1);
                if *charges == 0 {
                    let removed = self.units[target].debuffs.remove(index);
                    expired_sources.push(removed.source);
                    continue;
                }
            }
            index += 1;
        }
        for (source, multiplier_bp) in triggers {
            if self.units[target].hp == 0 {
                break;
            }
            self.strike(
                source,
                target,
                DamageKind::Additional,
                Hit {
                    element: Element::Imaginary,
                    multiplier_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
        }
        for source in expired_sources {
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(source),
                Some(target),
            );
        }
    }

    pub(in crate::battle) fn enemy_targeting_weight(&self, unit: usize) -> u64 {
        let weight =
            u32::from(self.plan.units[unit].stats.base_aggro) + self.lynx_aggro_bonus(unit);
        let ratio = if let Some(owner) = self.memosprite_owner(unit) {
            self.mechanics(owner)
                .map_or(10_000, |rules| rules.memosprite_aggro_multiplier_bp())
        } else {
            self.mechanics(unit)
                .map_or(10_000, |rules| rules.aggro_multiplier_bp(self, unit))
        };
        (u64::from(weight) * u64::from(ratio)).max(1)
    }

    pub(in crate::battle) fn finish_enemy_action(&mut self) {
        let actor = self.enemy_action.take();
        if std::mem::take(&mut self.enemy_attacked_party_in_action) {
            self.notify_beacon_enemy_attacked_party();
        }
        let gold_blood_ratio_bp = actor
            .filter(|&unit| self.enemies().contains(&unit))
            .map_or(0, |unit| {
                self.units[unit].enemy_state.gold_blood_dot_ratio_bp
            });
        let party: Vec<_> = self.party_units().collect();
        for target in party {
            let taken = std::mem::take(&mut self.units[target].gold_blood_attack_damage);
            if gold_blood_ratio_bp > 0
                && taken > 0
                && self.units[target].hp > 0
                && let Some(source) = actor
            {
                let dot_damage = percentage_of(taken, gold_blood_ratio_bp);
                if dot_damage > 0 {
                    self.inflict_fixed_base_dot(source, target, Element::Imaginary, dot_damage, 1);
                }
            }
        }
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.after_enemy_action(self, owner);
            }
        }
    }

    pub(in crate::battle) fn random_enemy_target(&mut self) -> Option<usize> {
        let mut weighted = self
            .party_units()
            .filter(|&unit| self.can_enemy_target(unit))
            .map(|unit| (unit, self.enemy_targeting_weight(unit)))
            .collect::<Vec<_>>();
        let &(_, first_weight) = weighted.first()?;
        if weighted.iter().all(|&(_, weight)| weight == first_weight) {
            let slot = self.rng.below(weighted.len() as u64) as usize;
            return Some(weighted[slot].0);
        }
        // Keep the original random range for fixtures with integer aggro weights.
        if weighted.iter().all(|&(_, weight)| weight % 10_000 == 0) {
            for (_, weight) in &mut weighted {
                *weight /= 10_000;
            }
        }
        let total = weighted.iter().map(|&(_, weight)| weight).sum();
        let mut roll = self.rng.below(total);
        weighted.into_iter().find_map(|(unit, weight)| {
            if roll < weight {
                return Some(unit);
            }
            roll -= weight;
            None
        })
    }

    pub(in crate::battle) fn can_enemy_target(&self, unit: usize) -> bool {
        self.is_targetable(unit)
            && !self
                .memosprite_owner(unit)
                .and_then(|owner| self.mechanics(owner))
                .is_some_and(|rules| rules.memosprite_is_backup())
    }
}
