//! Ability resolution, effect application, attack hit builders, and HP spend/heal helpers.

use crate::Action;
use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::resolve::DamageEvent;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::battle::resolve::PendingAttack;
use crate::battle::resolve::gauge_for;
use crate::battle::support::percentage_of;
use crate::fixture::Ability;
use crate::fixture::Effect;
use crate::fixture::Element;
use crate::fixture::Target;

impl Battle<'_> {
    pub(in crate::battle) fn queue_elation_skill_from_banger(&mut self, actor: usize) {
        self.pending_follow_ups
            .push_front(PendingAttack::ElationSkillFromBanger { actor });
    }

    pub(in crate::battle) fn is_ultimate_damage(&self, actor: usize, event: &DamageEvent) -> bool {
        match (event.kind, &self.plan.units[actor].kit) {
            (DamageKind::Direct, Kit::Official(kit)) => event
                .origin
                .is_some_and(|action| kit.mechanics.primary_attack_counts_as_ultimate(action)),
            (DamageKind::Direct, _) => event.origin.is_some_and(Action::is_ultimate),
            (DamageKind::FollowUp, Kit::Official(kit)) => {
                kit.mechanics.follow_up_counts_as_ultimate(event.origin)
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn is_follow_up_damage(
        &self,
        actor: usize,
        action: Option<Action>,
        kind: DamageKind,
    ) -> bool {
        match (kind, action, &self.plan.units[actor].kit) {
            (DamageKind::FollowUp, _, _) => true,
            (DamageKind::Direct | DamageKind::Elation, Some(action), Kit::Official(kit)) => {
                kit.mechanics
                    .primary_attack_counts_as_follow_up(self, actor, action)
                    || (kind == DamageKind::Direct
                        && action.is_ultimate()
                        && self.is_party_unit(actor)
                        && self.allies().any(|owner| {
                            self.is_targetable(owner)
                                && self
                                    .mechanics(owner)
                                    .is_some_and(|rules| rules.grants_ultimate_follow_up())
                        }))
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn resolve_ability(
        &mut self,
        actor: usize,
        target: Option<usize>,
        ability: Ability<'_>,
    ) {
        for effect in ability.effects {
            if matches!(effect, Effect::RandomHits { .. }) {
                self.apply_effect(actor, actor, *effect);
            } else if let Some(target) = target {
                self.apply_effect(actor, target, *effect);
            } else {
                let targets = match ability.target {
                    Target::SelfOnly => actor..actor + 1,
                    Target::AllAllies => {
                        for target in self.party_units() {
                            if self.is_targetable(target) {
                                self.apply_effect(actor, target, *effect);
                            }
                        }
                        continue;
                    }
                    Target::AllEnemies => self.enemies(),
                    Target::Ally | Target::OtherAlly | Target::Enemy => continue,
                };
                for target in targets {
                    self.apply_effect(actor, target, *effect);
                }
            }
        }
    }

    pub(in crate::battle) fn apply_effect(&mut self, actor: usize, target: usize, effect: Effect) {
        if self.units[target].hp == 0
            && !matches!(
                effect,
                Effect::BlastAdjacent { .. }
                    | Effect::MaxHpBlastAdjacent { .. }
                    | Effect::RandomHits { .. }
            )
        {
            return;
        }
        match effect {
            Effect::Hit {
                element,
                multiplier_bp,
                toughness,
            } => self.attack_hit(actor, target, element, multiplier_bp, toughness),
            Effect::WideHit {
                element,
                multiplier_bp,
                toughness,
            } => self.attack_hit_scaled(
                actor,
                target,
                element,
                multiplier_bp,
                toughness,
                DamageScale::Attack,
            ),
            Effect::MaxHpHit {
                element,
                multiplier_bp,
                toughness,
            } => self.attack_hit_scaled(
                actor,
                target,
                element,
                u32::from(multiplier_bp),
                toughness,
                DamageScale::MaxHp,
            ),
            Effect::BlastAdjacent {
                element,
                multiplier_bp,
                toughness,
            } => {
                let multiplier_bp = self.mechanics(actor).map_or(multiplier_bp, |mechanics| {
                    mechanics.blast_multiplier_bp(self, actor, self.action, multiplier_bp)
                });
                for neighbor in self.adjacent_enemies(target) {
                    self.attack_hit(actor, neighbor, element, multiplier_bp, toughness);
                }
            }
            Effect::MaxHpBlastAdjacent {
                element,
                multiplier_bp,
                toughness,
            } => {
                for neighbor in self.adjacent_enemies(target) {
                    self.attack_hit_scaled(
                        actor,
                        neighbor,
                        element,
                        u32::from(multiplier_bp),
                        toughness,
                        DamageScale::MaxHp,
                    );
                }
            }
            Effect::RandomHits { .. } | Effect::RepeatingSingleHits { .. } => {
                self.apply_multi_hit_effect(actor, target, effect);
            }
            Effect::DirectedAttack { .. }
            | Effect::DirectedRadiusAttack { .. }
            | Effect::DirectedAreaAttack => {
                if let Some(mechanics) = self.mechanics(actor) {
                    mechanics.resolve_special_attack(self, actor, target);
                }
            }
            Effect::Shield { amount, turns } => {
                self.apply_status(actor, target, StatusKind::Shield, amount, turns)
            }
            Effect::Vulnerability { bp, turns } => {
                self.apply_status(actor, target, StatusKind::Vulnerability, bp, turns)
            }
            Effect::SpeedUp { bp, turns } => {
                self.apply_status(actor, target, StatusKind::SpeedUp, bp, turns)
            }
            Effect::Heal(amount) => self.heal_unit(actor, target, amount),
            Effect::Advance(bp) => {
                let gauge = self.units[target]
                    .gauge_quanta
                    .saturating_sub(gauge_for(bp));
                self.shift_gauge(actor, target, gauge, gauge == 0);
            }
            Effect::ImmediateTurn => self.shift_gauge(actor, target, 0, true),
        }
    }

    pub(in crate::battle) fn attack_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u16,
        toughness: u16,
    ) {
        self.attack_hit_scaled(
            actor,
            target,
            element,
            u32::from(multiplier_bp),
            toughness,
            DamageScale::Attack,
        );
    }

    pub(in crate::battle) fn attack_hit_with_defense(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        [attack_bp, defense_bp]: [u16; 2],
        toughness: u16,
    ) {
        self.attack_hit_scaled(
            actor,
            target,
            element,
            u32::from(attack_bp),
            toughness,
            DamageScale::AttackAndDefense(defense_bp),
        );
    }

    pub(in crate::battle) fn memosprite_hit(
        &mut self,
        sprite: usize,
        target: usize,
        element: Element,
        multiplier_bp: u16,
        toughness: u16,
        origin: Action,
    ) {
        if !self.is_targetable(sprite) {
            return;
        }
        self.strike(
            sprite,
            target,
            DamageKind::Direct,
            Hit {
                element,
                multiplier_bp: u32::from(multiplier_bp),
                toughness,
                origin: Some(origin),
                scale: DamageScale::Attack,
            },
        );
    }

    pub(in crate::battle) fn memosprite_hp_hit(
        &mut self,
        sprite: usize,
        target: usize,
        element: Element,
        multiplier_bp: u32,
        toughness: u16,
        origin: Action,
    ) {
        if self.is_targetable(sprite) {
            self.strike(
                sprite,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp,
                    toughness,
                    origin: Some(origin),
                    scale: DamageScale::MaxHp,
                },
            );
        }
    }

    pub(in crate::battle) fn final_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u32,
        toughness: u16,
    ) {
        self.strike(
            actor,
            target,
            DamageKind::Direct,
            Hit {
                element,
                multiplier_bp,
                toughness,
                origin: Some(Action::Ultimate),
                scale: DamageScale::Attack,
            },
        );
    }

    pub(in crate::battle) fn memosprite_fixed_base_hit(
        &mut self,
        sprite: usize,
        target: usize,
        element: Element,
        base_bp: u64,
        toughness: u16,
    ) {
        self.strike(
            sprite,
            target,
            DamageKind::Direct,
            Hit {
                element,
                multiplier_bp: 0,
                toughness,
                origin: Some(Action::Skill),
                scale: DamageScale::FixedBase(base_bp),
            },
        );
    }

    pub(in crate::battle) fn attack_hit_with_elation(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: (u16, u16),
        toughness: u16,
    ) {
        self.attack_hit_scaled(
            actor,
            target,
            element,
            u32::from(multiplier_bp.0),
            toughness,
            DamageScale::AttackWithElation(multiplier_bp.1),
        );
    }

    pub(in crate::battle) fn attack_hit_with_break_effect(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u16,
        toughness: u16,
        break_scale: (u16, u16),
    ) {
        self.attack_hit_scaled(
            actor,
            target,
            element,
            u32::from(multiplier_bp),
            toughness,
            DamageScale::BreakScaledAttack {
                break_ratio_bp: break_scale.0,
                break_cap_bp: break_scale.1,
            },
        );
    }

    pub(in crate::battle) fn attack_hit_scaled(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u32,
        toughness: u16,
        scale: DamageScale,
    ) {
        let hp_before = self.units[target].hp;
        if hp_before == 0 {
            return;
        }
        let mechanics = self.action.zip(self.mechanics(actor));
        if let Some((action, mechanics)) = &mechanics {
            mechanics.before_attack_hit(self, actor, target, *action);
        }
        let critical = self.strike(
            actor,
            target,
            DamageKind::Direct,
            Hit {
                element,
                multiplier_bp,
                toughness,
                origin: self.action,
                scale,
            },
        );
        if let Some((action, mechanics)) = mechanics {
            if critical {
                mechanics.after_critical_hit(self, actor, target, action);
            }
            mechanics.after_attack_hit(self, actor, target, action, hp_before);
        }
    }

    pub(in crate::battle) fn adjacent_enemies(
        &self,
        target: usize,
    ) -> impl Iterator<Item = usize> + use<> {
        let enemies = self.enemies();
        [target.checked_sub(1), target.checked_add(1)]
            .map(|neighbor| {
                neighbor.filter(|&unit| enemies.contains(&unit) && self.units[unit].hp > 0)
            })
            .into_iter()
            .flatten()
    }

    pub(in crate::battle) fn attack_hit_with_max_hp(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multipliers_bp: (u16, u16),
        flat_base_bp: u64,
        toughness: u16,
    ) {
        let (attack_bp, max_hp_bp) = multipliers_bp;
        self.attack_hit_scaled(
            actor,
            target,
            element,
            u32::from(attack_bp),
            toughness,
            DamageScale::AttackAndMaxHp {
                max_hp_bp,
                flat_base_bp,
            },
        );
    }

    pub(in crate::battle) fn heal_unit(&mut self, actor: usize, target: usize, amount: u32) {
        self.heal_unit_with_overflow(actor, target, amount);
    }

    pub(in crate::battle) fn heal_unit_with_overflow(
        &mut self,
        actor: usize,
        target: usize,
        amount: u32,
    ) -> u32 {
        let mut amount = self.incoming_healing_amount(target, amount);
        if self.is_party_unit(target) && actor != target {
            let sam_heal_reduction_bp = self.active_sam_heal_reduction_bp();
            if sam_heal_reduction_bp > 0 {
                let keep_bp = 10_000_u32.saturating_sub(sam_heal_reduction_bp);
                amount = percentage_of(amount, keep_bp);
            }
        }
        let restored = self.restore_hp_unmodified(actor, target, amount);
        if restored > 0
            && let Some(rules) = self.mechanics(target)
        {
            rules.after_healing(self, target, restored);
        }
        if amount > 0 {
            self.equipment_on_heal(actor, target);
        }
        if amount > 0 && self.is_targetable(target) && self.is_party_unit(target) {
            if self.units[target].manta_virus_turns > 0
                && self.units[target].hp >= self.effective_max_hp(target)
            {
                self.units[target].manta_virus_pool = 0;
                self.units[target].manta_virus_turns = 0;
            }
            if self.units[target].pollux_slumber_active
                && self.units[target].hp >= percentage_of(self.effective_max_hp(target), 5_000)
            {
                self.units[target].pollux_slumber_active = false;
                self.emit(
                    EventKind::StatusExpired(StatusKind::Weaken),
                    Some(actor),
                    Some(target),
                );
            }
            self.notify_ally_sustain(actor, target);
            for owner in self.allies() {
                if self.is_targetable(owner)
                    && let Some(rules) = self.mechanics(owner)
                {
                    rules.on_party_healed(self, owner, target, amount);
                }
            }
        }
        amount
    }

    /// Effective incoming heal before capping to missing HP.
    pub(in crate::battle) fn incoming_healing_amount(&self, target: usize, amount: u32) -> u32 {
        let personal_bp = self
            .mechanics(target)
            .map_or(0, |rules| rules.incoming_healing_bonus_bp(self, target));
        let bonus_bp = if self.is_party_unit(target) {
            self.allies()
                .filter(|&owner| self.is_targetable(owner))
                .filter_map(|owner| self.mechanics(owner).map(|rules| (owner, rules)))
                .fold(personal_bp, |total, (owner, rules)| {
                    total.saturating_add(rules.ally_incoming_healing_bonus_bp(self, owner))
                })
        } else {
            personal_bp
        };
        amount.saturating_add(percentage_of(amount, bonus_bp))
    }

    /// Used when an effect sets current HP independently of incoming healing modifiers.
    pub(in crate::battle) fn restore_hp_unmodified(
        &mut self,
        actor: usize,
        target: usize,
        amount: u32,
    ) -> u32 {
        // A zero-HP target can be rescued, but a departed unit is off the field.
        if self.units[target].departed || !self.in_territory(target) {
            return 0;
        }
        let (hp, max_hp) = self.hp(target);
        let mut heal_cap = max_hp;
        if self.is_party_unit(target) && self.units[target].aquila_corruption > 0 {
            heal_cap = heal_cap
                .saturating_sub(self.units[target].aquila_corruption)
                .max(1);
        }
        if self.is_party_unit(target)
            && self.units[target].anti_creator_black_blood_hp_cap_reduction_bp > 0
        {
            let keep_bp = 10_000_u32
                .saturating_sub(self.units[target].anti_creator_black_blood_hp_cap_reduction_bp);
            heal_cap = heal_cap.min(percentage_of(max_hp, keep_bp).max(1));
        }
        let restored = amount.min(heal_cap.saturating_sub(hp));
        self.units[target].hp += restored;
        self.emit(
            EventKind::Heal { amount: restored },
            Some(actor),
            Some(target),
        );
        if restored > 0 && self.units[target].corrosion_rally_bp > 0 && max_hp > 0 {
            let current_hp_bp =
                u32::try_from(u64::from(self.units[target].hp) * 10_000 / u64::from(max_hp))
                    .unwrap_or(10_000);
            if current_hp_bp >= self.units[target].corrosion_rally_bp {
                self.units[target].corrosion_rally_bp = 0;
                self.units[target].corrosion_strongth_active = true;
                self.units[target].corrosion_strongth_triggered_in_attack = false;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(target),
                    Some(target),
                );
            }
        }
        restored
    }

    pub(in crate::battle) fn spend_hp(
        &mut self,
        actor: usize,
        amount: u32,
        minimum_remaining: u32,
    ) {
        self.spend_ally_hp(actor, actor, amount, minimum_remaining);
    }

    /// Consumes the target's HP directly and returns the actual loss.
    pub(in crate::battle) fn spend_ally_hp(
        &mut self,
        source: usize,
        target: usize,
        amount: u32,
        minimum_remaining: u32,
    ) -> u32 {
        if minimum_remaining == 1 {
            self.protect_from_fatal_hp_overflow(target, amount);
        }
        let hp = &mut self.units[target].hp;
        let amount = amount.min(hp.saturating_sub(minimum_remaining));
        *hp -= amount;
        if amount > 0 {
            self.emit(EventKind::HpSpent { amount }, Some(source), Some(target));
            if let Some(rules) = self.mechanics(target) {
                rules.after_hp_spent(self, target, amount);
            }
            self.record_team_hp_loss(target, amount, None);
            if self.is_party_unit(target) {
                self.on_pollux_ally_hp_loss(amount);
            }
            self.notify_ally_health_event(target, None);
            self.notify_ally_hp_loss(target);
        }
        amount
    }

    pub(in crate::battle) fn notify_ally_health_event(
        &mut self,
        target: usize,
        attack_index: Option<u32>,
    ) {
        if !self.allies().contains(&target) {
            return;
        }
        for owner in self.allies() {
            if self.is_targetable(owner)
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.on_ally_health_event(self, owner, target, attack_index);
            }
        }
    }

    pub(in crate::battle) fn record_team_hp_loss(
        &mut self,
        target: usize,
        amount: u32,
        received_attack: Option<u32>,
    ) {
        if !self.is_party_unit(target) || amount == 0 {
            return;
        }
        for owner in self.allies() {
            // Record a lethal loss before rescue or removal of its owner.
            if (owner == target || self.units[owner].hp > 0)
                && let Some(mechanics) = self.mechanics(owner)
            {
                if self.allies().contains(&target) {
                    mechanics.record_team_hp_loss(self, owner, amount);
                }
                mechanics.on_party_hp_lost(self, owner, target, amount, received_attack);
            }
        }
    }

    pub(in crate::battle) fn protect_from_fatal_hp_overflow(
        &mut self,
        target: usize,
        incoming: u32,
    ) -> bool {
        let hp = self.units[target].hp;
        if hp == 0 || incoming < hp || !self.is_party_unit(target) || !self.can_enemy_target(target)
        {
            return false;
        }
        let overflow = incoming - (hp - 1);
        self.allies().any(|owner| {
            self.is_targetable(owner)
                && self.mechanics(owner).is_some_and(|mechanics| {
                    mechanics.absorb_fatal_hp_overflow(self, owner, target, overflow)
                })
        })
    }

    pub(in crate::battle) fn notify_ally_hp_loss(&mut self, target: usize) {
        if target >= self.plan.ally_count || self.units[target].hp == 0 {
            return;
        }
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.after_ally_hp_loss(self, owner, target);
            }
        }
    }

    fn apply_multi_hit_effect(&mut self, actor: usize, target: usize, effect: Effect) {
        match effect {
            Effect::RandomHits {
                element,
                multiplier_bp,
                toughness,
                count,
            } => {
                let count = self.mechanics(actor).map_or(count, |mechanics| {
                    mechanics.random_hit_count(self, actor, count)
                });
                for _ in 0..count {
                    let Some(selected) = self.random_living_enemy() else {
                        break;
                    };
                    self.attack_hit(actor, selected, element, multiplier_bp, toughness);
                }
            }
            Effect::RepeatingSingleHits {
                element,
                multiplier_bp,
                toughness,
                initial_hits,
                extra_hits,
                extra_chance_bp,
            } => {
                for hit in 0..initial_hits + extra_hits {
                    if !self.is_targetable(target)
                        || (hit >= initial_hits && !self.roll_fixed(extra_chance_bp))
                    {
                        break;
                    }
                    self.attack_hit(actor, target, element, multiplier_bp, toughness);
                }
            }
            _ => {}
        }
    }
}
