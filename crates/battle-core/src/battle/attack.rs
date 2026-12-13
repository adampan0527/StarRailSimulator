//! Core attack notifications, generic enemy turn resolution, and attack submodules.

mod damage;
mod deal;
mod flow;
mod follow_up;
mod hit;
mod toughness;

use crate::{
    Action, EventKind,
    fixture::{Element, EnemyKit, EnemyTarget},
};

use super::{Battle, periodic::DotTiming};

impl Battle<'_> {
    pub(in crate::battle) fn notify_attack(
        &mut self,
        actor: usize,
        origin: Action,
        primary_target: Option<usize>,
    ) {
        self.notify_attack_except_partner(actor, origin, primary_target, None);
    }

    pub(in crate::battle) fn notify_attack_except_partner(
        &mut self,
        actor: usize,
        origin: Action,
        primary_target: Option<usize>,
        joint_partner: Option<usize>,
    ) {
        let landed = !self.attack_targets.is_empty();
        if self.tracks_fixed_attack_toughness && landed {
            for owner in self.allies() {
                if self.is_targetable(owner)
                    && let Some(mechanics) = self.mechanics(owner)
                    && mechanics.provides_fixed_attack_toughness()
                {
                    mechanics.before_super_breaks(self, owner, actor, origin);
                }
            }
        }
        let super_break_targets = std::mem::take(&mut self.super_break_targets);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.on_attack_finished(self, owner, actor, origin);
                if landed && joint_partner != Some(owner) {
                    mechanics.on_ally_attack(self, owner, actor, origin, primary_target);
                }
            }
        }
        self.resolve_super_breaks(actor, origin, &super_break_targets);
        self.finish_dot_batch(DotTiming::Detonation);
        if let Some(damage) = self.attack_damage.take()
            && landed
        {
            for owner in self.allies() {
                if self.is_targetable(owner)
                    && let Some(mechanics) = self.mechanics(owner)
                    && mechanics.tracks_attack_damage()
                {
                    mechanics.after_ally_attack_damage(self, owner, origin, damage);
                }
            }
        }
        let crossed_half = std::mem::take(&mut self.crossed_half);
        if !crossed_half.is_empty() {
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.after_attack(self, owner, actor, &crossed_half, origin);
                }
            }
        }
        if landed && self.is_party_unit(actor) {
            let attacked_enemies: Vec<_> = self
                .attack_targets
                .iter()
                .copied()
                .filter(|&target| self.enemies().contains(&target))
                .collect();
            self.on_enemies_attacked_by_ally(actor, &attacked_enemies);
            if !self.resolving_follow_up {
                self.notify_enemies_sanction_rate_on_ally_attack(origin);
            }
            self.trigger_enemy_counter_stances(actor, &attacked_enemies);
            self.on_hoolay_ally_attack_in_moon_rage(actor);
        }
    }

    pub(in crate::battle) fn resolve_enemy(&mut self, actor: usize, kit: &EnemyKit) {
        let taunt = self.allies().find(|&owner| {
            self.is_targetable(owner)
                && self
                    .mechanics(owner)
                    .is_some_and(|rules| rules.taunts_enemy(self, owner, actor))
        });
        let target = taunt.or_else(|| match kit.target {
            EnemyTarget::FirstLiving => {
                self.party_units().find(|&unit| self.can_enemy_target(unit))
            }
            EnemyTarget::RandomLiving => self.random_enemy_target(),
        });
        if let Some(target) = target {
            let was_shielded = self.shield_amount(target) > 0;
            if let Some(rules) = self.mechanics(target) {
                rules.on_enemy_targeted(self, target);
            }
            self.notify_active_ability(actor);
            self.begin_attack();
            self.emit(EventKind::EnemyAttack, Some(actor), Some(target));
            self.enemy_action = Some(actor);
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.before_enemy_attack_seen(self, owner, target);
                }
            }
            self.hit(actor, target, Element::Physical, 10_000, 0);
            self.on_ally_attacked_by_enemy(target);
            self.finish_enemy_action();
            self.on_enemy_attack_completed(actor);
            let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
            if self.units[energy_recipient].hp > 0 {
                self.gain_energy(actor, energy_recipient, kit.hit_energy_milli);
            }
            if self.units[target].hp > 0
                && let Some(mechanics) = self.mechanics(target)
            {
                mechanics.after_enemy_attack(self, target);
            }
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.after_enemy_attack_seen(self, owner, actor, target, was_shielded);
                }
            }
            self.resolve_follow_ups();
            self.notify_enemies_enemy_attacked();
            self.trigger_supporting_fire(actor, target);
        }
    }
}
