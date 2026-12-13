//! Official enemy bounce attack resolvers.

use crate::DamageKind;
use crate::EventKind;
use crate::battle::Battle;
use crate::battle::enemy::EnemyOnHit;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn resolve_official_enemy_non_repeating_bounce(
        &mut self,
        actor: usize,
        primary: usize,
        element: Element,
        total_hits: u8,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    ) {
        let mut hit_records: Vec<(usize, bool, u32)> = Vec::new();
        let mut record_hit = |battle: &mut Self, target: usize, sp_milli: u32| {
            if let Some((_, _, total_sp)) = hit_records
                .iter_mut()
                .find(|(recorded, _, _)| *recorded == target)
            {
                *total_sp = total_sp.saturating_add(sp_milli);
            } else {
                hit_records.push((target, battle.shield_amount(target) > 0, sp_milli));
            }
        };

        if let Some(rules) = self.mechanics(primary) {
            rules.on_enemy_targeted(self, primary);
        }
        record_hit(self, primary, sp_hit_milli);
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(primary));
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.before_enemy_attack_seen(self, owner, primary);
            }
        }
        self.strike(
            actor,
            primary,
            DamageKind::Direct,
            Hit {
                element,
                multiplier_bp,
                toughness: 0,
                origin: None,
                scale: DamageScale::Attack,
            },
        );
        self.apply_enemy_post_hit_effects(actor, primary, None);

        let mut last_target = primary;
        for _ in 1..total_hits {
            let living: Vec<_> = self
                .party_units()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect();
            if living.is_empty() {
                break;
            }
            let candidates: Vec<_> = if living.len() > 1 {
                living
                    .iter()
                    .copied()
                    .filter(|&unit| unit != last_target)
                    .collect()
            } else {
                living
            };
            let target = candidates[self.random_index(candidates.len())];
            last_target = target;
            record_hit(self, target, sp_hit_milli);
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            self.apply_enemy_post_hit_effects(actor, target, None);
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        for (target, was_shielded, total_sp) in hit_records {
            let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
            if self.units[energy_recipient].hp > 0 && total_sp > 0 {
                self.gain_energy(actor, energy_recipient, total_sp);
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
        }
        self.resolve_follow_ups();
        self.trigger_supporting_fire(actor, primary);
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn resolve_official_enemy_bounce(
        &mut self,
        actor: usize,
        primary: usize,
        element: Element,
        primary_multiplier_bp: u32,
        primary_sp_hit_milli: u32,
        bounce_count: u8,
        bounce_multiplier_bp: u32,
        bounce_sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    ) {
        let mut hit_records: Vec<(usize, bool, u32)> = Vec::new();
        let mut record_hit = |battle: &mut Self, target: usize, sp_milli: u32| {
            if let Some((_, _, total_sp)) = hit_records
                .iter_mut()
                .find(|(recorded, _, _)| *recorded == target)
            {
                *total_sp = total_sp.saturating_add(sp_milli);
            } else {
                hit_records.push((target, battle.shield_amount(target) > 0, sp_milli));
            }
        };

        if let Some(rules) = self.mechanics(primary) {
            rules.on_enemy_targeted(self, primary);
        }
        record_hit(self, primary, primary_sp_hit_milli);
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(primary));
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.before_enemy_attack_seen(self, owner, primary);
            }
        }
        self.strike(
            actor,
            primary,
            DamageKind::Direct,
            Hit {
                element,
                multiplier_bp: primary_multiplier_bp,
                toughness: 0,
                origin: None,
                scale: DamageScale::Attack,
            },
        );
        self.apply_enemy_post_hit_effects(actor, primary, on_hit);

        for _ in 0..bounce_count {
            let candidates: Vec<_> = self
                .party_units()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect();
            if candidates.is_empty() {
                break;
            }
            let target = candidates[self.random_index(candidates.len())];
            record_hit(self, target, bounce_sp_hit_milli);
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: bounce_multiplier_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            self.apply_enemy_post_hit_effects(actor, target, on_hit);
        }
        for &(target, _, _) in &hit_records {
            self.on_ally_attacked_by_enemy(target);
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        for (target, was_shielded, total_sp) in hit_records {
            let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
            if self.units[energy_recipient].hp > 0 && total_sp > 0 {
                self.gain_energy(actor, energy_recipient, total_sp);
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
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
        self.trigger_supporting_fire(actor, primary);
    }

    pub(in crate::battle) fn resolve_official_enemy_liberation_bounce(
        &mut self,
        actor: usize,
        element: Element,
        hit_count: u8,
        per_hit_multiplier_bp: u32,
        per_hit_sp_milli: u32,
        on_hit: Option<EnemyOnHit>,
    ) {
        let Some(first_target) = self.select_official_enemy_target(actor) else {
            return;
        };
        let mut hit_records: Vec<(usize, bool, u32)> = Vec::new();
        let mut record_hit = |battle: &mut Self, target: usize, sp_milli: u32| {
            if let Some((_, _, total_sp)) = hit_records
                .iter_mut()
                .find(|(recorded, _, _)| *recorded == target)
            {
                *total_sp = total_sp.saturating_add(sp_milli);
            } else {
                hit_records.push((target, battle.shield_amount(target) > 0, sp_milli));
            }
        };

        if let Some(rules) = self.mechanics(first_target) {
            rules.on_enemy_targeted(self, first_target);
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(first_target));
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.before_enemy_attack_seen(self, owner, first_target);
            }
        }
        for step in 0..hit_count {
            let target = if step == 0 && self.can_enemy_target(first_target) {
                Some(first_target)
            } else {
                self.select_official_enemy_target(actor)
            };
            let Some(target) = target else {
                break;
            };
            record_hit(self, target, per_hit_sp_milli);
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: per_hit_multiplier_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            self.apply_enemy_post_hit_effects(actor, target, on_hit);
        }
        for &(target, _, _) in &hit_records {
            self.on_ally_attacked_by_enemy(target);
        }
        self.finish_enemy_action();
        for (target, was_shielded, total_sp) in hit_records {
            let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
            if self.units[energy_recipient].hp > 0 && total_sp > 0 {
                self.gain_energy(actor, energy_recipient, total_sp);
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
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
        self.trigger_supporting_fire(actor, first_target);
    }
}
