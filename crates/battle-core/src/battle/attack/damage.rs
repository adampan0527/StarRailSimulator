//! Damage resolution, dummy credit attribution, true damage, and incoming mitigation.

use crate::Action;
use crate::DamageKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::DummyDamage;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::periodic::DotEvent;
use crate::battle::resolve::DamageCritical;
use crate::battle::resolve::DamageEvent;
use crate::battle::resolve::DamageRecipient;
use crate::battle::resolve::DamageTargetAura;
use crate::battle::resolve::DamageView;
use crate::battle::resolve::combine_damage_factors;
use crate::battle::support::OffenseBuffs;
use crate::battle::support::OffenseContext;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn resolve_damage(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        event: DamageEvent,
        calculate: impl Fn(DamageView) -> u32,
    ) -> bool {
        let DamageEvent {
            kind,
            critical,
            origin,
            assisted_by,
            from_break,
            ..
        } = event;
        let assisted_by = assisted_by.or_else(|| self.copied_skill_provider(actor));
        let crit_rate_bp = match critical {
            DamageCritical::Chance(rate) => Some(rate),
            DamageCritical::Never | DamageCritical::Guaranteed => None,
        };
        let offense =
            self.build_damage_offense_context(actor, target, element, &event, assisted_by);
        let distribution = self.damage_distribution(actor, target);
        let recipient = |unit, share_bp| DamageRecipient {
            unit,
            share_bp,
            reduction_bp: self.incoming_reduction_bp(actor, unit, kind),
        };
        let main_recipient = recipient(target, distribution.map_or(10_000, |(_, bp)| 10_000 - bp));
        let distributed_recipient = distribution.map(|(unit, bp)| recipient(unit, bp));
        let applied_buffs = self.offense_buffs(offense, |_| true);
        let (break_effect, crit_roll) =
            self.roll_damage_critical(actor, crit_rate_bp, applied_buffs);
        let damage_with =
            |recipient: DamageRecipient, bonus: OffenseBuffs, allow: &dyn Fn(usize) -> bool| {
                self.evaluate_recipient_damage(
                    actor,
                    element,
                    &event,
                    recipient,
                    bonus,
                    crit_rate_bp,
                    crit_roll,
                    break_effect,
                    allow,
                    &calculate,
                )
            };
        let ultimate = (kind == DamageKind::Direct && origin.is_some_and(Action::is_ultimate))
            .then(|| self.mechanics(actor))
            .flatten();
        let (mut amount, critical) = damage_with(main_recipient, applied_buffs, &|_| true);
        let distributed_damage = distributed_recipient.map(|recipient| {
            let (amount, _) = damage_with(recipient, applied_buffs, &|_| true);
            (recipient.unit, amount)
        });
        if matches!(self.plan.units[target].kit, Kit::Dummy { .. }) {
            let assists =
                self.collect_dummy_damage_assists(actor, target, element, &event, offense);
            let mut credits = Vec::new();
            if !assists.is_empty() {
                let damage_by = |allow: &dyn Fn(usize) -> bool| {
                    damage_with(main_recipient, self.offense_buffs(offense, allow), allow).0
                };
                let mut damage = damage_by(&|source| !assists.contains(&source));
                for &owner in &assists {
                    let adjusted =
                        damage_by(&|source| source <= owner || !assists.contains(&source));
                    if adjusted > damage {
                        credits.push((owner, adjusted - damage));
                    }
                    damage = adjusted;
                }
            }
            self.record_dummy_damage_entry(
                actor,
                target,
                kind,
                origin,
                assisted_by,
                amount,
                critical,
                credits,
            );
        } else {
            amount = self.apply_manta_virus_damage_transfer(actor, target, kind, amount);
            if let Some(rules) = ultimate {
                rules.capture_ultimate_damage(self, actor, target, amount, &[]);
            }
            self.deal_damage(actor, target, kind, amount, critical);
            if let Some((recipient, amount)) = distributed_damage {
                self.deal_damage(actor, recipient, kind, amount, critical);
            }
        }
        self.finish_resolved_damage_hooks(
            actor, target, element, kind, origin, from_break, amount, offense,
        );
        critical
    }

    fn build_damage_offense_context(
        &self,
        actor: usize,
        target: usize,
        element: Element,
        event: &DamageEvent,
        assisted_by: Option<usize>,
    ) -> OffenseContext {
        let DamageEvent {
            kind,
            origin,
            from_break,
            ..
        } = *event;
        OffenseContext {
            actor,
            max_hp_source: self.max_hp_damage_source(actor),
            enemy: self.enemies().contains(&target).then_some(target),
            element,
            kind,
            break_damage: from_break || kind.is_break(),
            follow_up: self.is_follow_up_damage(actor, origin, kind),
            ultimate: self.is_ultimate_damage(actor, event),
            direct_skill: kind == DamageKind::Direct
                && matches!(origin, Some(Action::Skill | Action::EnhancedSkill)),
            summon: self.memosprite_owner(actor).is_some()
                || self
                    .mechanics(actor)
                    .is_some_and(|rules| rules.damage_comes_from_summon(self, actor, origin, kind))
                || assisted_by.is_some_and(|provider| {
                    kind == DamageKind::Additional
                        && self.mechanics(provider).is_some_and(|rules| {
                            rules.assisted_damage_comes_from_summon(self, provider)
                        })
                }),
        }
    }

    fn roll_damage_critical(
        &mut self,
        actor: usize,
        crit_rate_bp: Option<u32>,
        applied_buffs: OffenseBuffs,
    ) -> (u32, Option<u64>) {
        let actor_mechanics = self.mechanics(actor);
        let derived_critical = crit_rate_bp.and(actor_mechanics.as_ref());
        let crit_rate_from_defense = derived_critical.as_ref().map_or(0, |rules| {
            rules.crit_rate_from_defense_bp(self.defense_with_buff(actor, applied_buffs.defense_bp))
        });
        let break_effect = self.plan.units[actor].stats.break_effect_bp.saturating_add(
            derived_critical
                .as_ref()
                .map_or(0, |rules| rules.break_effect_bonus_bp(self, actor)),
        );
        let break_crit_rate = derived_critical.as_ref().map_or(0, |rules| {
            rules
                .crit_from_break_effect_bp(
                    break_effect.saturating_add(applied_buffs.break_effect_bp),
                )
                .0
        });
        // Compare the same roll with each counterfactual crit rate during attribution.
        let crit_roll = crit_rate_bp
            .filter(|rate| {
                rate.saturating_add(applied_buffs.crit_rate_bp)
                    .saturating_add(break_crit_rate)
                    .saturating_add(crit_rate_from_defense)
                    > 0
            })
            .map(|_| self.rng.below(10_000));
        (break_effect, crit_roll)
    }

    #[allow(clippy::too_many_arguments)]
    fn evaluate_recipient_damage(
        &self,
        actor: usize,
        element: Element,
        event: &DamageEvent,
        recipient: DamageRecipient,
        mut bonus: OffenseBuffs,
        crit_rate_bp: Option<u32>,
        crit_roll: Option<u64>,
        break_effect: u32,
        allow: &dyn Fn(usize) -> bool,
        calculate: &impl Fn(DamageView) -> u32,
    ) -> (u32, bool) {
        let actor_mechanics = self.mechanics(actor);
        let derived_critical = crit_rate_bp.and(actor_mechanics.as_ref());
        let mut defender = self.damage_target(actor, recipient.unit, element, event, allow);
        defender.damage_share_bp = recipient.share_bp;
        defender.damage_reduction_bp = recipient.reduction_bp;
        defender.break_damage_bonus_bp = bonus.break_damage_bonus_bp;
        defender.defense_down_bp = defender
            .defense_down_bp
            .saturating_add(bonus.defense_ignore_bp);
        defender.resistance_down_bp = defender
            .resistance_down_bp
            .saturating_add(bonus.resistance_penetration_bp);
        defender.outgoing_damage_factor_bp = combine_damage_factors(
            defender.outgoing_damage_factor_bp,
            10_000 + bonus.skill_damage_factor_bonus_bp,
        );
        let defense = self.defense_with_buff(actor, bonus.defense_bp);
        let (break_crit_rate, break_crit_damage) = derived_critical.map_or((0, 0), |rules| {
            rules.crit_from_break_effect_bp(break_effect.saturating_add(bonus.break_effect_bp))
        });
        let crit_from_def =
            derived_critical.map_or(0, |rules| rules.crit_rate_from_defense_bp(defense));
        let total_crit_rate = crit_rate_bp
            .unwrap_or_default()
            .saturating_add(bonus.crit_rate_bp)
            .saturating_add(break_crit_rate)
            .saturating_add(crit_from_def);
        let crit_blocked_by_rapid_evolution = self.enemies().contains(&recipient.unit)
            && self.units[recipient.unit].enemy_state.rapid_evolution
            && self.is_party_unit(actor)
            && self.units[actor].sam_predator_break_bp == 0;
        let rolled_critical = !crit_blocked_by_rapid_evolution
            && crit_roll.is_some_and(|roll| roll < u64::from(total_crit_rate));
        let critical = !crit_blocked_by_rapid_evolution
            && (matches!(event.critical, DamageCritical::Guaranteed) || rolled_critical);
        bonus.crit_damage_bp = bonus.crit_damage_bp.saturating_add(break_crit_damage);
        if rolled_critical && let Some(rules) = &actor_mechanics {
            bonus.crit_damage_bp = bonus
                .crit_damage_bp
                .saturating_add(rules.crit_rate_overflow_damage_bp(self, actor, total_crit_rate));
        }
        if rolled_critical && bonus.crit_overflow_ratio_bp > 0 {
            let overflow = total_crit_rate.saturating_sub(10_000);
            bonus.crit_damage_bp = bonus
                .crit_damage_bp
                .saturating_add(percentage_of(overflow, bonus.crit_overflow_ratio_bp));
        }
        let attack = self.attack_with_buffs(actor, bonus);
        if let Some(rules) = &actor_mechanics {
            bonus.break_effect_bp = bonus
                .break_effect_bp
                .saturating_add(rules.break_effect_from_attack_bp(self, actor, Some(attack)));
        }
        let amount = calculate(DamageView {
            target: defender,
            bonus,
            attack,
            defense,
            critical,
        });
        (amount, critical)
    }

    #[allow(clippy::too_many_arguments)]
    fn record_dummy_damage_entry(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        origin: Option<Action>,
        assisted_by: Option<usize>,
        amount: u32,
        critical: bool,
        mut credits: Vec<(usize, u32)>,
    ) {
        if let Some(owner) =
            assisted_by.filter(|&owner| owner != actor && owner < self.plan.ally_count)
        {
            let remainder = amount - credits.iter().map(|&(_, value)| value).sum::<u32>();
            if let Some((_, value)) = credits.iter_mut().find(|entry| entry.0 == owner) {
                *value += remainder;
            } else if remainder > 0 {
                credits.push((owner, remainder));
            }
        }
        if kind == DamageKind::Direct
            && origin.is_some_and(Action::is_ultimate)
            && let Some(rules) = self.mechanics(actor)
        {
            rules.capture_ultimate_damage(self, actor, target, amount, &credits);
        }
        self.record_aha_damage(actor, target, kind, amount);
        self.notify_ally_damage(actor, target, kind, amount);
        self.dummy_damage.push(DummyDamage {
            av_micros: self.av_micros,
            actor,
            target,
            kind,
            critical,
            amount,
            assists: credits,
            action: origin.unwrap_or(Action::Basic),
        });
    }

    fn collect_dummy_damage_assists(
        &self,
        actor: usize,
        target: usize,
        element: Element,
        event: &DamageEvent,
        offense: OffenseContext,
    ) -> std::collections::BTreeSet<usize> {
        let kind = event.kind;
        let state = &self.units[target];
        let assists: std::collections::BTreeSet<_> = state
            .debuffs
            .iter()
            .filter(|status| {
                status.kind.reduces_defense()
                    || matches!(
                        status.kind,
                        DebuffKind::SeamStitch
                            | DebuffKind::Vulnerability
                            | DebuffKind::WoesWhisper
                            | DebuffKind::Weightless { .. }
                            | DebuffKind::RestrictedWeakness
                    )
                    || self.epiphany_applies(status.kind, target)
                    || status.kind.reduces_resistance_to(element)
                    || (status.kind == DebuffKind::UltimateVulnerability
                        && self.is_ultimate_damage(actor, event))
                    || (status.kind == DebuffKind::DotVulnerability
                        && kind == DamageKind::DamageOverTime)
                    || (status.kind.is_break_vulnerability() && kind.is_break())
            })
            .map(|status| status.source)
            .chain(state.statuses[StatusKind::Vulnerability.index()].map(|status| status.source))
            .chain(self.allies().filter(|&owner| {
                self.offense_buffs_from(owner, offense) != OffenseBuffs::default()
                    || self.ally_damage_factor_from(owner, actor, event) != 10_000
                    || self.target_auras_from(owner, actor, target, element, event)
                        != DamageTargetAura::default()
            }))
            .filter(|&source| {
                source != self.memosprite_owner(actor).unwrap_or(actor)
                    && source < self.plan.ally_count
            })
            .collect();
        assists
    }

    fn apply_manta_virus_damage_transfer(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        mut amount: u32,
    ) -> u32 {
        if kind != DamageKind::DamageOverTime && kind != DamageKind::TrueDamage {
            if let Some((transfer_bp, virus_turns, virus_trigger_bp)) =
                self.active_manta_virus_transfer
                && self.is_party_unit(target)
                && amount > 0
            {
                let transferred = percentage_of(amount, transfer_bp);
                if transferred > 0 {
                    amount = amount.saturating_sub(transferred);
                    let state = &mut self.units[target];
                    state.manta_virus_pool = state.manta_virus_pool.saturating_add(transferred);
                    state.manta_virus_turns = virus_turns;
                    state.manta_virus_trigger_bp = virus_trigger_bp;
                    state.manta_virus_source = actor;
                }
            } else if self.manta_passive_up_transfer_bp > 0
                && self.enemies().contains(&target)
                && amount > 0
                && matches!(
                    &self.plan.units[target].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(
                            kit.passive,
                            EnemyPassiveKind::LadyOfCrashingWaves { .. }
                                | EnemyPassiveKind::WaveBerthAndDeathrattleAll { .. }
                                | EnemyPassiveKind::WaveBerthAndDeathrattleAdjacent { .. }
                        )
                )
            {
                let transferred = percentage_of(amount, self.manta_passive_up_transfer_bp);
                if transferred > 0 {
                    amount = amount.saturating_sub(transferred);
                    let state = &mut self.units[target];
                    state.manta_virus_pool = state.manta_virus_pool.saturating_add(transferred);
                    state.manta_virus_turns = self.manta_passive_up_virus_turns;
                    state.manta_virus_trigger_bp = self.manta_passive_up_virus_trigger_bp;
                    state.manta_virus_source = actor;
                }
            }
        }
        amount
    }

    #[allow(clippy::too_many_arguments)]
    fn finish_resolved_damage_hooks(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        kind: DamageKind,
        origin: Option<Action>,
        from_break: bool,
        amount: u32,
        offense: OffenseContext,
    ) {
        if offense.enemy.is_some()
            && self.is_party_unit(actor)
            && matches!(
                kind,
                DamageKind::Direct
                    | DamageKind::FollowUp
                    | DamageKind::Additional
                    | DamageKind::Elation
                    | DamageKind::WeaknessBreak
                    | DamageKind::SuperBreak
            )
            && let Some(total) = &mut self.attack_damage
        {
            *total = total.saturating_add(u64::from(amount));
        }
        if amount > 0
            && kind != DamageKind::TrueDamage
            && offense.enemy.is_some()
            && self.is_party_unit(actor)
        {
            let damage_owner = self.memosprite_owner(actor).unwrap_or(actor);
            for owner in self.allies() {
                let bp = self.mechanics(owner).map_or(0, |rules| {
                    rules.memosprite_true_damage_bp(self, owner, actor)
                });
                let extra = percentage_of(amount, bp);
                if extra > 0 {
                    let assists = if damage_owner == owner {
                        Vec::new()
                    } else {
                        vec![(owner, extra)]
                    };
                    self.true_damage(
                        actor,
                        target,
                        origin.unwrap_or(Action::Basic),
                        extra,
                        assists,
                    );
                }
            }
        }
        if amount > 0 && offense.enemy.is_some() && self.is_party_unit(actor) {
            self.equipment_on_hit_dealt(actor, target, element, kind, origin);
        }
        if amount > 0 && kind == DamageKind::DamageOverTime && offense.enemy.is_some() {
            if let Some(origin) = origin {
                let dot = DotEvent {
                    source: actor,
                    target,
                    element,
                    from_break,
                    origin,
                    timing: self.dot_timing,
                    is_echo: self.resolving_dot_echoes,
                };
                for owner in self.allies() {
                    if self.units[owner].hp > 0
                        && let Some(mechanics) = self.mechanics(owner)
                    {
                        mechanics.on_enemy_dot_damage(self, owner, dot);
                    }
                }
            }
            self.on_enemy_dot_hit(target);
        }
    }

    pub(in crate::battle) fn true_damage(
        &mut self,
        actor: usize,
        target: usize,
        origin: Action,
        amount: u32,
        mut assists: Vec<(usize, u32)>,
    ) {
        if matches!(self.plan.units[target].kit, Kit::Dummy { .. }) {
            if let Some(owner) = self.copied_skill_provider(actor) {
                let remainder =
                    amount.saturating_sub(assists.iter().map(|&(_, amount)| amount).sum());
                if let Some((_, credited)) = assists.iter_mut().find(|entry| entry.0 == owner) {
                    *credited += remainder;
                } else if remainder > 0 {
                    assists.push((owner, remainder));
                }
            }
            self.dummy_damage.push(DummyDamage {
                av_micros: self.av_micros,
                actor,
                target,
                kind: DamageKind::TrueDamage,
                critical: false,
                amount,
                assists,
                action: origin,
            });
        } else if self.is_targetable(target) {
            let hp_before = self.units[target].hp;
            self.deal_damage(actor, target, DamageKind::TrueDamage, amount, false);
            self.record_half_hp_crossing(target, hp_before);
        }
    }

    pub(in crate::battle) fn notify_ally_damage(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        amount: u32,
    ) {
        if !self.tracks_ally_damage
            || amount == 0
            || kind == DamageKind::TrueDamage
            || !self.enemies().contains(&target)
            || !self.is_party_unit(actor)
        {
            return;
        }
        for owner in self.allies() {
            if self.is_targetable(owner)
                && let Some(mechanics) = self.mechanics(owner)
                && mechanics.tracks_ally_damage()
            {
                // Observe the hit before a defeat can move an enemy mark.
                mechanics.on_ally_damage(self, owner, actor, target, kind, amount);
            }
        }
    }

    pub(in crate::battle) fn incoming_reduction_bp(
        &self,
        actor: usize,
        target: usize,
        kind: DamageKind,
    ) -> u32 {
        let personal_bp = self.mechanics(target).map_or(0, |mechanics| {
            mechanics.incoming_damage_reduction_bp(self, target, actor, kind)
        });
        let invigoration_bp = self.invigoration_damage_reduction_bp(target);
        let mut remaining_bp =
            10_000_u32.saturating_sub(personal_bp) * (10_000 - invigoration_bp) / 10_000;
        remaining_bp = remaining_bp
            * 10_000_u32.saturating_sub(self.support_damage_reduction_bp(target))
            / 10_000;
        let enemy_dr = self.units[target].enemy_state.damage_reduction_bp;
        if enemy_dr > 0 {
            remaining_bp = remaining_bp * 10_000_u32.saturating_sub(enemy_dr) / 10_000;
        }
        let beacon_dr = self.units[target].enemy_state.beacon_enhanced_dr_bp;
        if beacon_dr > 0 {
            remaining_bp = remaining_bp * 10_000_u32.saturating_sub(beacon_dr) / 10_000;
        }
        let tenacity_dr = self.as_tenacity_reduction_bp(target);
        if tenacity_dr > 0 {
            remaining_bp = remaining_bp * 10_000_u32.saturating_sub(tenacity_dr) / 10_000;
        }
        if matches!(kind, DamageKind::Direct | DamageKind::FollowUp) {
            let enemy_direct_red = self.units[target].enemy_state.incoming_direct_reduction_bp;
            if enemy_direct_red > 0 {
                remaining_bp = remaining_bp * 10_000_u32.saturating_sub(enemy_direct_red) / 10_000;
            }
        }
        // 4033020 黑潮斗将 Duel (DeadLock): 50% DR from outsiders on both Claymore and Dueled ally
        if let Some(duelist) = self.units[target].enemy_state.deadlock_target {
            let actual_actor = self.memosprite_owner(actor).unwrap_or(actor);
            let dr_bp = self.units[target].enemy_state.deadlock_dr_bp;
            if actual_actor != duelist && dr_bp > 0 {
                remaining_bp = remaining_bp * 10_000_u32.saturating_sub(dr_bp) / 10_000;
            }
        }
        // 4014030 玻吕刻斯 【沉沦于长眠】: target enemies take 50% less DMG from slumbering allies.
        if self.enemies().contains(&target) {
            let actual_actor = self.memosprite_owner(actor).unwrap_or(actor);
            if self.units[actual_actor].pollux_slumber_active {
                remaining_bp = remaining_bp * 5_000 / 10_000;
            }
            let as_immortal_outrage_dr = self.as_immortal_outrage_dr_bp(actual_actor, target);
            if as_immortal_outrage_dr > 0 {
                remaining_bp =
                    remaining_bp * 10_000_u32.saturating_sub(as_immortal_outrage_dr) / 10_000;
            }
        }
        if let Some(claymore) = self.units[target].deadlock_owner
            && actor != claymore
            && self.units[claymore].hp > 0
        {
            let dr_bp = self.units[claymore].enemy_state.deadlock_dr_bp;
            if dr_bp > 0 {
                remaining_bp = remaining_bp * 10_000_u32.saturating_sub(dr_bp) / 10_000;
            }
        }
        let enemy_source = self.enemies().contains(&actor);
        let ally_target = self.is_party_unit(target);
        if !enemy_source && !ally_target {
            return 10_000 - remaining_bp;
        }
        if enemy_source {
            for status in &self.units[actor].debuffs {
                if status.kind == DebuffKind::Weaken {
                    remaining_bp = remaining_bp * 10_000_u32.saturating_sub(status.bp) / 10_000;
                }
            }
        }
        for owner in self.allies().filter(|&owner| self.units[owner].hp > 0) {
            if let Some(mechanics) = self.mechanics(owner) {
                if enemy_source {
                    let bp = mechanics.enemy_damage_reduction_bp(self, owner);
                    remaining_bp = remaining_bp * 10_000_u32.saturating_sub(bp) / 10_000;
                }
                if ally_target {
                    let bp = mechanics.ally_damage_reduction_bp_for_target(self, owner, target);
                    remaining_bp = remaining_bp * 10_000_u32.saturating_sub(bp) / 10_000;
                }
            }
        }
        10_000 - remaining_bp
    }

    pub(in crate::battle) fn damage_distribution(
        &self,
        actor: usize,
        target: usize,
    ) -> Option<(usize, u16)> {
        if !self.enemies().contains(&actor) || !self.is_party_unit(target) {
            return None;
        }
        self.allies()
            .filter(|&owner| owner != target && self.is_targetable(owner))
            .find_map(|owner| {
                let bp = self.mechanics(owner)?.damage_distribution_bp(self, owner);
                (bp > 0).then_some((owner, bp.min(10_000)))
            })
    }
}
