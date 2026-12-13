//! Official enemy single-target and multi-hit attack resolvers.

use crate::Action;
use crate::DamageKind;
use crate::EventKind;
use crate::battle::Battle;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::{EnemyDebuffKind, EnemyDotScale, EnemyDotSpec, EnemyOnHit};
use crate::battle::periodic::{DotScale, SkillDot};
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::fixture::Element;

impl Battle<'_> {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn resolve_official_enemy_repeated_single_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        hit_count: u8,
        per_hit_multiplier_bp: u32,
        per_hit_sp_milli: u32,
        on_hit: Option<EnemyOnHit>,
    ) {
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
        let mut total_sp = 0_u32;
        for _ in 0..hit_count {
            if self.units[target].hp == 0 {
                break;
            }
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
            total_sp = total_sp.saturating_add(per_hit_sp_milli);
            self.apply_enemy_post_hit_effects(actor, target, on_hit);
        }
        self.on_ally_attacked_by_enemy(target);
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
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
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
        self.trigger_supporting_fire(actor, target);
        if self.enemies().contains(&actor) && self.is_party_unit(target) {
            self.trigger_kafka_pursuit_on_target(target, Some(actor));
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn resolve_official_enemy_split_single_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        hit_multipliers_bp: [u32; 3],
        hit_sp_milli: [u32; 3],
        hit_count: u8,
        post_dot: Option<(EnemyDotSpec, u8)>,
    ) {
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
        let mut total_sp = 0_u32;
        for index in 0..usize::from(hit_count).min(3) {
            if self.units[target].hp == 0 {
                break;
            }
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: hit_multipliers_bp[index],
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            total_sp = total_sp.saturating_add(hit_sp_milli[index]);
            self.apply_enemy_post_hit_effects(actor, target, None);
        }
        if let Some((dot, stacks)) = post_dot
            && self.units[target].hp > 0
            && self.roll_status(actor, target, dot.base_chance_bp, false)
        {
            let damage = match dot.scale {
                EnemyDotScale::Attack(bp) => DotScale::Attack(bp),
                EnemyDotScale::TargetMaxHp(hp_bp) => DotScale::TargetHp {
                    hp_bp,
                    attack_cap_bp: u16::MAX,
                },
                EnemyDotScale::TargetMaxHpCapped {
                    hp_bp,
                    attack_cap_bp,
                } => DotScale::TargetHp {
                    hp_bp,
                    attack_cap_bp,
                },
            };
            self.inflict_skill_dot_stacks(
                actor,
                target,
                SkillDot {
                    element: dot.element,
                    damage,
                    origin: Action::Basic,
                    turns: dot.turns,
                    max_stacks: dot.max_stacks,
                },
                stacks,
            );
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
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
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
        self.trigger_supporting_fire(actor, target);
        if self.enemies().contains(&actor) && self.is_party_unit(target) {
            self.trigger_kafka_pursuit_on_target(target, Some(actor));
        }
    }

    pub(in crate::battle) fn resolve_official_enemy_single_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    ) {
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
        self.on_ally_attacked_by_enemy(target);
        self.apply_enemy_post_hit_effects(actor, target, on_hit);
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
        if self.units[energy_recipient].hp > 0 && sp_hit_milli > 0 {
            self.gain_energy(actor, energy_recipient, sp_hit_milli);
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
        if self.enemies().contains(&actor) && self.is_party_unit(target) {
            self.trigger_kafka_pursuit_on_target(target, Some(actor));
        }
    }

    pub(in crate::battle) fn resolve_official_enemy_multi_hit(
        &mut self,
        actor: usize,
        primary: usize,
        targets: &[(usize, u32, u32)],
        element: Element,
        on_hit: Option<EnemyOnHit>,
    ) {
        self.resolve_official_enemy_multi_hit_with_random_debuff(
            actor, primary, targets, element, on_hit, None,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn resolve_official_enemy_multi_hit_with_random_debuff(
        &mut self,
        actor: usize,
        primary: usize,
        targets: &[(usize, u32, u32)],
        element: Element,
        on_hit: Option<EnemyOnHit>,
        random_debuff: Option<(EnemyOnHit, usize, usize)>,
    ) {
        let shielded: Vec<_> = targets
            .iter()
            .map(|&(target, _, sp_hit_milli)| {
                (target, self.shield_amount(target) > 0, sp_hit_milli)
            })
            .collect();
        for &(target, _, _) in targets {
            if let Some(rules) = self.mechanics(target) {
                rules.on_enemy_targeted(self, target);
            }
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(primary));
        self.enemy_action = Some(actor);
        for &(target, _, _) in targets {
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.before_enemy_attack_seen(self, owner, target);
                }
            }
        }
        for &(target, multiplier_bp, _) in targets {
            if self.units[target].hp == 0 {
                continue;
            }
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
            self.on_ally_attacked_by_enemy(target);
            self.apply_enemy_post_hit_effects(actor, target, on_hit);
        }
        if let Some((debuff, max_targets_gt2, max_targets_le2)) = random_debuff {
            let alive: Vec<_> = self
                .party_units()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect();
            let (mut pool, max_picks) = if alive.len() > 2 {
                let filtered: Vec<_> = alive
                    .into_iter()
                    .filter(|&unit| {
                        !matches!(
                            debuff,
                            EnemyOnHit::Debuff {
                                kind: EnemyDebuffKind::DefenseDown,
                                ..
                            }
                        ) || !self.units[unit]
                            .debuffs
                            .iter()
                            .any(|d| d.source == actor && d.kind == DebuffKind::DefenseDown)
                    })
                    .collect();
                (filtered, max_targets_gt2)
            } else {
                (alive, max_targets_le2)
            };
            for _ in 0..max_picks {
                if pool.is_empty() {
                    break;
                }
                let index = self.random_index(pool.len());
                let chosen = pool.swap_remove(index);
                self.apply_enemy_on_hit_effect(actor, chosen, debuff, false);
            }
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        for &(target, was_shielded, sp_hit_milli) in &shielded {
            let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
            if self.units[energy_recipient].hp > 0 && sp_hit_milli > 0 {
                self.gain_energy(actor, energy_recipient, sp_hit_milli);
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
}
