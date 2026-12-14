//! Damage target calculation and direct/secondary/elation/periodic hit helpers.

use crate::Action;
use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::combat_status::DebuffKind;
use crate::battle::periodic::DotScale;
use crate::battle::resolve::CounterAttack;
use crate::battle::resolve::DamageCritical;
use crate::battle::resolve::DamageEvent;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::DamageTargetAura;
use crate::battle::resolve::ElationHit;
use crate::battle::resolve::Hit;
use crate::battle::resolve::PeriodicHit;
use crate::battle::resolve::combine_damage_factors;
use crate::damage;
use crate::damage::DamageTarget;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn target_auras_from(
        &self,
        owner: usize,
        actor: usize,
        target: usize,
        element: Element,
        event: &DamageEvent,
    ) -> DamageTargetAura {
        if self.units[owner].hp == 0 || !self.enemies().contains(&target) {
            return DamageTargetAura::default();
        }
        self.mechanics(owner)
            .map_or(DamageTargetAura::default(), |mechanics| {
                let mut aura = mechanics.damage_target_aura(self, owner, actor);
                aura.vulnerability_bp = aura
                    .vulnerability_bp
                    .saturating_add(mechanics.target_vulnerability_bp(self, owner, target));
                if self.is_ultimate_damage(actor, event) {
                    aura.vulnerability_bp = aura
                        .vulnerability_bp
                        .saturating_add(mechanics.ultimate_vulnerability_bp(self, owner, target));
                }
                if self.is_follow_up_damage(actor, event.origin, event.kind) {
                    aura.vulnerability_bp = aura
                        .vulnerability_bp
                        .saturating_add(mechanics.follow_up_vulnerability_bp(self, owner, target));
                }
                aura.resistance_down_bp = aura
                    .resistance_down_bp
                    .saturating_add(mechanics.all_resistance_down_bp(self, owner, target))
                    .saturating_add(
                        mechanics.elemental_resistance_down_bp(self, owner, target, element),
                    );
                aura.defense_down_bp = aura
                    .defense_down_bp
                    .saturating_add(mechanics.target_defense_down_bp(self, owner, target));
                aura
            })
    }

    pub(in crate::battle) fn ally_damage_factor_from(
        &self,
        owner: usize,
        actor: usize,
        event: &DamageEvent,
    ) -> u32 {
        let is_dot = event.kind == DamageKind::DamageOverTime && self.is_party_unit(actor);
        let is_memosprite = self.memosprite_owner(actor).is_some();
        let is_ultimate = event.kind == DamageKind::Direct && self.is_ultimate_damage(actor, event);
        if !is_dot && !is_memosprite && !is_ultimate {
            return 10_000;
        }
        let Some(rules) = self.mechanics(owner) else {
            return 10_000;
        };
        let dot_factor = if is_dot {
            rules.ally_dot_damage_factor_bp(self, owner)
        } else {
            10_000
        };
        let sprite_factor = if is_memosprite {
            rules.ally_memosprite_damage_factor_bp(self, owner)
        } else {
            10_000
        };
        let ultimate_factor = if is_ultimate {
            rules.ally_ultimate_damage_factor_bp(self, actor)
        } else {
            10_000
        };
        combine_damage_factors(
            combine_damage_factors(dot_factor, sprite_factor),
            ultimate_factor,
        )
    }

    pub(in crate::battle) fn damage_target(
        &self,
        actor: usize,
        target: usize,
        element: Element,
        event: &DamageEvent,
        allow_source: impl Fn(usize) -> bool,
    ) -> DamageTarget {
        let plan = &self.plan.units[target];
        let state = &self.units[target];
        let vulnerability =
            self.damage_target_vulnerability_bp(actor, target, event, &allow_source);
        let (
            defense_down,
            resistance_down,
            field_vulnerability,
            field_defense_down,
            field_resistance_down,
            restricted_resistance_down,
            weightless_defense_down,
            weightless_resistance_down,
            deep_freeze_ice_res_down,
        ) = self.damage_target_def_and_res_down(actor, target, element, event, &allow_source);
        let vulnerability = vulnerability.saturating_add(field_vulnerability);
        let (personal_penetration, personal_defense_ignore, outgoing_damage_factor_bp) =
            self.mechanics(actor).map_or((0, 0, 10_000), |mechanics| {
                let (ultimate_penetration, ultimate_defense_ignore) =
                    if self.is_ultimate_damage(actor, event) {
                        (
                            mechanics.ultimate_resistance_penetration_bp(),
                            mechanics.ultimate_defense_ignore_bp(),
                        )
                    } else {
                        (0, 0)
                    };
                (
                    mechanics
                        .resistance_penetration_bp(self, actor, element)
                        .saturating_add(ultimate_penetration),
                    mechanics
                        .defense_ignore_bp(self, actor, target)
                        .saturating_add(ultimate_defense_ignore),
                    mechanics.outgoing_damage_factor_bp(),
                )
            });
        let sprite_penetration = self.memosprite_owner(actor).map_or(0, |owner| {
            self.mechanics(owner).map_or(0, |rules| {
                rules.memosprite_resistance_penetration_bp(self, owner, element)
            })
        });
        let personal_penetration = personal_penetration.saturating_add(sprite_penetration);
        let mut outgoing_damage_factor_bp = if event.kind == DamageKind::DamageOverTime
            || self.memosprite_owner(actor).is_some()
            || (event.kind == DamageKind::Direct && self.is_ultimate_damage(actor, event))
        {
            self.allies().filter(|&owner| allow_source(owner)).fold(
                outgoing_damage_factor_bp,
                |factor, owner| {
                    let support = self.ally_damage_factor_from(owner, actor, event);
                    combine_damage_factors(factor, support)
                },
            )
        } else {
            outgoing_damage_factor_bp
        };
        if !self.enemies().contains(&actor) {
            for status in &self.units[actor].debuffs {
                if matches!(status.kind, DebuffKind::Weaken | DebuffKind::BeastVenom) {
                    outgoing_damage_factor_bp = combine_damage_factors(
                        outgoing_damage_factor_bp,
                        10_000_u32.saturating_sub(status.bp),
                    );
                }
            }
        }
        let mut stats = plan.stats;
        stats.hp = self.effective_max_hp(target);
        stats.defense = self.defense(target);
        let res_delta = i32::from(state.enemy_state.all_res_bonus_bp)
            + i32::from(state.enemy_state.dynamic_res_delta_bp[element.index()])
            + i32::from(state.enemy_state.temp_element_res_delta_bp[element.index()]);
        if res_delta != 0 {
            let adjusted = i32::from(stats.resist_bp[element.index()]).saturating_add(res_delta);
            stats.resist_bp[element.index()] =
                adjusted.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        }
        DamageTarget {
            stats,
            damage_reduction_bp: 0,
            break_damage_bonus_bp: 0,
            damage_share_bp: 10_000,
            outgoing_damage_factor_bp,
            vulnerability_bp: vulnerability,
            defense_down_bp: defense_down
                .saturating_add(weightless_defense_down)
                .saturating_add(field_defense_down)
                .saturating_add(personal_defense_ignore)
                .saturating_add(u32::from(event.defense_ignore_bp)),
            resistance_down_bp: resistance_down
                .saturating_add(restricted_resistance_down)
                .saturating_add(weightless_resistance_down)
                .saturating_add(deep_freeze_ice_res_down)
                .saturating_add(field_resistance_down)
                .saturating_add(personal_penetration)
                .saturating_add(if element == Element::Wind {
                    self.units[actor].active_penetration_bp
                } else {
                    0
                }),
            toughness: state.toughness,
            max_toughness: plan.kit.max_toughness(),
        }
    }

    #[allow(clippy::type_complexity)]
    fn damage_target_def_and_res_down(
        &self,
        actor: usize,
        target: usize,
        element: Element,
        event: &DamageEvent,
        allow_source: &dyn Fn(usize) -> bool,
    ) -> (u32, u32, u32, u32, u32, u32, u32, u32, u32) {
        let plan = &self.plan.units[target];
        let state = &self.units[target];
        let sum_matching = |matches_kind: &dyn Fn(DebuffKind) -> bool| {
            state
                .debuffs
                .iter()
                .filter(|status| matches_kind(status.kind) && allow_source(status.source))
                .map(|status| status.bp)
                .fold(0_u32, u32::saturating_add)
        };
        let defense_down = sum_matching(&DebuffKind::reduces_defense);
        let resistance_down = sum_matching(&|kind| kind.reduces_resistance_to(element));
        let mut field_vulnerability = 0_u32;
        let mut field_defense_down = 0_u32;
        let mut field_resistance_down = 0_u32;
        for owner in self.allies().filter(|&owner| allow_source(owner)) {
            let aura = self.target_auras_from(owner, actor, target, element, event);
            field_vulnerability = field_vulnerability.saturating_add(aura.vulnerability_bp);
            field_defense_down = field_defense_down.saturating_add(aura.defense_down_bp);
            field_resistance_down = field_resistance_down.saturating_add(aura.resistance_down_bp);
        }
        let restricted_resistance_down = state
            .debuffs
            .iter()
            .find(|status| {
                status.kind == DebuffKind::RestrictedWeakness && allow_source(status.source)
            })
            .map_or(0, |status| {
                let base_resistance =
                    u32::try_from(plan.stats.resist_bp[element.index()].max(0)).unwrap_or(0);
                if base_resistance == 0 {
                    status.bp
                } else {
                    base_resistance
                }
            });
        let mut weightless_defense_down = 0_u32;
        let mut weightless_resistance_down = 0_u32;
        let mut deep_freeze_ice_res_down = 0_u32;
        for status in state
            .debuffs
            .iter()
            .filter(|status| allow_source(status.source))
        {
            if let DebuffKind::Weightless {
                defense_down_bp,
                resistance_down_bp,
            } = status.kind
            {
                weightless_defense_down =
                    weightless_defense_down.saturating_add(u32::from(defense_down_bp));
                weightless_resistance_down =
                    weightless_resistance_down.saturating_add(u32::from(resistance_down_bp));
            }
            if element == Element::Ice
                && let DebuffKind::DeepFreeze {
                    stacks,
                    ice_res_down_per_stack_bp,
                    ..
                } = status.kind
            {
                deep_freeze_ice_res_down = deep_freeze_ice_res_down
                    .saturating_add(u32::from(stacks) * u32::from(ice_res_down_per_stack_bp));
            }
        }
        (
            defense_down,
            resistance_down,
            field_vulnerability,
            field_defense_down,
            field_resistance_down,
            restricted_resistance_down,
            weightless_defense_down,
            weightless_resistance_down,
            deep_freeze_ice_res_down,
        )
    }

    fn damage_target_vulnerability_bp(
        &self,
        actor: usize,
        target: usize,
        event: &DamageEvent,
        allow_source: &dyn Fn(usize) -> bool,
    ) -> u32 {
        let state = &self.units[target];
        let sum_matching = |matches_kind: &dyn Fn(DebuffKind) -> bool| {
            state
                .debuffs
                .iter()
                .filter(|status| matches_kind(status.kind) && allow_source(status.source))
                .map(|status| status.bp)
                .fold(0_u32, u32::saturating_add)
        };
        let sum = |kind| sum_matching(&|other| other == kind);
        let legacy_vulnerability = state.statuses[StatusKind::Vulnerability.index()]
            .filter(|status| allow_source(status.source))
            .map_or(0, |status| status.magnitude);
        let mut vulnerability = legacy_vulnerability
            .saturating_add(sum(DebuffKind::Vulnerability))
            .saturating_add(sum(DebuffKind::TeamTargetLock))
            .saturating_add(sum_matching(&|kind| {
                matches!(kind, DebuffKind::SwarmVulnerability { .. })
            }))
            .saturating_add(sum(DebuffKind::SeamStitch))
            .saturating_add(sum(DebuffKind::WoesWhisper))
            .saturating_add(self.as_tenacity_vulnerability_bp(target));
        for status in state
            .debuffs
            .iter()
            .filter(|status| allow_source(status.source))
        {
            if let DebuffKind::BalefireBind { vulnerability_bp } = status.kind {
                vulnerability = vulnerability.saturating_add(u32::from(vulnerability_bp));
            }
        }
        if event.kind != DamageKind::DamageOverTime
            && let Some(standoff) = state
                .debuffs
                .iter()
                .find(|status| status.source == actor && status.kind == DebuffKind::Standoff)
            && allow_source(actor)
        {
            vulnerability = vulnerability.saturating_add(standoff.bp);
        }
        if event.kind != DamageKind::DamageOverTime {
            for status in state
                .debuffs
                .iter()
                .filter(|status| allow_source(status.source))
            {
                if matches!(status.kind, DebuffKind::AlienDream { .. }) {
                    vulnerability = vulnerability.saturating_add(status.bp);
                }
            }
        }
        if let Some(rules) = self.mechanics(target) {
            vulnerability = vulnerability
                .saturating_add(rules.incoming_vulnerability_bp(self, target, actor, event.kind));
        }
        vulnerability = vulnerability
            .saturating_add(state.enemy_state.incoming_vulnerability_bp)
            .saturating_add(state.enemy_state.temp_vulnerability_bp)
            .saturating_add(state.enemy_state.sam_exit_vuln_bp);
        vulnerability = vulnerability.saturating_add(
            state
                .debuffs
                .iter()
                .filter(|status| {
                    allow_source(status.source) && self.epiphany_applies(status.kind, target)
                })
                .map(|status| status.bp)
                .fold(0_u32, u32::saturating_add),
        );
        if self.is_ultimate_damage(actor, event) {
            vulnerability = vulnerability.saturating_add(sum(DebuffKind::UltimateVulnerability));
        }
        if event.kind == DamageKind::DamageOverTime {
            vulnerability = vulnerability.saturating_add(sum(DebuffKind::DotVulnerability));
        }
        if event.kind.is_break() {
            vulnerability =
                vulnerability.saturating_add(sum_matching(&DebuffKind::is_break_vulnerability));
            if let Some(crown) = state.enemy_state.vanity_crown {
                vulnerability = vulnerability.saturating_add(crown.break_vulnerability_bp);
            }
            if let Some(rules) = self.mechanics(actor) {
                vulnerability =
                    vulnerability.saturating_add(rules.own_break_vulnerability_bp(self, actor));
            }
        }
        vulnerability =
            vulnerability.saturating_add(self.stage_target_vulnerability_bp(target, event));
        vulnerability
    }
    pub(in crate::battle) fn epiphany_applies(&self, kind: DebuffKind, target: usize) -> bool {
        matches!(
            kind,
            DebuffKind::Epiphany { only_on_turn, .. }
                if !only_on_turn || self.enemy_turn == Some(target)
        )
    }

    pub(in crate::battle) fn hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u16,
        toughness: u16,
    ) -> bool {
        self.strike(
            actor,
            target,
            DamageKind::Direct,
            Hit {
                element,
                multiplier_bp: u32::from(multiplier_bp),
                toughness,
                origin: self.action,
                scale: DamageScale::Attack,
            },
        )
    }

    pub(in crate::battle) fn secondary_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u16,
        kind: DamageKind,
        origin: Action,
    ) {
        self.strike(
            actor,
            target,
            kind,
            Hit {
                element,
                multiplier_bp: u32::from(multiplier_bp),
                toughness: 0,
                origin: Some(origin),
                scale: DamageScale::Attack,
            },
        );
    }

    pub(in crate::battle) fn secondary_hit_with_credit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u16,
        origin: Action,
        provider: usize,
    ) {
        self.strike_scaled(
            actor,
            target,
            DamageKind::Additional,
            Hit {
                element,
                multiplier_bp: u32::from(multiplier_bp),
                toughness: 0,
                origin: Some(origin),
                scale: DamageScale::Attack,
            },
            10_000,
            Some(provider),
        );
    }

    pub(in crate::battle) fn secondary_hit_from_fixed_base(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        base_bp: u64,
        origin: Action,
        provider: usize,
    ) {
        self.strike_scaled(
            actor,
            target,
            DamageKind::Additional,
            Hit {
                element,
                multiplier_bp: 10_000,
                toughness: 0,
                origin: Some(origin),
                scale: DamageScale::FixedBase(base_bp),
            },
            10_000,
            Some(provider),
        );
    }

    pub(in crate::battle) fn fixed_critical_additional_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u16,
        crit_damage_bp: u32,
        origin: Action,
    ) {
        let mut source = self.plan.units[actor].stats;
        source.crit_damage_bp = crit_damage_bp;
        let index = element.index();
        self.resolve_damage(
            actor,
            target,
            element,
            DamageEvent {
                kind: DamageKind::Additional,
                critical: DamageCritical::Guaranteed,
                origin: Some(origin),
                assisted_by: None,
                from_break: false,
                defense_ignore_bp: 0,
            },
            |view| {
                let mut adjusted = source;
                adjusted.element_damage_bp[index] =
                    adjusted.element_damage_bp[index].saturating_add(view.bonus.damage_bp);
                let base_bp = u64::from(view.attack) * u64::from(multiplier_bp);
                damage::direct(adjusted, view.target, element, base_bp, view.critical)
            },
        );
    }

    pub(in crate::battle) fn secondary_hit_from_hp(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u16,
        origin: Action,
    ) {
        self.strike(
            actor,
            target,
            DamageKind::Additional,
            Hit {
                element,
                multiplier_bp: u32::from(multiplier_bp),
                toughness: 0,
                origin: Some(origin),
                scale: DamageScale::MaxHp,
            },
        );
    }

    pub(in crate::battle) fn attack_extra_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u16,
        toughness: u16,
        origin: Action,
    ) {
        self.strike(
            actor,
            target,
            DamageKind::Additional,
            Hit {
                element,
                multiplier_bp: u32::from(multiplier_bp),
                toughness,
                origin: Some(origin),
                scale: DamageScale::Attack,
            },
        );
    }

    pub(in crate::battle) fn counter_attack(
        &mut self,
        actor: usize,
        target: usize,
        counter: CounterAttack,
    ) {
        if self.units[actor].hp == 0 || self.units[target].hp == 0 {
            return;
        }
        let origin = Action::Basic;
        let was_follow_up = std::mem::replace(&mut self.resolving_follow_up, true);
        let parent_debuff_targets = self.begin_debuff_action();
        self.begin_attack();
        self.emit(EventKind::FollowUp, Some(actor), Some(target));
        self.equipment_on_follow_up(actor);
        let neighbors: Vec<_> = self.adjacent_enemies(target).collect();
        let mut hit = |target, multiplier_bp, toughness, defense_multiplier_bp| {
            self.strike(
                actor,
                target,
                DamageKind::FollowUp,
                Hit {
                    element: counter.element,
                    multiplier_bp: u32::from(multiplier_bp),
                    toughness,
                    origin: Some(origin),
                    scale: DamageScale::AttackAndDefense(defense_multiplier_bp),
                },
            );
        };
        hit(
            target,
            counter.multiplier_bp,
            counter.toughness,
            counter.defense_multiplier_bp,
        );
        if let Some((multiplier, toughness)) = counter.splash {
            for neighbor in neighbors {
                hit(neighbor, multiplier, toughness, 0);
            }
        }
        self.gain_energy(actor, actor, counter.energy_milli);
        self.notify_attack(actor, origin, Some(target));
        self.finish_debuff_action(actor, parent_debuff_targets);
        self.resolve_follow_ups();
        self.resolving_follow_up = was_follow_up;
    }

    pub(in crate::battle) fn strike(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        impact: Hit,
    ) -> bool {
        self.strike_scaled(actor, target, kind, impact, 10_000, None)
    }

    pub(in crate::battle) fn elation_hit(&mut self, actor: usize, target: usize, hit: ElationHit) {
        self.resolve_elation_hit(actor, target, hit, true);
    }

    pub(in crate::battle) fn elation_hit_using_actor_stats(
        &mut self,
        actor: usize,
        target: usize,
        hit: ElationHit,
    ) {
        self.resolve_elation_hit(actor, target, hit, false);
    }

    pub(in crate::battle) fn resolve_elation_hit(
        &mut self,
        actor: usize,
        target: usize,
        hit: ElationHit,
        allow_provider_elation: bool,
    ) {
        let bonus = self
            .mechanics(actor)
            .map_or(0, |rules| rules.elation_punchline_bonus(self, actor));
        self.strike_scaled(
            actor,
            target,
            DamageKind::Elation,
            Hit {
                element: hit.element,
                multiplier_bp: hit.multiplier_bp,
                toughness: hit.toughness,
                origin: Some(hit.origin),
                scale: DamageScale::Elation {
                    punchline: hit.punchline.saturating_add(bonus),
                    factor_bp: hit.factor_bp,
                    allow_provider_elation,
                },
            },
            10_000,
            hit.assisted_by,
        );
    }

    pub(in crate::battle) fn periodic_hit(
        &mut self,
        actor: usize,
        target: usize,
        dot: PeriodicHit,
    ) {
        let (multiplier_bp, scale) = match dot.damage {
            DotScale::Attack(bp) => (
                bp.saturating_mul(u16::from(dot.stacks)),
                DamageScale::Attack,
            ),
            DotScale::StackedAttack {
                multiplier_bp,
                defense_ignore_bp,
            } => (
                10_000,
                DamageScale::StackedAttack {
                    multiplier_bp,
                    defense_ignore_bp,
                },
            ),
            DotScale::TargetHp {
                hp_bp,
                attack_cap_bp,
            } => (hp_bp, DamageScale::TargetHpCapped(attack_cap_bp)),
            DotScale::TargetHpCasterHpCapped {
                hp_bp,
                caster_hp_cap_multiplier,
            } => (
                hp_bp.saturating_mul(u16::from(dot.stacks)),
                DamageScale::TargetHpCappedBySourceHp {
                    caster_hp_cap_multiplier,
                },
            ),
            DotScale::FixedBaseDamage(amount) => (10_000, DamageScale::FixedDirectDamage(amount)),
        };
        self.strike_scaled(
            actor,
            target,
            DamageKind::DamageOverTime,
            Hit {
                element: dot.element,
                multiplier_bp: u32::from(multiplier_bp),
                toughness: 0,
                origin: Some(dot.origin),
                scale,
            },
            dot.ratio_bp,
            None,
        );
    }
}
