use crate::{
    Action, DamageKind, EventKind, StatusKind,
    damage::{self, DamageTarget},
    fixture::{
        Ability, BREAK_DELAY_BP, Effect, Element, EnemyKit, EnemyTarget, GAUGE_FULL,
        KILL_ENERGY_MILLI, Stats, Target,
    },
};

use super::{
    Battle, DummyDamage, ExtraToughness, Kit, Status, SummonTurn,
    combat_status::{DebuffKind, EdictRule},
    enemy::{
        EliteAiKind, EnemyActionSelector, EnemyBuffKind, EnemyCounterSpec, EnemyDebuffKind,
        EnemyDotScale, EnemyDotSpec, EnemyOnHit, EnemyPassiveKind, EnemySelectContext,
        EnemySkillAction, EnemyTurnFlow, OfficialEnemyKit,
    },
    periodic::{DotEvent, DotScale, DotTiming, SkillDot},
    support::{OffenseBuffs, OffenseContext, percentage_of},
};

/// Official HSR Moon Rage countdown (`BattleEvent 20011`) speed on the action bar (90 SPD = 111.11 AV).
const MOON_RAGE_COUNTDOWN_SPEED_MICROS: u64 = 90_000_000;

pub(super) struct Hit {
    pub(super) element: Element,
    pub(super) multiplier_bp: u32,
    pub(super) toughness: u16,
    pub(super) origin: Option<Action>,
    pub(super) scale: DamageScale,
}

#[derive(Clone, Copy)]
struct DamageRecipient {
    unit: usize,
    share_bp: u16,
    reduction_bp: u32,
}

struct DamageView {
    target: DamageTarget,
    attack: u32,
    defense: u32,
    bonus: OffenseBuffs,
    critical: bool,
}

struct DamageEvent {
    kind: DamageKind,
    critical: DamageCritical,
    origin: Option<Action>,
    assisted_by: Option<usize>,
    from_break: bool,
    defense_ignore_bp: u16,
}

#[derive(Clone, Copy)]
enum DamageCritical {
    Never,
    Chance(u32),
    Guaranteed,
}

#[derive(Clone)]
pub(super) struct SuperBreakTarget {
    target: usize,
    element: Element,
    toughness_segments: Vec<SuperBreakSegment>,
}

#[derive(Clone, Copy)]
struct SuperBreakSegment {
    base: u16,
    personal_efficiency_bp: u32,
    full_toughness: bool,
    unbroken: bool,
    fixed_provider: Option<usize>,
    precise_conversion: bool,
}

impl SuperBreakSegment {
    fn scaled(self, team_bp: u64, off_element_bp: u16) -> u16 {
        (self.scaled_hundredths(team_bp, off_element_bp) / 100) as u16
    }

    fn scaled_hundredths(self, team_bp: u64, off_element_bp: u16) -> u32 {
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

    fn converted_hundredths(self, buffs: OffenseBuffs) -> u32 {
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
enum SuperBreakConversion {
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
    fn base_bp(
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
    actor: usize,
    targets: FollowUpTargets,
    origin: Action,
    attack: FollowUpAttack,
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
enum FollowUpTargets {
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
    pub(super) fn queue_elation_skill_from_banger(&mut self, actor: usize) {
        self.pending_follow_ups
            .push_front(PendingAttack::ElationSkillFromBanger { actor });
    }

    fn is_ultimate_damage(&self, actor: usize, event: &DamageEvent) -> bool {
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

    pub(super) fn is_follow_up_damage(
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

    pub(super) fn resolve_ability(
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

    #[expect(clippy::too_many_lines)]
    fn apply_effect(&mut self, actor: usize, target: usize, effect: Effect) {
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

    pub(super) fn attack_hit(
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

    pub(super) fn attack_hit_with_defense(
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

    pub(super) fn memosprite_hit(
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

    pub(super) fn memosprite_hp_hit(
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

    pub(super) fn final_hit(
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

    pub(super) fn memosprite_fixed_base_hit(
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

    pub(super) fn attack_hit_with_elation(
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

    pub(super) fn attack_hit_with_break_effect(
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

    fn attack_hit_scaled(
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

    pub(super) fn adjacent_enemies(&self, target: usize) -> impl Iterator<Item = usize> + use<> {
        let enemies = self.enemies();
        [target.checked_sub(1), target.checked_add(1)]
            .map(|neighbor| {
                neighbor.filter(|&unit| enemies.contains(&unit) && self.units[unit].hp > 0)
            })
            .into_iter()
            .flatten()
    }

    pub(super) fn attack_hit_with_max_hp(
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

    pub(super) fn heal_unit(&mut self, actor: usize, target: usize, amount: u32) {
        self.heal_unit_with_overflow(actor, target, amount);
    }

    pub(super) fn heal_unit_with_overflow(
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
    pub(super) fn incoming_healing_amount(&self, target: usize, amount: u32) -> u32 {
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
    pub(super) fn restore_hp_unmodified(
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

    pub(super) fn spend_hp(&mut self, actor: usize, amount: u32, minimum_remaining: u32) {
        self.spend_ally_hp(actor, actor, amount, minimum_remaining);
    }

    /// Consumes the target's HP directly and returns the actual loss.
    pub(super) fn spend_ally_hp(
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

    fn notify_ally_health_event(&mut self, target: usize, attack_index: Option<u32>) {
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

    pub(super) fn record_team_hp_loss(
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

    fn protect_from_fatal_hp_overflow(&mut self, target: usize, incoming: u32) -> bool {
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

    fn notify_ally_hp_loss(&mut self, target: usize) {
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

    pub(super) fn follow_up(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u16,
        toughness: u16,
        origin: Action,
        energy_milli: u32,
    ) {
        self.pending_follow_ups
            .push_back(PendingAttack::FollowUp(FollowUp {
                actor,
                targets: FollowUpTargets::All,
                origin,
                attack: FollowUpAttack {
                    element,
                    multiplier_bp,
                    toughness,
                    energy_milli,
                    first_hit: None,
                },
            }));
    }

    pub(super) fn follow_up_single(
        &mut self,
        actor: usize,
        target: usize,
        origin: Action,
        attack: FollowUpAttack,
    ) {
        self.pending_follow_ups
            .push_back(PendingAttack::FollowUp(FollowUp {
                actor,
                targets: FollowUpTargets::Single(target),
                origin,
                attack,
            }));
    }

    pub(super) fn queue_special_follow_up(
        &mut self,
        actor: usize,
        origin: Action,
        attack: FollowUpAttack,
    ) {
        self.pending_follow_ups
            .push_back(PendingAttack::FollowUp(FollowUp {
                actor,
                targets: FollowUpTargets::Special,
                origin,
                attack,
            }));
    }

    pub(super) fn has_pending_special_follow_up(&self, actor: usize) -> bool {
        self.pending_follow_ups.iter().any(|pending| {
            matches!(pending, PendingAttack::FollowUp(queued)
                if queued.actor == actor && matches!(queued.targets, FollowUpTargets::Special))
        })
    }

    /// Hit the original target and its neighbors while the primary target is still living.
    pub(super) fn follow_up_blast(
        &mut self,
        actor: usize,
        target: usize,
        origin: Action,
        attack: FollowUpAttack,
        adjacent: (u16, u16),
    ) {
        self.pending_follow_ups
            .push_back(PendingAttack::FollowUp(FollowUp {
                actor,
                targets: FollowUpTargets::SingleBlast { target, adjacent },
                origin,
                attack,
            }));
    }

    /// Each hit draws a living enemy and grants the specified energy for that hit.
    pub(super) fn follow_up_random(
        &mut self,
        actor: usize,
        origin: Action,
        hit_count: u8,
        attack: FollowUpAttack,
    ) {
        self.follow_up_random_blast(actor, origin, hit_count, None, attack);
    }

    /// Each bounce resolves primary damage and then optional adjacent damage with no toughness.
    pub(super) fn follow_up_random_blast(
        &mut self,
        actor: usize,
        origin: Action,
        hit_count: u8,
        adjacent_multiplier_bp: Option<u16>,
        attack: FollowUpAttack,
    ) {
        self.pending_follow_ups
            .push_back(PendingAttack::FollowUp(FollowUp {
                actor,
                targets: FollowUpTargets::Random {
                    first_target: None,
                    hit_count,
                    adjacent_multiplier_bp,
                },
                origin,
                attack,
            }));
    }

    pub(super) fn follow_up_bouncing_from(
        &mut self,
        actor: usize,
        origin: Action,
        first_target: Option<usize>,
        hit_count: u8,
        attack: FollowUpAttack,
    ) {
        self.pending_follow_ups
            .push_back(PendingAttack::FollowUp(FollowUp {
                actor,
                targets: FollowUpTargets::Random {
                    first_target,
                    hit_count,
                    adjacent_multiplier_bp: None,
                },
                origin,
                attack,
            }));
    }

    pub(super) fn follow_up_single_or_random(
        &mut self,
        actor: usize,
        target: Option<usize>,
        origin: Action,
        attack: FollowUpAttack,
    ) {
        self.pending_follow_ups
            .push_back(PendingAttack::FollowUp(FollowUp {
                actor,
                targets: FollowUpTargets::SingleOrRandom(target),
                origin,
                attack,
            }));
    }

    pub(super) fn queue_triggered_skill(&mut self, actor: usize, target: usize) {
        self.pending_follow_ups
            .push_back(PendingAttack::TriggeredSkill { actor, target });
    }

    pub(super) fn queue_joint_follow_up(
        &mut self,
        participants: [(usize, JointFollowUpAttack); 2],
        origin: Action,
        restores_skill_points: u8,
    ) {
        self.pending_follow_ups
            .push_back(PendingAttack::JointFollowUp {
                participants,
                origin,
                restores_skill_points,
            });
    }

    pub(super) fn queue_counter_blast(
        &mut self,
        actor: usize,
        target: Option<usize>,
        origin: Action,
        attack: FollowUpAttack,
        adjacent: (u16, u16),
        bounces: Option<FollowUpBounces>,
    ) {
        self.pending_follow_ups
            .push_back(PendingAttack::FollowUp(FollowUp {
                actor,
                targets: FollowUpTargets::CounterBlast {
                    target,
                    adjacent,
                    bounces,
                },
                origin,
                attack,
            }));
    }

    pub(super) fn perform_triggered_skill(
        &mut self,
        actor: usize,
        target: usize,
        ability: Ability<'_>,
    ) {
        self.perform_nested_skill(actor, Some(target), ability, Action::Skill, None);
    }

    pub(super) fn perform_skill_copy(
        &mut self,
        owner: usize,
        actor: usize,
        target: Option<usize>,
        ability: Ability<'_>,
        action: Action,
    ) {
        self.perform_nested_skill(actor, target, ability, action, Some(owner));
        // The main cast continues with its own per-attack identity.
        self.attack_index += 1;
    }

    fn perform_nested_skill(
        &mut self,
        actor: usize,
        target: Option<usize>,
        ability: Ability<'_>,
        action: Action,
        copy_source: Option<usize>,
    ) {
        let previous_action = self.action.replace(action);
        let previous_target = std::mem::replace(&mut self.action_target, target);
        let previous_nested = self.nested_skill.replace(super::NestedSkill {
            actor,
            copied_by: copy_source,
        });
        let previous_follow_up = std::mem::take(&mut self.resolving_follow_up);
        let previous_attack_targets = std::mem::take(&mut self.attack_targets);
        let previous_attack_implants = std::mem::take(&mut self.attack_implants);
        let previous_attack_damage = self.attack_damage.take();
        let previous_attack_spent_points = self.attack_spent_skill_points;
        let previous_super_break_targets = std::mem::take(&mut self.super_break_targets);
        let parent_debuff_targets = self.begin_debuff_action();
        self.begin_attack();
        self.emit(EventKind::TriggeredSkill, Some(actor), target);
        self.notify_ally_action_started(actor, target, ability);
        let handled = copy_source.is_some()
            && self
                .mechanics(actor)
                .is_some_and(|mechanics| mechanics.resolve_copied_skill(self, actor, target));
        if !handled {
            self.resolve_ability(actor, target, ability);
            self.notify_attack(actor, action, target);
        }
        if copy_source.is_some() {
            self.gain_energy(actor, actor, ability.energy_milli);
        }
        self.notify_ally_action_finished(actor, action);
        self.finish_debuff_action(actor, parent_debuff_targets);
        self.attack_targets = previous_attack_targets;
        self.attack_implants = previous_attack_implants;
        self.attack_damage = previous_attack_damage;
        self.attack_spent_skill_points = previous_attack_spent_points;
        self.super_break_targets = previous_super_break_targets;
        self.resolving_follow_up = previous_follow_up;
        self.nested_skill = previous_nested;
        self.action_target = previous_target;
        self.action = previous_action;
    }

    fn copied_skill_provider(&self, actor: usize) -> Option<usize> {
        self.nested_skill
            .filter(|skill| skill.actor == actor)
            .and_then(|skill| skill.copied_by)
            .filter(|&owner| owner != actor)
    }

    #[expect(clippy::too_many_lines)]
    pub(super) fn resolve_follow_ups(&mut self) {
        while let Some(attack) = self.pending_follow_ups.pop_front() {
            let follow_up = match attack {
                PendingAttack::FollowUp(follow_up) => follow_up,
                PendingAttack::ElationSkillFromBanger { actor } => {
                    if self.is_targetable(actor)
                        && self.enemies().any(|target| self.is_targetable(target))
                    {
                        self.resolve_elation_skill(
                            actor,
                            super::elation::AhaInstant {
                                punchline: self.certified_banger(actor).unwrap_or(0),
                                skill_damage_factor_bp: 10_000,
                            },
                        );
                    }
                    continue;
                }
                PendingAttack::TriggeredSkill { actor, target } => {
                    if self.is_targetable(actor)
                        && let Some(rules) = self.mechanics(actor)
                    {
                        rules.on_triggered_skill(self, actor, target);
                    }
                    continue;
                }
                PendingAttack::TriggeredElationSkill { actor, punchline } => {
                    use super::elation::{AhaInstant, ElationSkillSource};

                    if self.wave_index + 1 < self.plan.wave_ends.len()
                        && self.enemies().all(|target| self.units[target].hp == 0)
                    {
                        self.pending_follow_ups
                            .push_front(PendingAttack::TriggeredElationSkill { actor, punchline });
                        break;
                    }
                    if self.is_targetable(actor)
                        && self.enemies().any(|target| self.is_targetable(target))
                    {
                        self.resolve_elation_skill_from(
                            actor,
                            AhaInstant {
                                punchline,
                                skill_damage_factor_bp: 10_000,
                            },
                            ElationSkillSource::Triggered,
                        );
                    }
                    continue;
                }
                PendingAttack::JointFollowUp {
                    participants,
                    origin,
                    restores_skill_points,
                } => {
                    self.resolve_joint_follow_up(participants, origin, restores_skill_points);
                    continue;
                }
            };
            let FollowUp {
                actor,
                targets,
                origin,
                attack,
            } = follow_up;
            if self.units[actor].hp == 0 || !self.in_territory(actor) {
                continue;
            }
            let mechanics = self.mechanics(actor);
            let special = matches!(targets, FollowUpTargets::Special);
            if !special
                && mechanics
                    .as_ref()
                    .is_some_and(|rules| !rules.can_execute_follow_up(self, actor))
            {
                continue;
            }
            let single = match targets {
                FollowUpTargets::All | FollowUpTargets::Random { .. } => None,
                FollowUpTargets::Special => {
                    let Some(unit) = mechanics
                        .as_ref()
                        .and_then(|rules| rules.special_follow_up_target(self, actor))
                    else {
                        continue;
                    };
                    Some(unit)
                }
                FollowUpTargets::Single(unit)
                | FollowUpTargets::SingleBlast { target: unit, .. } => Some(unit),
                FollowUpTargets::SingleOrRandom(target)
                | FollowUpTargets::CounterBlast { target, .. } => {
                    let Some(unit) = target
                        .filter(|&unit| self.is_targetable(unit))
                        .or_else(|| self.random_living_enemy())
                    else {
                        continue;
                    };
                    Some(unit)
                }
            };
            let candidates = single.map_or_else(|| self.enemies(), |unit| unit..unit + 1);
            if !candidates.clone().any(|unit| self.is_targetable(unit)) {
                continue;
            }
            let was_follow_up = std::mem::replace(&mut self.resolving_follow_up, true);
            let parent_debuff_targets = self.begin_debuff_action();
            self.begin_attack();
            self.emit(EventKind::FollowUp, Some(actor), single);
            if !special && let Some(mechanics) = &mechanics {
                mechanics.before_follow_up(self, actor);
            }
            if special {
                if let (Some(mechanics), Some(target)) = (&mechanics, single) {
                    mechanics.resolve_special_follow_up(self, actor, target, origin);
                    self.gain_energy(actor, actor, attack.energy_milli);
                }
            } else if let FollowUpTargets::Random {
                mut first_target,
                hit_count,
                adjacent_multiplier_bp,
            } = targets
            {
                for _ in 0..hit_count {
                    let Some(target) = first_target
                        .take()
                        .filter(|&target| self.is_targetable(target))
                        .or_else(|| self.random_living_enemy())
                    else {
                        break;
                    };
                    self.follow_up_hit(
                        actor,
                        target,
                        origin,
                        attack.element,
                        attack.multiplier_bp,
                        attack.toughness,
                    );
                    if let Some(multiplier_bp) = adjacent_multiplier_bp {
                        for neighbor in self.adjacent_enemies(target) {
                            self.follow_up_hit(
                                actor,
                                neighbor,
                                origin,
                                attack.element,
                                multiplier_bp,
                                0,
                            );
                        }
                    }
                    if let Some(mechanics) = &mechanics {
                        mechanics.after_follow_up_hit(self, actor, target, origin);
                    }
                    self.gain_energy(actor, actor, attack.energy_milli);
                }
            } else {
                let (first_bp, first_toughness) = attack.first_hit.unwrap_or_default();
                let remaining = (
                    attack.multiplier_bp.saturating_sub(first_bp),
                    attack.toughness.saturating_sub(first_toughness),
                );
                for target in candidates {
                    if !self.is_targetable(target) {
                        continue;
                    }
                    for (multiplier_bp, toughness) in
                        attack.first_hit.into_iter().chain([remaining])
                    {
                        self.follow_up_hit(
                            actor,
                            target,
                            origin,
                            attack.element,
                            multiplier_bp,
                            toughness,
                        );
                    }
                    if let FollowUpTargets::SingleBlast { adjacent, .. }
                    | FollowUpTargets::CounterBlast { adjacent, .. } = targets
                    {
                        for neighbor in self.adjacent_enemies(target) {
                            self.follow_up_hit(
                                actor,
                                neighbor,
                                origin,
                                attack.element,
                                adjacent.0,
                                adjacent.1,
                            );
                        }
                    }
                    if let Some(mechanics) = &mechanics {
                        mechanics.after_follow_up_hit(self, actor, target, origin);
                    }
                }
                if let FollowUpTargets::CounterBlast {
                    bounces: Some(bounces),
                    ..
                } = targets
                {
                    // Carry fractional toughness between hits on each enemy within this attack.
                    let mut fractional_targets = Vec::new();
                    for _ in 0..bounces.hit_count {
                        let Some(target) = self.random_living_enemy() else {
                            break;
                        };
                        let mut toughness = bounces.toughness_half_units / 2;
                        if bounces.toughness_half_units % 2 != 0 {
                            if let Some(slot) =
                                fractional_targets.iter().position(|&unit| unit == target)
                            {
                                fractional_targets.swap_remove(slot);
                                toughness += 1;
                            } else {
                                fractional_targets.push(target);
                            }
                        }
                        self.follow_up_hit(
                            actor,
                            target,
                            origin,
                            attack.element,
                            bounces.multiplier_bp,
                            toughness,
                        );
                        if let Some(mechanics) = &mechanics {
                            mechanics.after_follow_up_hit(self, actor, target, origin);
                        }
                    }
                }
                self.gain_energy(actor, actor, attack.energy_milli);
            }
            if !special && let Some(mechanics) = mechanics {
                mechanics.after_follow_up(self, actor, origin);
            }
            self.notify_attack(actor, origin, single);
            self.finish_debuff_action(actor, parent_debuff_targets);
            self.resolving_follow_up = was_follow_up;
        }
    }

    fn resolve_joint_follow_up(
        &mut self,
        participants: [(usize, JointFollowUpAttack); 2],
        origin: Action,
        restores_skill_points: u8,
    ) {
        let [(source, first), (partner, second)] = participants;
        if participants
            .iter()
            .any(|(actor, _)| !self.is_targetable(*actor) || self.is_crowd_controlled(*actor))
            || !self.enemies().any(|target| self.is_targetable(target))
        {
            if let Some(rules) = self.mechanics(source) {
                rules.on_joint_follow_up_finished(self, source, partner, false);
            }
            return;
        }
        let was_follow_up = std::mem::replace(&mut self.resolving_follow_up, true);
        for (actor, other, attack) in [(source, partner, first), (partner, source, second)] {
            if !self.is_targetable(actor)
                || !self.enemies().any(|target| self.is_targetable(target))
            {
                continue;
            }
            let parent_debuff_targets = self.begin_debuff_action();
            self.begin_attack();
            self.emit(EventKind::FollowUp, Some(actor), None);
            for target in self.enemies() {
                self.follow_up_hit_with_multiplier(
                    actor,
                    target,
                    origin,
                    attack.element,
                    attack.multiplier_bp,
                    attack.toughness,
                );
            }
            self.gain_energy(actor, actor, attack.energy_milli);
            self.notify_attack_except_partner(actor, origin, None, Some(other));
            self.finish_debuff_action(actor, parent_debuff_targets);
        }
        self.resolving_follow_up = was_follow_up;
        self.restore_skill_points(source, restores_skill_points);
        if let Some(rules) = self.mechanics(source) {
            rules.on_joint_follow_up_finished(self, source, partner, true);
        }
    }

    pub(super) fn follow_up_hit(
        &mut self,
        actor: usize,
        target: usize,
        origin: Action,
        element: Element,
        multiplier_bp: u16,
        toughness: u16,
    ) {
        self.follow_up_hit_with_multiplier(
            actor,
            target,
            origin,
            element,
            u32::from(multiplier_bp),
            toughness,
        );
    }

    pub(super) fn follow_up_hit_with_max_hp(
        &mut self,
        actor: usize,
        target: usize,
        origin: Action,
        element: Element,
        multiplier_bp: u16,
        toughness: u16,
    ) {
        self.strike(
            actor,
            target,
            DamageKind::FollowUp,
            Hit {
                element,
                multiplier_bp: u32::from(multiplier_bp),
                toughness,
                origin: Some(origin),
                scale: DamageScale::MaxHp,
            },
        );
    }

    fn follow_up_hit_with_multiplier(
        &mut self,
        actor: usize,
        target: usize,
        origin: Action,
        element: Element,
        multiplier_bp: u32,
        toughness: u16,
    ) {
        self.strike(
            actor,
            target,
            DamageKind::FollowUp,
            Hit {
                element,
                multiplier_bp,
                toughness,
                origin: Some(origin),
                scale: DamageScale::Attack,
            },
        );
    }

    pub(super) fn notify_attack(
        &mut self,
        actor: usize,
        origin: Action,
        primary_target: Option<usize>,
    ) {
        self.notify_attack_except_partner(actor, origin, primary_target, None);
    }

    fn notify_attack_except_partner(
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

    pub(super) fn resolve_enemy(&mut self, actor: usize, kit: &EnemyKit) {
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

    #[expect(clippy::too_many_lines)]
    pub(super) fn resolve_official_enemy(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        has_more_actions: bool,
    ) -> EnemyTurnFlow {
        let living_teammates = self
            .enemies()
            .filter(|&unit| unit != actor && self.units[unit].hp > 0)
            .count();
        let living_allies = self
            .party_units()
            .filter(|&unit| self.can_enemy_target(unit))
            .count();
        let living_own_summons = self
            .enemies()
            .filter(|&unit| {
                unit != actor
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(actor)
            })
            .count();
        let has_active_edict = self.has_active_edict_from(actor);
        let skill_points = self.skill_points;
        let any_ally_has_dot = self
            .party_units()
            .any(|unit| self.can_enemy_target(unit) && self.has_any_dot(unit));
        let has_vagrant_inspire_target = self.enemies().any(|unit| {
            unit != actor
                && self.units[unit].hp > 0
                && !self.is_official_enemy_id(unit, "1002020")
                && !self.units[unit].enemy_state.has_vagrant_inspire()
        });
        let has_unsupported_teammate = self.enemies().any(|unit| {
            unit != actor
                && self.units[unit].hp > 0
                && self.units[unit].enemy_state.supported_by.is_empty()
        });
        let has_unmarked_party_target = self
            .party_units()
            .any(|unit| self.can_enemy_target(unit) && !self.has_thunderwoe_mark(unit));
        let any_ally_team_locked = self.team_locked_ally().is_some();
        let has_vanity_possess_target = self.enemies().any(|unit| {
            unit != actor
                && self.units[unit].hp > 0
                && !self.is_official_enemy_id(unit, "3012040")
                && self.units[unit].enemy_state.vanity_crown.is_none()
        });
        let already_loyal_guarding = self.enemies().any(|unit| {
            self.units[unit].hp > 0
                && matches!(
                    self.units[unit].enemy_state.guarded_by,
                    Some((guardian, _)) if guardian == actor
                )
        });
        let has_loyal_guard_target = !already_loyal_guarding
            && self.enemies().any(|unit| {
                unit != actor
                    && self.units[unit].hp > 0
                    && !self.units[unit].enemy_state.dormant_summon
                    && self.units[unit].enemy_state.guarded_by.is_none()
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(other) if other.rank_tier <= 3
                    )
            });
        let living_dark_team_count = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .count();
        let living_dark_team_stealth_count = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0 && self.units[unit].enemy_state.stealth)
            .count();
        let living_mirage_children = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "4052020"))
            .count();
        let any_mirage_command_active = self.enemies().any(|unit| {
            self.units[unit].hp > 0
                && self.is_official_enemy_id(unit, "4052020")
                && self.units[unit].enemy_state.enhanced_state
        });
        let any_mirage_command_cd = self.enemies().any(|unit| {
            self.units[unit].hp > 0 && self.units[unit].enemy_state.command_mark_cd > 0
        });
        let has_scholar_preach_target = self.enemies().any(|unit| {
            unit != actor
                && self.units[unit].hp > 0
                && !self.units[unit].enemy_state.has_scholar_preach()
        });
        let has_harpy_fast_action_target = self.enemies().any(|unit| {
            unit != actor
                && self.units[unit].hp > 0
                && !self.units[unit].enemy_state.has_fast_action()
        });
        let any_ally_corroded = self
            .party_units()
            .any(|unit| self.units[unit].hp > 0 && self.units[unit].corrosion_rally_bp > 0);
        let any_enemy_deadlock = self.enemies().any(|unit| {
            self.units[unit].hp > 0 && self.units[unit].enemy_state.deadlock_target.is_some()
        });
        let any_rock_rebel_charging = self.enemies().any(|unit| {
            unit != actor
                && self.units[unit].hp > 0
                && self.is_official_enemy_id(unit, "5013010")
                && self.units[unit].enemy_state.enhanced_state
        });
        let has_eater_devour_target = self.has_eater_devour_target(actor);
        let party_order: Vec<_> = self.party_units().collect();
        let has_left_three_ally = party_order
            .iter()
            .take(3)
            .any(|&unit| self.units[unit].hp > 0);
        let has_right_three_ally = party_order
            .iter()
            .rev()
            .take(3)
            .any(|&unit| self.units[unit].hp > 0);
        let any_ally_captured_by_svarog = self.enemies().any(|unit| {
            self.units[unit].hp > 0 && self.units[unit].enemy_state.svarog_captured_ally.is_some()
        });
        let svarog_summoner_disabled =
            self.units[actor]
                .enemy_state
                .summon_owner
                .is_some_and(|owner| {
                    let st = &self.units[owner];
                    st.hp == 0
                        || st.toughness == 0
                        || st.frozen.is_some()
                        || st.entanglement.is_some()
                });
        if kit.passive == EnemyPassiveKind::DotChargeMonitor
            && self.units[actor].enemy_state.enhanced_state
            && !any_ally_has_dot
        {
            self.cancel_enemy_dot_charge(actor);
        }
        let mut xuanlu_twig_counts = [0_u8; 4];
        let mut xuanlu_boss_has_atk_buff = false;
        let mut living_swarm_teammates = 0_u8;
        let mut sunday_active_echoes = 0_u8;
        let mut has_unsoulfreed_statue = false;
        for enemy in self.enemies() {
            if self.units[enemy].hp == 0 {
                continue;
            }
            if let Kit::OfficialEnemy(other_kit) = &self.plan.units[enemy].kit {
                match other_kit.enemy_id.as_str() {
                    "2022070" => xuanlu_twig_counts[0] = xuanlu_twig_counts[0].saturating_add(1),
                    "2022080" => xuanlu_twig_counts[1] = xuanlu_twig_counts[1].saturating_add(1),
                    "2022090" => xuanlu_twig_counts[2] = xuanlu_twig_counts[2].saturating_add(1),
                    "2022100" => xuanlu_twig_counts[3] = xuanlu_twig_counts[3].saturating_add(1),
                    "2024010" if self.units[enemy].enemy_state.temp_attack_stacks > 0 => {
                        xuanlu_boss_has_atk_buff = true;
                    }
                    "8022010" | "8022020" | "8024011" if enemy != actor => {
                        living_swarm_teammates = living_swarm_teammates.saturating_add(1);
                    }
                    "3022010"
                        if enemy != actor
                            && self.units[enemy].toughness > 0
                            && !self.is_crowd_controlled(enemy) =>
                    {
                        sunday_active_echoes = sunday_active_echoes.saturating_add(1);
                    }
                    "3021020" | "3021030" | "3021040"
                        if enemy != actor && !self.units[enemy].enemy_state.enhanced_state =>
                    {
                        has_unsoulfreed_statue = true;
                    }
                    _ => {}
                }
            }
        }
        let aventurine_has_gamble_losers = !self.units[actor]
            .enemy_state
            .aventurine_gamble_losers
            .is_empty();
        let evil_lotus_any_ally_happy_or_puppet = self.party_units().any(|unit| {
            self.units[unit].hp > 0
                && (self.units[unit].evil_lotus_happiness_stacks > 0
                    || self.units[unit].evil_lotus_puppet_turns > 0)
        });
        let as_cocolia_any_ally_frozen = self
            .party_units()
            .any(|unit| self.units[unit].hp > 0 && self.is_frozen(unit));
        let as_cocolia_living_ice_edges = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(actor)
                    && (self.is_official_enemy_id(unit, "1002015")
                        || self.is_official_enemy_id(unit, "1002016"))
            })
            .count();
        let Some(skill_index) = kit.select_next_skill(
            &mut self.units[actor].enemy_state,
            EnemySelectContext {
                living_teammates,
                living_allies,
                living_own_summons,
                has_more_actions,
                skill_points,
                has_active_edict,
                any_ally_has_dot,
                has_vagrant_inspire_target,
                has_unsupported_teammate,
                has_unmarked_party_target,
                any_ally_team_locked,
                has_vanity_possess_target,
                has_loyal_guard_target,
                living_dark_team_count,
                living_dark_team_stealth_count,
                living_mirage_children,
                any_mirage_command_active,
                any_mirage_command_cd,
                has_scholar_preach_target,
                has_harpy_fast_action_target,
                any_ally_corroded,
                any_enemy_deadlock,
                any_rock_rebel_charging,
                has_eater_devour_target,
                has_left_three_ally,
                has_right_three_ally,
                any_ally_captured_by_svarog,
                svarog_summoner_disabled,
                xuanlu_twig_counts,
                xuanlu_boss_has_atk_buff,
                living_swarm_teammates,
                sunday_active_echoes,
                has_unsoulfreed_statue,
                aventurine_has_gamble_losers,
                evil_lotus_any_ally_happy_or_puppet,
                as_cocolia_any_ally_frozen,
                as_cocolia_living_ice_edges,
            },
            &mut self.rng,
        ) else {
            return EnemyTurnFlow::Continue;
        };
        let Some(skill) = kit.skills.get(skill_index) else {
            return EnemyTurnFlow::Continue;
        };
        let nikador_should_clear_glory =
            matches!(kit.passive, EnemyPassiveKind::NikadorBoss { .. })
                && !matches!(
                    skill.action,
                    EnemySkillAction::Amphoreus(super::enemy::amphoreus::Skill::Titans(
                        super::enemy::amphoreus::titans::Skill::NikadorCalamity { .. }
                    ))
                )
                && (self.units[actor].enemy_state.nikador_glory_clear_pending
                    || self.units[actor].enemy_state.nikador_titan_body_layers > 0);
        if let EnemyPassiveKind::NikadorBoss {
            titan_next_dmg_bp, ..
        } = kit.passive
            && !matches!(
                skill.action,
                EnemySkillAction::Amphoreus(super::enemy::amphoreus::Skill::Titans(
                    super::enemy::amphoreus::titans::Skill::NikadorCalamity { .. }
                ))
            )
            && self.units[actor].enemy_state.nikador_titan_body_layers > 0
        {
            self.units[actor].enemy_state.enhanced_damage_bonus_bp = titan_next_dmg_bp;
            self.units[actor]
                .enemy_state
                .nikador_titan_imprison_this_action = true;
        }
        if matches!(kit.passive, EnemyPassiveKind::PolluxBoss { .. }) {
            if !matches!(
                skill.action,
                EnemySkillAction::Amphoreus(super::enemy::amphoreus::Skill::Titans(
                    super::enemy::amphoreus::titans::Skill::PolluxEmpowerArms { .. }
                ))
            ) && self.units[actor].enemy_state.pollux_part_strong_turns > 0
            {
                self.units[actor].enemy_state.pollux_part_strong_turns = self.units[actor]
                    .enemy_state
                    .pollux_part_strong_turns
                    .saturating_sub(1);
            }
            if self.units[actor].enemy_state.pollux_fragrance_active
                && self.units[actor].enemy_state.ai_flag == 0
                && !matches!(
                    skill.action,
                    EnemySkillAction::Amphoreus(super::enemy::amphoreus::Skill::Titans(
                        super::enemy::amphoreus::titans::Skill::PolluxEnterFragrance { .. }
                    )) | EnemySkillAction::Amphoreus(super::enemy::amphoreus::Skill::Titans(
                        super::enemy::amphoreus::titans::Skill::PolluxDeathDesiresMore { .. }
                    ))
                )
            {
                self.exit_pollux_fragrance(actor, actor);
            }
        }
        let flow = match skill.action {
            EnemySkillAction::HertaStation(skill) => self.resolve_herta_station_skill(actor, skill),
            EnemySkillAction::SingleAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &[target]);
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::RepeatedSingleAttack {
                element,
                hit_count,
                per_hit_multiplier_bp,
                per_hit_sp_milli,
                on_hit,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &[target]);
                    self.resolve_official_enemy_repeated_single_hit(
                        actor,
                        target,
                        element,
                        hit_count,
                        per_hit_multiplier_bp,
                        per_hit_sp_milli,
                        on_hit,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SingleAttackPreferFrozen {
                element,
                multiplier_bp,
                frozen_bonus_bp,
                sp_hit_milli,
            } => {
                let enhanced = self.units[actor].enemy_state.enhanced_state;
                let frozen_target = if enhanced {
                    self.party_units()
                        .find(|&unit| self.can_enemy_target(unit) && self.is_frozen(unit))
                } else {
                    None
                };
                if let Some(target) =
                    frozen_target.or_else(|| self.select_official_enemy_target(actor))
                {
                    let was_frozen = enhanced && self.is_frozen(target);
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    if was_frozen && self.units[target].hp > 0 && frozen_bonus_bp > 0 {
                        self.strike(
                            actor,
                            target,
                            DamageKind::Additional,
                            Hit {
                                element,
                                multiplier_bp: frozen_bonus_bp,
                                toughness: 0,
                                origin: None,
                                scale: DamageScale::Attack,
                            },
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SelfBarrierAndSingleAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                if !self.units[actor].enemy_state.barrier_active {
                    self.units[actor].enemy_state.barrier_active = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::Barrier),
                        Some(actor),
                        Some(actor),
                    );
                }
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::BlastAttack {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
                on_hit,
            } => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    );
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit(
                        actor, primary, &targets, element, on_hit,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::BlastAttackPreferDot {
                element,
                preferred_dot,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                on_hit,
                clear_aux_flag,
            } => {
                let preferred = self.party_units().find(|&unit| {
                    self.can_enemy_target(unit) && self.has_elemental_dot(unit, preferred_dot)
                });
                if let Some(primary) =
                    preferred.or_else(|| self.select_official_enemy_target(actor))
                {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        sp_hit_milli,
                    );
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit(
                        actor, primary, &targets, element, on_hit,
                    );
                    if clear_aux_flag {
                        self.units[actor].enemy_state.aux_flag = false;
                    }
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AllAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit(
                        actor, primary, &targets, element, on_hit,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AllAttackDetonateDot {
                element,
                dot_element,
                multiplier_bp,
                bonus_multiplier_bp,
                sp_hit_milli,
                bonus_sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_targets: Vec<_> = target_ids
                        .iter()
                        .copied()
                        .filter(|&unit| self.has_elemental_dot(unit, dot_element))
                        .collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    for unit in dot_targets {
                        if self.units[unit].hp > 0 && bonus_multiplier_bp > 0 {
                            self.strike(
                                actor,
                                unit,
                                DamageKind::Additional,
                                Hit {
                                    element,
                                    multiplier_bp: bonus_multiplier_bp,
                                    toughness: 0,
                                    origin: None,
                                    scale: DamageScale::Attack,
                                },
                            );
                            let recipient = self.memosprite_owner(unit).unwrap_or(unit);
                            if self.units[recipient].hp > 0 && bonus_sp_hit_milli > 0 {
                                self.gain_energy(actor, recipient, bonus_sp_hit_milli);
                            }
                            self.remove_elemental_dots(unit, dot_element);
                        }
                    }
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::BounceAttack {
                element,
                primary_multiplier_bp,
                primary_sp_hit_milli,
                bounce_count,
                bounce_multiplier_bp,
                bounce_sp_hit_milli,
                on_hit,
            } => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_bounce(
                        actor,
                        primary,
                        element,
                        primary_multiplier_bp,
                        primary_sp_hit_milli,
                        bounce_count,
                        bounce_multiplier_bp,
                        bounce_sp_hit_milli,
                        on_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::HealAllEnemies { max_hp_ratio_bp } => {
                self.notify_active_ability(actor);
                let enemies: Vec<_> = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for ally_enemy in enemies {
                    let amount = percentage_of(self.effective_max_hp(ally_enemy), max_hp_ratio_bp);
                    self.heal_unit(actor, ally_enemy, amount);
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::EnterEnhancedState {
                target_phase,
                next_flag,
            } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.ai_phase = target_phase;
                state.ai_flag = next_flag;
                if !state.enhanced_state {
                    state.enhanced_state = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SelfAttackBuff { attack_bonus_bp } => {
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.attack_bonus_bp = self.units[actor]
                    .enemy_state
                    .attack_bonus_bp
                    .saturating_add(attack_bonus_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::LockSingleTarget {
                disable_extra_action,
                gusto_charges,
                end_turn,
            } => {
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let state = &mut self.units[actor].enemy_state;
                    state.locked_target = Some(target);
                    if disable_extra_action {
                        state.extra_action_enabled = false;
                    }
                    if gusto_charges > 0 {
                        state.aux_counter = gusto_charges;
                    }
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(actor),
                        Some(target),
                    );
                }
                self.finish_enemy_action();
                if end_turn {
                    EnemyTurnFlow::EndTurn
                } else {
                    EnemyTurnFlow::Continue
                }
            }
            EnemySkillAction::ClearLockAndSingleAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
            } => {
                let target = self.select_official_enemy_target(actor);
                if let Some(locked) = self.units[actor].enemy_state.locked_target.take() {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(locked),
                    );
                }
                if let Some(target) = target {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::EnterCounterStance { counter } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.counter_stance = true;
                state.counter_attack = Some(counter);
                self.emit(
                    EventKind::StatusApplied(StatusKind::CounterStance),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ClearCounterAndSingleAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                if self.units[actor].enemy_state.counter_stance {
                    self.units[actor].enemy_state.counter_stance = false;
                    self.units[actor].enemy_state.counter_attack = None;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::CounterStance),
                        Some(actor),
                        Some(actor),
                    );
                }
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SingleAttackMaxHpRatio {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
                restore_extra_action,
            } => {
                let target = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .max_by(|&left, &right| {
                        let lhs = u64::from(self.units[left].hp)
                            * u64::from(self.effective_max_hp(right).max(1));
                        let rhs = u64::from(self.units[right].hp)
                            * u64::from(self.effective_max_hp(left).max(1));
                        lhs.cmp(&rhs).then_with(|| right.cmp(&left))
                    });
                if let Some(target) = target {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                if restore_extra_action {
                    self.units[actor].enemy_state.extra_action_enabled = true;
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::LockAllWithDot {
                dot_element,
                disable_extra_action,
            } => {
                self.notify_active_ability(actor);
                let locked: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.can_enemy_target(unit) && self.has_elemental_dot(unit, dot_element)
                    })
                    .collect();
                let state = &mut self.units[actor].enemy_state;
                state.multi_locked_targets = locked.clone();
                if disable_extra_action {
                    state.extra_action_enabled = false;
                }
                for unit in locked {
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(actor),
                        Some(unit),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AttackMultiLocked {
                element,
                dot_element,
                multiplier_bp,
                sp_hit_milli,
                restore_extra_action,
            } => {
                let locked =
                    std::mem::take(&mut self.units[actor].enemy_state.multi_locked_targets);
                for &unit in &locked {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(unit),
                    );
                }
                let targets: Vec<_> = locked
                    .into_iter()
                    .filter(|&unit| {
                        self.can_enemy_target(unit) && self.has_elemental_dot(unit, dot_element)
                    })
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                } else {
                    self.notify_active_ability(actor);
                    self.finish_enemy_action();
                }
                if restore_extra_action {
                    self.units[actor].enemy_state.extra_action_enabled = true;
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SingleAttackPreferNonStrongReverberation {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
            } => {
                let preferred = self.party_units().find(|&unit| {
                    self.can_enemy_target(unit) && !self.has_strong_reverberation(unit)
                });
                if let Some(target) = preferred.or_else(|| self.select_official_enemy_target(actor))
                {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SelfTempDamageBuff {
                damage_bonus_bp,
                max_stacks,
                turns,
            } => {
                self.notify_active_ability(actor);
                let expires = self.units[actor].normal_turns.saturating_add(turns);
                self.units[actor].enemy_state.add_temp_damage_stack(
                    damage_bonus_bp,
                    max_stacks,
                    expires,
                );
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ClearWeakState => {
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.aux_flag = false;
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AllAttackRandomDebuff {
                element,
                multiplier_bp,
                sp_hit_milli,
                debuff,
                max_targets_gt2,
                max_targets_le2,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit_with_random_debuff(
                        actor,
                        primary,
                        &targets,
                        element,
                        None,
                        Some((debuff, max_targets_gt2, max_targets_le2)),
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SingleAttackScaledByAuxStacks {
                element,
                base_multiplier_bp,
                per_stack_multiplier_bp,
                sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let stacks = u32::from(self.units[actor].enemy_state.aux_counter);
                    let multiplier_bp = base_multiplier_bp
                        .saturating_add(per_stack_multiplier_bp.saturating_mul(stacks));
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &[target]);
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ApplyEdict { rule } => {
                self.notify_active_ability(actor);
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.is_targetable(unit))
                    .collect();
                for target in allies {
                    self.apply_edict(actor, target, rule, 1);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ChargeSkill => {
                self.notify_active_ability(actor);
                if !self.units[actor].enemy_state.enhanced_state {
                    self.units[actor].enemy_state.enhanced_state = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::BlastAttackBonusVsFear {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                fear_bonus_multiplier_bp,
                main_sp_hit_milli,
                adjacent_sp_hit_milli,
            } => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        main_sp_hit_milli,
                        adjacent_sp_hit_milli,
                    );
                    let feared_targets: Vec<_> = targets
                        .iter()
                        .map(|&(unit, _, _)| unit)
                        .filter(|&unit| self.has_terrified_or_fear(unit))
                        .collect();
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    for unit in feared_targets {
                        if self.units[unit].hp > 0 && fear_bonus_multiplier_bp > 0 {
                            self.strike(
                                actor,
                                unit,
                                DamageKind::Additional,
                                Hit {
                                    element,
                                    multiplier_bp: fear_bonus_multiplier_bp,
                                    toughness: 0,
                                    origin: None,
                                    scale: DamageScale::Attack,
                                },
                            );
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AllAttackExitEnhanced {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
                restore_extra_action,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let target_ids: Vec<_> = targets.iter().map(|&(unit, _, _)| unit).collect();
                    let dot_hits = self.count_enemy_passive_dot_targets(kit, &target_ids);
                    self.resolve_official_enemy_multi_hit(
                        actor, primary, &targets, element, on_hit,
                    );
                    self.apply_enemy_after_attack_passive(actor, kit, dot_hits);
                }
                let state = &mut self.units[actor].enemy_state;
                let was_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.aux_counter = 0;
                if restore_extra_action {
                    state.extra_action_enabled = true;
                }
                if was_enhanced {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::EndTurn
            }
            EnemySkillAction::InflictRandomDot {
                single_target,
                dot_a,
                dot_b,
                apply_both,
                enter_dot_charge,
            } => {
                self.notify_active_ability(actor);
                let targets: Vec<_> = if single_target {
                    self.select_official_enemy_target(actor)
                        .into_iter()
                        .collect()
                } else {
                    self.party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect()
                };
                for target in targets {
                    if apply_both {
                        self.apply_enemy_dot_spec(actor, target, dot_a);
                        self.apply_enemy_dot_spec(actor, target, dot_b);
                    } else if self.random_index(2) == 0 {
                        self.apply_enemy_dot_spec(actor, target, dot_a);
                    } else {
                        self.apply_enemy_dot_spec(actor, target, dot_b);
                    }
                }
                if enter_dot_charge {
                    let marked: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit) && self.has_any_dot(unit))
                        .collect();
                    let state = &mut self.units[actor].enemy_state;
                    state.multi_locked_targets = marked.clone();
                    let was_enhanced = state.enhanced_state;
                    state.enhanced_state = true;
                    for unit in marked {
                        self.emit(
                            EventKind::StatusApplied(StatusKind::TargetLock),
                            Some(actor),
                            Some(unit),
                        );
                    }
                    if !was_enhanced {
                        self.emit(
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SingleAttackGainStack {
                element,
                multiplier_bp,
                sp_hit_milli,
                stack_gain,
                max_stacks,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                if self.units[actor].hp > 0 {
                    let state = &mut self.units[actor].enemy_state;
                    state.aux_counter =
                        state.aux_counter.saturating_add(stack_gain).min(max_stacks);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AllAttackGainStack {
                element,
                multiplier_bp,
                sp_hit_milli,
                stack_gain,
                max_stacks,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                if self.units[actor].hp > 0 {
                    let state = &mut self.units[actor].enemy_state;
                    state.aux_counter =
                        state.aux_counter.saturating_add(stack_gain).min(max_stacks);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SelfGainStack {
                stack_gain,
                max_stacks,
            } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.aux_counter = state.aux_counter.saturating_add(stack_gain).min(max_stacks);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::StackScaledBounceAttack {
                element,
                base_hits,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let total_hits =
                    base_hits.saturating_add(self.units[actor].enemy_state.aux_counter);
                if total_hits > 0
                    && let Some(primary) = self.select_official_enemy_target(actor)
                {
                    self.resolve_official_enemy_non_repeating_bounce(
                        actor,
                        primary,
                        element,
                        total_hits,
                        multiplier_bp,
                        sp_hit_milli,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::InspireTeammate {
                attack_bonus_bp,
                turns,
            } => {
                self.notify_active_ability(actor);
                let candidates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && !self.is_official_enemy_id(unit, "1002020")
                            && !self.units[unit].enemy_state.has_vagrant_inspire()
                    })
                    .collect();
                if let Some(&chosen) = candidates.get(self.random_index(candidates.len())) {
                    let expires_after_turn = self.units[chosen].normal_turns.saturating_add(turns);
                    self.units[chosen].enemy_state.dispellable_buffs.push(
                        EnemyBuffKind::VagrantInspire {
                            attack_bp: attack_bonus_bp,
                            expires_after_turn,
                        },
                    );
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(chosen),
                    );
                    self.shift_gauge(actor, chosen, 0, true);
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::LinkSupportingFire => {
                self.notify_active_ability(actor);
                self.link_supporting_fire(actor);
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SelfDestructBlast {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
            } => {
                // Remove Initiate deathrattle before ForceKill so Self-Destruct does not trigger Chain Explosion.
                self.units[actor].enemy_state.deathrattle_triggered = true;
                self.units[actor].enemy_state.enhanced_state = false;
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    );
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                if self.units[actor].hp > 0 {
                    self.confirm_defeat(actor, actor);
                }
                EnemyTurnFlow::EndTurn
            }
            EnemySkillAction::BuffAllEnemiesAttack {
                attack_bonus_bp,
                turns,
            } => {
                self.notify_active_ability(actor);
                let mates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for mate in mates {
                    let expires_after_turn = self.units[mate].normal_turns.saturating_add(turns);
                    let buffs = &mut self.units[mate].enemy_state.dispellable_buffs;
                    let updated = EnemyBuffKind::MaskFocusAttack {
                        source: actor,
                        attack_bp: attack_bonus_bp,
                        expires_after_turn,
                    };
                    if let Some(slot) = buffs.iter_mut().find(|buff| {
                        matches!(buff, EnemyBuffKind::MaskFocusAttack { source, .. } if *source == actor)
                    }) {
                        *slot = updated;
                    } else {
                        buffs.push(updated);
                    }
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(mate),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SplitSingleAttackPostDot {
                element,
                hit_multipliers_bp,
                hit_sp_milli,
                hit_count,
                post_dot,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_split_single_hit(
                        actor,
                        target,
                        element,
                        hit_multipliers_bp,
                        hit_sp_milli,
                        hit_count,
                        post_dot,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::BlastAttackGainEnhancedDamage {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
                damage_bonus_bp,
            } => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    );
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                    if self.units[actor].hp > 0 {
                        let state = &mut self.units[actor].enemy_state;
                        state.enhanced_state = true;
                        state.enhanced_damage_bonus_bp = damage_bonus_bp;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SplitSingleAttack {
                element,
                splits_bp,
                multiplier_bp,
                sp_hit_milli,
                clear_enhanced_after,
                set_overheat_after,
                on_final_hit,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_split_single(
                        actor,
                        target,
                        element,
                        &splits_bp,
                        multiplier_bp,
                        sp_hit_milli,
                        clear_enhanced_after,
                        set_overheat_after,
                        on_final_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SplitBlastAttack {
                element,
                splits_bp,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
            } => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    );
                    self.resolve_official_enemy_split_blast(
                        actor, primary, &targets, element, &splits_bp,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::LockTeamTarget { vulnerability_bp } => {
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.apply_team_target_lock(actor, target, vulnerability_bp);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ClearTeamLockAndSingleAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    self.clear_team_target_lock_from(actor, Some(target));
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ClearOverheat => {
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.aux_flag = false;
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::FrigidStorm {
                element,
                hit_ratios_bp,
                total_multiplier_bp,
                total_sp_hit_milli,
                on_hit,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        primary,
                        &targets,
                        element,
                        &hit_ratios_bp,
                        total_multiplier_bp,
                        total_sp_hit_milli,
                        Some(on_hit),
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::DevourSummonAndLock { attack_bonus_bp } => {
                self.notify_active_ability(actor);
                let own_summons: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                if !own_summons.is_empty() {
                    let chosen = own_summons[self.random_index(own_summons.len())];
                    self.units[chosen].hp = 0;
                    self.units[chosen].departed = true;
                    self.units[chosen].enemy_state.summon_owner = None;
                    self.clear_defeated_effects(chosen);
                    self.emit(EventKind::UnitDefeated, Some(actor), Some(chosen));
                }
                self.units[actor].enemy_state.attack_bonus_bp = attack_bonus_bp;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.units[actor].enemy_state.locked_target = Some(target);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(actor),
                        Some(target),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::DevourFailedSelfDefDown { defense_down_bp } => {
                self.notify_active_ability(actor);
                self.apply_guaranteed_debuff(
                    actor,
                    actor,
                    DebuffKind::DefenseDown,
                    defense_down_bp,
                    1,
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::FrigidCrush {
                element,
                hit_count,
                per_hit_multiplier_bp,
                per_hit_sp_milli,
                on_hit,
            } => {
                let target = self.select_official_enemy_target(actor);
                if let Some(locked) = self.units[actor].enemy_state.locked_target.take() {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(locked),
                    );
                }
                if let Some(target) = target {
                    let ratios = vec![10_000_u16; usize::from(hit_count)];
                    self.resolve_official_enemy_ratio_split_single(
                        actor,
                        target,
                        element,
                        &ratios,
                        per_hit_multiplier_bp,
                        per_hit_sp_milli,
                        Some(on_hit),
                    );
                }
                if self.units[actor].enemy_state.attack_bonus_bp > 0 {
                    self.units[actor].enemy_state.attack_bonus_bp = 0;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ChargeWithToughnessLock => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                let was_enhanced = state.enhanced_state;
                state.enhanced_state = true;
                state.toughness_locked = true;
                if !was_enhanced {
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SingleAttackPreferAlienDream {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let preferred = self
                    .party_units()
                    .find(|&unit| self.can_enemy_target(unit) && self.has_alien_dream(unit));
                if let Some(target) = preferred.or_else(|| self.select_official_enemy_target(actor))
                {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::InflictAlienDream {
                aoe,
                base_chance_bp,
                turns,
                vuln_bp,
                heal_ratio_bp,
            } => {
                self.notify_active_ability(actor);
                if aoe {
                    if self.units[actor].enemy_state.enhanced_state {
                        self.units[actor].enemy_state.enhanced_state = false;
                        self.emit(
                            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                            Some(actor),
                            Some(actor),
                        );
                    }
                    let targets: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect();
                    for target in targets {
                        if self.roll_status(actor, target, base_chance_bp, true) {
                            self.apply_alien_dream(actor, target, vuln_bp, heal_ratio_bp, turns);
                        }
                    }
                } else {
                    let preferred = self
                        .party_units()
                        .find(|&unit| self.can_enemy_target(unit) && !self.has_alien_dream(unit));
                    if let Some(target) =
                        preferred.or_else(|| self.select_official_enemy_target(actor))
                        && self.roll_status(actor, target, base_chance_bp, true)
                    {
                        self.apply_alien_dream(actor, target, vuln_bp, heal_ratio_bp, turns);
                    }
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::GrantSingleAllyEnergyRatio {
                max_energy_ratio_bp,
            } => {
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let recipient = self.memosprite_owner(target).unwrap_or(target);
                    if self.units[recipient].hp > 0 {
                        let max_energy = self.plan.units[recipient].kit.max_energy_milli();
                        let gain = percentage_of(max_energy, max_energy_ratio_bp);
                        self.gain_energy(actor, recipient, gain);
                    }
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AllAttackDrainEnergyRatio {
                element,
                multiplier_bp,
                sp_hit_milli,
                drain_max_energy_ratio_bp,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for ally in allies {
                    let max_energy = self.plan.units[ally].kit.max_energy_milli();
                    if max_energy > 0 {
                        let drain = percentage_of(max_energy, drain_max_energy_ratio_bp);
                        let after = self.units[ally].energy_milli.saturating_sub(drain);
                        self.set_energy(actor, ally, after);
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::NoOp => {
                self.notify_active_ability(actor);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AllTaunt {
                base_chance_bp,
                turns,
            } => {
                self.notify_active_ability(actor);
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for target in targets {
                    if self.roll_status(actor, target, base_chance_bp, true) {
                        self.apply_debuff(actor, target, DebuffKind::Taunt, 0, turns);
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SplitSingleTailAttack {
                element,
                hit_count,
                per_hit_split_bp,
                final_hit_split_bp,
                multiplier_bp,
                sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_split_single_tail(
                        actor,
                        target,
                        element,
                        hit_count,
                        per_hit_split_bp,
                        final_hit_split_bp,
                        multiplier_bp,
                        sp_hit_milli,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::W5GuardianStrike {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                self.enemy_action = Some(actor);
                let followup = match kit.passive {
                    EnemyPassiveKind::W5GuardianJustice {
                        followup_multiplier_bp,
                        followup_sp_hit_milli,
                    } => Some((followup_multiplier_bp, followup_sp_hit_milli)),
                    _ => None,
                };
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.enemy_damage_hit(actor, target, element, multiplier_bp, sp_hit_milli);
                    let was_ready = self.units[actor].enemy_state.aux_flag;
                    if !was_ready {
                        self.units[actor].enemy_state.aux_flag = true;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                            Some(actor),
                            Some(actor),
                        );
                    } else if let Some((fu_mult, fu_sp)) = followup
                        && self.units[actor].hp > 0
                        && self.units[target].hp > 0
                    {
                        // Finish Skill01 attack notification before immediate Skill02 follow-up.
                        self.notify_beacon_enemy_attacked_party();
                        self.enemy_attacked_party_in_action = false;
                        self.enemy_damage_hit(actor, target, element, fu_mult, fu_sp);
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::Jarilo(skill) => self.resolve_jarilo_skill(actor, skill),
            EnemySkillAction::Luofu(skill) => self.resolve_luofu_skill(actor, kit, skill),
            EnemySkillAction::Penacony(skill) => self.resolve_penacony_skill(actor, kit, skill),
            EnemySkillAction::SplitAllAttack {
                element,
                hit_count,
                per_hit_split_bp,
                final_hit_split_bp,
                multiplier_bp,
                sp_hit_milli,
                end_turn,
                clear_enhanced_after,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    self.resolve_official_enemy_split_all(
                        actor,
                        primary,
                        &targets,
                        element,
                        hit_count,
                        per_hit_split_bp,
                        final_hit_split_bp,
                        multiplier_bp,
                        sp_hit_milli,
                        clear_enhanced_after,
                    );
                }
                if end_turn {
                    EnemyTurnFlow::EndTurn
                } else {
                    EnemyTurnFlow::Continue
                }
            }
            EnemySkillAction::SummonAllies {
                count,
                grant_extra_action,
                inherit_current_hp,
                delay_ratios_bp,
            } => {
                self.notify_active_ability(actor);
                self.summon_official_enemies(actor, count, inherit_current_hp, &delay_ratios_bp);
                self.finish_enemy_action();
                if grant_extra_action {
                    EnemyTurnFlow::GrantExtra(1)
                } else {
                    EnemyTurnFlow::Continue
                }
            }
            EnemySkillAction::Amphoreus(skill) => self.resolve_amphoreus_skill(actor, kit, skill),
            EnemySkillAction::Erxiang(skill) => self.resolve_erxiang_skill(actor, kit, skill),
            EnemySkillAction::SvarogArmCapture {
                max_hp_ratio_bp,
                sp_hit_milli,
            } => {
                // Monster_W1_SvarogPart_00_Skill03_Phase02: capture 1 targetable ally (【拘束】)
                // and deal 50% victim MaxHP Physical damage.
                let candidates: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if candidates.len() > 1 {
                    let victim = candidates[self.random_index(candidates.len())];
                    let base_bp = u64::from(self.effective_max_hp(victim))
                        .saturating_mul(u64::from(max_hp_ratio_bp));
                    self.notify_active_ability(actor);
                    self.begin_attack();
                    self.emit(EventKind::EnemyAttack, Some(actor), Some(victim));
                    self.enemy_action = Some(actor);
                    self.strike(
                        actor,
                        victim,
                        DamageKind::Direct,
                        Hit {
                            element: Element::Physical,
                            multiplier_bp: 10_000,
                            toughness: 0,
                            origin: None,
                            scale: DamageScale::FixedBase(base_bp),
                        },
                    );
                    self.finish_enemy_action();
                    if self.units[victim].hp > 0 && sp_hit_milli > 0 {
                        self.gain_energy(actor, victim, sp_hit_milli);
                    }
                    if self.units[victim].hp > 0 {
                        self.units[victim].departed = true;
                        self.units[actor].enemy_state.svarog_captured_ally = Some(victim);
                        self.emit(
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                            Some(actor),
                            Some(actor),
                        );
                    }
                    self.resolve_follow_ups();
                } else {
                    self.notify_active_ability(actor);
                    self.finish_enemy_action();
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SvarogArmSqueeze {
                max_hp_ratio_bp,
                sp_hit_milli,
            } => {
                if let Some(victim) = self.units[actor].enemy_state.svarog_captured_ally {
                    if self.units[victim].hp > 0 {
                        let base_bp = u64::from(self.effective_max_hp(victim))
                            .saturating_mul(u64::from(max_hp_ratio_bp));
                        // Temporarily restore targetability so strike resolves on the captured ally.
                        self.units[victim].departed = false;
                        self.notify_active_ability(actor);
                        self.begin_attack();
                        self.emit(EventKind::EnemyAttack, Some(actor), Some(victim));
                        self.enemy_action = Some(actor);
                        self.strike(
                            actor,
                            victim,
                            DamageKind::Direct,
                            Hit {
                                element: Element::Physical,
                                multiplier_bp: 10_000,
                                toughness: 0,
                                origin: None,
                                scale: DamageScale::FixedBase(base_bp),
                            },
                        );
                        self.finish_enemy_action();
                        if self.units[victim].hp > 0 {
                            if sp_hit_milli > 0 {
                                self.gain_energy(actor, victim, sp_hit_milli);
                            }
                            self.units[victim].departed = true;
                        } else {
                            self.units[actor].enemy_state.svarog_captured_ally = None;
                        }
                        self.resolve_follow_ups();
                    } else {
                        self.release_svarog_capture(actor, false);
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SvarogArmOverload => {
                self.notify_active_ability(actor);
                self.release_svarog_capture(actor, false);
                self.units[actor].enemy_state.enhanced_state = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SvarogArmSelfDestruct {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                if self.units[actor].hp > 0 {
                    self.confirm_defeat(actor, actor);
                }
                EnemyTurnFlow::EndTurn
            }
            EnemySkillAction::SvarogArmWait => {
                self.notify_active_ability(actor);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::XuanluYellowTwigBuff { attack_bp, turns } => {
                self.notify_active_ability(actor);
                let deer = self.enemies().find(|&unit| {
                    self.units[unit].hp > 0
                        && matches!(
                            &self.plan.units[unit].kit,
                            Kit::OfficialEnemy(other) if other.enemy_id == "2024010"
                        )
                });
                if let Some(deer) = deer {
                    let deer_turns = self.units[deer].normal_turns;
                    let st = &mut self.units[deer].enemy_state;
                    st.temp_attack_stacks = 1;
                    st.temp_attack_per_stack_bp = attack_bp;
                    st.temp_attack_expires_after_turn = deer_turns.saturating_add(turns);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::XuanluYellowTwigCounter => {
                self.notify_active_ability(actor);
                let st = &mut self.units[actor].enemy_state;
                st.counter_stance = true;
                st.counter_attack = Some(EnemyCounterSpec {
                    element: Element::Thunder,
                    multiplier_bp: 25_000,
                    sp_hit_milli: 10_000,
                });
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::XuanluFruitTwigGrow { is_final } => {
                self.notify_active_ability(actor);
                if is_final {
                    let deer = self.enemies().find(|&unit| {
                        self.units[unit].hp > 0
                            && matches!(
                                &self.plan.units[unit].kit,
                                Kit::OfficialEnemy(other) if other.enemy_id == "2024010"
                            )
                    });
                    if let Some(deer) = deer {
                        self.units[deer].enemy_state.xuanlu_can_use_ultra = true;
                        self.advance(deer, 10_000);
                    }
                }
                self.as_immortal_on_fruit_twig_acted();
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SamStingAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
                wind_shear_bp,
                wind_shear_turns,
            } => {
                // 幼蛰虫 prefers attacking an ally in 天敌 state.
                let predator_target = self.party_units().find(|&unit| {
                    self.can_enemy_target(unit) && self.units[unit].sam_predator_break_bp > 0
                });
                if let Some(target) =
                    predator_target.or_else(|| self.select_official_enemy_target(actor))
                {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        Some(EnemyOnHit::WindShearStacks {
                            stacks: 1,
                            scale: EnemyDotScale::Attack(wind_shear_bp),
                            base_chance_bp: 10_000,
                            turns: wind_shear_turns,
                            max_stacks: 5,
                        }),
                    );
                }
                self.grant_sam_death_instinct_from_sting(actor);
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ArgentiHonoredBuff {
                dmg_per_stack_bp,
                normal_stacks,
                soulfreed_stacks,
            } => {
                self.notify_active_ability(actor);
                let stacks = if self.units[actor].enemy_state.enhanced_state {
                    soulfreed_stacks
                } else {
                    normal_stacks
                };
                let target = self.units[actor]
                    .enemy_state
                    .summon_owner
                    .filter(|&owner| self.units[owner].hp > 0)
                    .or_else(|| {
                        self.enemies().find(|&unit| {
                            self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "3024010")
                        })
                    });
                if let Some(boss) = target {
                    let add = u32::from(stacks).saturating_mul(dmg_per_stack_bp);
                    let state = &mut self.units[boss].enemy_state;
                    state.enhanced_damage_bonus_bp =
                        state.enhanced_damage_bonus_bp.saturating_add(add);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(boss),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsKafkaWhisperOfDead {
                element,
                single_multiplier_bp,
                shocked_aoe_multiplier_bp,
                sp_hit_milli,
                shock_chance_bp,
                shock_turns,
                shock_dot_bp,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let had_shock = self.unit_has_shock(target);
                    self.resolve_official_enemy_ratio_split_single(
                        actor,
                        target,
                        element,
                        &[5_000, 5_000],
                        single_multiplier_bp,
                        sp_hit_milli,
                        Some(EnemyOnHit::Dot {
                            element: Element::Thunder,
                            scale: EnemyDotScale::Attack(shock_dot_bp),
                            base_chance_bp: shock_chance_bp,
                            turns: shock_turns,
                        }),
                    );
                    if had_shock && self.units[target].hp > 0 {
                        self.detonate_dots(actor, target, element, 10_000, Action::Skill);
                    }
                    let shocked_allies: Vec<_> = self
                        .allies()
                        .filter(|&unit| self.can_enemy_target(unit) && self.unit_has_shock(unit))
                        .collect();
                    if let Some(&primary) = shocked_allies.first() {
                        let hits: Vec<_> = shocked_allies
                            .iter()
                            .map(|&unit| (unit, shocked_aoe_multiplier_bp, 0))
                            .collect();
                        self.resolve_official_enemy_multi_hit(actor, primary, &hits, element, None);
                        for ally in shocked_allies {
                            if self.units[ally].hp > 0 && self.unit_has_shock(ally) {
                                self.detonate_dots(actor, ally, element, 10_000, Action::Skill);
                            }
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsKafkaPsychSuggestion {
                turns,
                damage_ratio_bp,
                chance_bp,
            } => {
                self.notify_active_ability(actor);
                let candidates: Vec<_> = self
                    .allies()
                    .filter(|&unit| {
                        self.can_enemy_target(unit) && !self.units[unit].as_kafka_suggestion
                    })
                    .take(2)
                    .collect();
                let mut applied_any = false;
                for ally in candidates {
                    if self.roll_status(actor, ally, chance_bp, false) {
                        self.units[ally].as_kafka_suggestion = true;
                        applied_any = true;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::Befog),
                            Some(actor),
                            Some(ally),
                        );
                    }
                }
                if applied_any && self.enemy_as_kafka_reveal_countdown.is_none() {
                    self.enemy_as_kafka_reveal_countdown = Some(SummonTurn {
                        name: "as_kafka_reveal",
                        speed_micros: 100 * 1_000_000,
                        gauge_quanta: GAUGE_FULL,
                        can_advance: false,
                        advanced_to_front: false,
                    });
                }
                let _ = (turns, damage_ratio_bp);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsImmortalRejuvenate {
                heal_boss_max_hp_bp,
            } => {
                self.notify_active_ability(actor);
                let heal_amount =
                    percentage_of(self.effective_max_hp(actor), heal_boss_max_hp_bp).max(1);
                let summons: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                    .collect();
                for summon in summons {
                    self.heal_unit(actor, summon, heal_amount);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsHoolaySoloDuel {
                element,
                multiplier_bp,
            } => {
                self.as_hoolay_enter_solo_duel(actor, element, multiplier_bp);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ArgentiSpeartipAttack {
                normal_multiplier_bp,
                soulfreed_multiplier_bp,
                sp_hit_milli,
            } => {
                let multiplier_bp = if self.units[actor].enemy_state.enhanced_state {
                    soulfreed_multiplier_bp
                } else {
                    normal_multiplier_bp
                };
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Physical,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ArgentiShieldBarrier => {
                self.notify_active_ability(actor);
                let soulfreed = self.units[actor].enemy_state.enhanced_state;
                let recipients: Vec<_> = if soulfreed {
                    self.enemies()
                        .filter(|&unit| self.units[unit].hp > 0)
                        .collect()
                } else {
                    self.units[actor]
                        .enemy_state
                        .summon_owner
                        .filter(|&owner| self.units[owner].hp > 0)
                        .or_else(|| {
                            self.enemies().find(|&unit| {
                                self.units[unit].hp > 0
                                    && self.is_official_enemy_id(unit, "3024010")
                            })
                        })
                        .into_iter()
                        .collect()
                };
                for recipient in recipients {
                    if !self.units[recipient].enemy_state.barrier_active {
                        self.units[recipient].enemy_state.barrier_active = true;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::Barrier),
                            Some(actor),
                            Some(recipient),
                        );
                    }
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SingleSplitAttack {
                element,
                multiplier_bp,
                splits,
                sp_hit_milli,
                on_hit,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_ratio_split_single(
                        actor,
                        target,
                        element,
                        splits,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::BlastSplitAttack {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                splits,
                sp_hit_milli,
                adjacent_sp_hit_milli,
                on_hit,
            } => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    );
                    self.resolve_official_enemy_split_blast(
                        actor, primary, &targets, element, splits,
                    );
                    if let Some(effect) = on_hit {
                        for (target, _, _) in targets {
                            if self.units[target].hp > 0 {
                                self.apply_enemy_on_hit_effect(actor, target, effect, false);
                            }
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AllSplitAttack {
                element,
                multiplier_bp,
                splits,
                sp_hit_milli,
                on_hit,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        primary,
                        &targets,
                        element,
                        splits,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                // Yanqing Skill06 clears Charge after firing.
                self.units[actor].enemy_state.enhanced_state = false;
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::DeathTombIdle => EnemyTurnFlow::EndTurn,
            EnemySkillAction::AquilaPartIdle => {
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            EnemySkillAction::AquilaCrowAction {
                single_bp,
                sp_hit_milli,
                temp_add,
                thunder_add,
            } => {
                let owner_phase = self.units[actor]
                    .enemy_state
                    .summon_owner
                    .map_or(1, |owner| self.units[owner].enemy_state.boss_phase);
                if owner_phase <= 1 {
                    self.notify_active_ability(actor);
                    if let Some(owner) = self.units[actor].enemy_state.summon_owner {
                        self.aquila_add_temperature(owner, temp_add);
                    }
                    self.finish_enemy_action();
                } else {
                    if let Some(owner) = self.units[actor].enemy_state.summon_owner {
                        self.aquila_add_thunder(owner, thunder_add);
                    }
                    if let Some(target) = self.select_official_enemy_target(actor) {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Thunder,
                            single_bp,
                            sp_hit_milli,
                            None,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::FlameReaverVesselIdle => {
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            EnemySkillAction::AntiCreatorPartAttack {
                element,
                mode,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                hate_gain_bp,
                delay_bp,
                sp_drain,
            } => {
                let on_hit = (delay_bp > 0).then_some(EnemyOnHit::ActionDelay {
                    base_chance_bp: 10_000,
                    delay_bp,
                });
                match mode {
                    0 => {
                        if let Some(target) = self.select_official_enemy_target(actor) {
                            self.resolve_official_enemy_single_hit(
                                actor,
                                target,
                                element,
                                main_multiplier_bp,
                                sp_hit_milli,
                                on_hit,
                            );
                        }
                    }
                    1 => {
                        if let Some(primary) = self.select_official_enemy_target(actor) {
                            let targets = self.blast_enemy_targets(
                                primary,
                                main_multiplier_bp,
                                adjacent_multiplier_bp,
                                sp_hit_milli,
                                sp_hit_milli,
                            );
                            self.resolve_official_enemy_multi_hit(
                                actor, primary, &targets, element, on_hit,
                            );
                        }
                    }
                    _ => {
                        let targets: Vec<_> = self
                            .party_units()
                            .filter(|&unit| self.can_enemy_target(unit))
                            .map(|unit| (unit, main_multiplier_bp, sp_hit_milli))
                            .collect();
                        if let Some(&(primary, _, _)) = targets.first() {
                            self.resolve_official_enemy_multi_hit(
                                actor, primary, &targets, element, on_hit,
                            );
                        }
                        if sp_drain > 0 && self.skill_points > 0 {
                            let next = self.skill_points.saturating_sub(sp_drain);
                            self.set_skill_points(actor, next);
                        }
                    }
                }
                if hate_gain_bp > 0
                    && let Some(owner) = self.units[actor].enemy_state.summon_owner
                    && self.units[owner].hp > 0
                {
                    self.anti_creator_add_hate(owner, hate_gain_bp);
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AntiCreatorPartCharge {
                is_logos,
                lock_count,
            } => {
                if let Some(owner) = self.units[actor].enemy_state.summon_owner
                    && self.units[owner].hp > 0
                {
                    if is_logos {
                        self.units[owner].enemy_state.anti_creator_part01_charge = true;
                        self.units[actor].enemy_state.anti_creator_part01_charge = true;
                    } else {
                        self.units[owner].enemy_state.anti_creator_part00_charge = true;
                        self.units[actor].enemy_state.anti_creator_part00_charge = true;
                    }
                    if lock_count > 0 {
                        let mut candidates: Vec<usize> = self
                            .party_units()
                            .filter(|&unit| self.can_enemy_target(unit))
                            .collect();
                        let mut locked = Vec::new();
                        for _ in 0..usize::from(lock_count) {
                            if candidates.is_empty() {
                                break;
                            }
                            let idx = self.rng.below(candidates.len() as u64) as usize;
                            locked.push(candidates.remove(idx));
                        }
                        self.units[owner]
                            .enemy_state
                            .anti_creator_part_locked_targets = locked;
                    }
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AntiCreatorPartRecover => {
                self.units[actor].enemy_state.anti_creator_part_broken = false;
                let full_hp = self.effective_max_hp(actor).max(1);
                self.restore_hp_unmodified(actor, actor, full_hp);
                if let Some(owner) = self.units[actor].enemy_state.summon_owner
                    && self.units[owner].hp > 0
                {
                    self.anti_creator_refresh_damage_reduction(owner);
                }
                EnemyTurnFlow::EndTurn
            }
            EnemySkillAction::PolluxArmBasic {
                multiplier_bp,
                sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Quantum,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::PolluxArmEmpoweredBlast {
                main_multiplier_bp,
                adjacent_multiplier_bp,
                decay_max_hp_bp,
                hp_threshold_bp,
                sp_hit_milli,
            } => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let blast = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        sp_hit_milli,
                    );
                    let mut normal_targets = Vec::new();
                    let mut decay_targets = Vec::new();
                    for (unit, mult, sp) in blast {
                        let max_hp = self.effective_max_hp(unit).max(1);
                        if self.units[unit].hp > percentage_of(max_hp, hp_threshold_bp) {
                            decay_targets.push((unit, sp));
                        } else {
                            normal_targets.push((unit, mult, sp));
                        }
                    }
                    if let Some(&(first, _, _)) = normal_targets.first() {
                        self.resolve_official_enemy_multi_hit(
                            actor,
                            first,
                            &normal_targets,
                            Element::Quantum,
                            None,
                        );
                    }
                    if !decay_targets.is_empty() {
                        if normal_targets.is_empty() {
                            self.notify_active_ability(actor);
                        }
                        for (unit, sp) in decay_targets {
                            self.deal_pollux_decay_damage(actor, unit, decay_max_hp_bp, false);
                            if self.units[unit].hp > 0 && sp > 0 {
                                self.gain_energy(actor, unit, sp);
                            }
                            self.units[unit].pollux_thirst_blood = true;
                        }
                        if normal_targets.is_empty() {
                            self.finish_enemy_action();
                            self.resolve_follow_ups();
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ApoliSproutStrike {
                element,
                multiplier_bp,
                sp_hit_milli,
                decay_threshold,
                phantom_turns,
                hp_drain_bp,
            } => {
                let target = self.units[actor]
                    .enemy_state
                    .locked_target
                    .filter(|&u| self.can_enemy_target(u))
                    .or_else(|| self.select_official_enemy_target(actor));
                if let Some(target) = target {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    let apoli_alive = self
                        .enemies()
                        .any(|u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "5034010"));
                    if self.units[target].hp > 0 {
                        self.apoli_apply_decay_stack(actor, target, decay_threshold, phantom_turns);
                        if apoli_alive && hp_drain_bp > 0 {
                            self.apply_prana_siphon(actor, target, hp_drain_bp, 2);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::ApoliSproutFeedforward {
                heal_ratio_bp,
                dmg_bonus_bp,
                dmg_turns,
                max_stacks,
            } => {
                let target_enemy = self
                    .enemies()
                    .find(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "5034010"))
                    .or_else(|| {
                        self.enemies()
                            .filter(|&u| self.units[u].hp > 0)
                            .min_by_key(|&u| self.units[u].hp)
                    });
                if let Some(ally_enemy) = target_enemy {
                    let heal = percentage_of(self.effective_max_hp(ally_enemy), heal_ratio_bp);
                    if heal > 0 {
                        self.restore_hp_unmodified(actor, ally_enemy, heal);
                    }
                    let expires = self.units[ally_enemy]
                        .normal_turns
                        .saturating_add(dmg_turns.max(1));
                    let state = &mut self.units[ally_enemy].enemy_state;
                    state.temp_damage_stacks =
                        state.temp_damage_stacks.saturating_add(1).min(max_stacks);
                    state.temp_damage_per_stack_bp = dmg_bonus_bp;
                    state.temp_damage_expires_after_turn =
                        state.temp_damage_expires_after_turn.max(expires);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(ally_enemy),
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::GuijiComedianStrike {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsFeixiaoSingleStrike {
                element,
                multiplier_bp,
                sp_hit_milli,
                weaken_chance_bp,
                weaken_bp,
                weaken_turns,
            } => {
                let on_hit = if weaken_chance_bp > 0 && weaken_bp > 0 && weaken_turns > 0 {
                    Some(EnemyOnHit::Debuff {
                        kind: EnemyDebuffKind::Weaken,
                        base_chance_bp: weaken_chance_bp,
                        magnitude_bp: weaken_bp,
                        turns: weaken_turns,
                    })
                } else {
                    None
                };
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                self.units[actor].enemy_state.extra_action_enabled = false;
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsFeixiaoEnhanceResonate { delay_ratio_bp } => {
                self.as_feixiao_enhance_resonate(actor, delay_ratio_bp);
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsFeixiaoChargeAllParts { delay_ratio_bp } => {
                self.as_feixiao_charge_all_parts(actor, delay_ratio_bp);
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsFeixiaoTempestUltimate {
                element,
                base_multiplier_bp,
                per_part_multiplier_bp,
                sp_hit_milli,
            } => {
                self.as_feixiao_tempest_ultimate(
                    actor,
                    element,
                    base_multiplier_bp,
                    per_part_multiplier_bp,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsFeixiaoWolfCurse {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.as_feixiao_wolf_curse(actor, element, multiplier_bp, sp_hit_milli);
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsFeixiaoPartAttack {
                part_kind,
                element,
                normal_mult_bp,
                resonant_mult_bp,
                blast,
                sp_hit_milli,
            } => {
                self.as_feixiao_part_attack(
                    actor,
                    part_kind,
                    element,
                    normal_mult_bp,
                    resonant_mult_bp,
                    blast,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsInstigatorSummonLotuses { phase2 } => {
                self.as_instigator_summon_lotuses(actor, phase2);
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsInstigatorSingleDelayTrigger {
                element,
                multiplier_bp,
                sp_hit_milli,
                delay_bp,
                trigger_destruction,
            } => {
                self.as_instigator_single_delay_trigger(
                    actor,
                    element,
                    multiplier_bp,
                    sp_hit_milli,
                    delay_bp,
                    trigger_destruction,
                );
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsInstigatorFormShiftAoe {
                element,
                multiplier_bp,
                sp_hit_milli,
                next_form,
            } => {
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let targets: Vec<_> = allies
                    .iter()
                    .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                self.units[actor].enemy_state.as_instigator_form = next_form;
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsInstigatorPhase2AllDelayTrigger {
                element,
                multiplier_bp,
                delay_bp,
            } => {
                self.as_instigator_phase2_all_delay_trigger(
                    actor,
                    element,
                    multiplier_bp,
                    delay_bp,
                );
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsInstigatorLockAllies => {
                self.as_instigator_lock_allies(actor);
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsInstigatorCalamityUltimate {
                element,
                low_mult_bp,
                high_mult_bp,
                sp_hit_milli,
            } => {
                self.as_instigator_calamity_ultimate(
                    actor,
                    element,
                    low_mult_bp,
                    high_mult_bp,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsInstigatorAbundanceDrain {
                energy_drain_milli,
                phase2,
            } => {
                self.as_instigator_abundance_lotus_act(actor, energy_drain_milli, phase2);
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsInstigatorDestructionPrana {
                prana_bp,
                prana_turns,
                base_chance_bp,
                sp_hit_milli,
            } => {
                self.as_instigator_destruction_lotus_act(
                    actor,
                    prana_bp,
                    prana_turns,
                    base_chance_bp,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::SparkleConOutputNodeAct { is_ally_node } => {
                self.sparkle_con_output_node_act(actor, is_ally_node);
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::EvilLotusBudBloom => {
                self.notify_active_ability(actor);
                let boss = self.enemies().find(|&unit| {
                    self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5024010")
                });
                if let Some(boss) = boss
                    && let Kit::OfficialEnemy(boss_kit) = &self.plan.units[boss].kit
                    && let EnemyPassiveKind::EvilLotusLaughStop {
                        smile_dmg_per_stack_bp,
                        smile_max_stacks,
                        ..
                    } = boss_kit.passive
                {
                    let state = &mut self.units[boss].enemy_state;
                    state.evil_lotus_smile_dmg_bp = smile_dmg_per_stack_bp;
                    state.evil_lotus_smile_stacks = state
                        .evil_lotus_smile_stacks
                        .saturating_add(1)
                        .min(smile_max_stacks);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(boss),
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsDoomsdayCoreRecover => {
                self.notify_active_ability(actor);
                self.as_doomsday_revive_parts(actor);
                EnemyTurnFlow::EndTurn
            }
            EnemySkillAction::AsDoomsdayRightHandAttack {
                multiplier_bp,
                sp_hit_milli,
                enchant_count,
            } => {
                self.notify_active_ability(actor);
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let targets: Vec<_> = allies
                    .iter()
                    .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Imaginary,
                        None,
                    );
                }
                if enchant_count > 0 {
                    for unit in allies.into_iter().take(usize::from(enchant_count)) {
                        if self.units[unit].hp > 0 {
                            self.as_doomsday_apply_enchant(actor, unit, false);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsDoomsdayLeftHandAttack {
                multiplier_bp,
                sp_hit_milli,
                inflict_enchant,
            } => {
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Quantum,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    if inflict_enchant && self.units[target].hp > 0 {
                        self.as_doomsday_apply_enchant(actor, target, true);
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsDoomsdayEngineBuff {
                target_right,
                target_left,
            } => {
                self.notify_active_ability(actor);
                let candidates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && ((target_right && self.is_official_enemy_id(unit, "8012146"))
                                || (target_left && self.is_official_enemy_id(unit, "8012147")))
                    })
                    .collect();
                for unit in candidates {
                    let lv = &mut self.units[unit].enemy_state.as_doomsday_enhance_level;
                    *lv = (*lv).saturating_add(1).min(2);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(unit),
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsDoomsdayEngineCurse => {
                self.notify_active_ability(actor);
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for unit in allies {
                    if self.units[unit].hp > 0 {
                        let quantum = self.rng.below(2) == 0;
                        self.as_doomsday_apply_enchant(actor, unit, quantum);
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsDoomsdayEngineSingle {
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let half = multiplier_bp / 2;
                    let half_sp = sp_hit_milli / 2;
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Quantum,
                        half,
                        half_sp,
                        None,
                    );
                    if self.units[target].hp > 0 {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Imaginary,
                            multiplier_bp - half,
                            sp_hit_milli - half_sp,
                            None,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsDoomsdayEngineCharge => {
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.as_doomsday_charged = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsDoomsdayEngineAoe {
                multiplier_bp,
                sp_hit_milli,
                inflict_curse,
            } => {
                self.notify_active_ability(actor);
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let half = multiplier_bp / 2;
                let half_sp = sp_hit_milli / 2;
                let q_targets: Vec<_> = allies.iter().map(|&u| (u, half, half_sp)).collect();
                if let Some(&(primary, _, _)) = q_targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &q_targets,
                        Element::Quantum,
                        None,
                    );
                }
                let i_targets: Vec<_> = allies
                    .iter()
                    .filter(|&&u| self.units[u].hp > 0)
                    .map(|&u| (u, multiplier_bp - half, sp_hit_milli - half_sp))
                    .collect();
                if let Some(&(primary, _, _)) = i_targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &i_targets,
                        Element::Imaginary,
                        None,
                    );
                }
                if inflict_curse {
                    for unit in allies {
                        if self.units[unit].hp > 0 {
                            let quantum = self.rng.below(2) == 0;
                            self.as_doomsday_apply_enchant(actor, unit, quantum);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsStarcrusherRadiantVenom {
                multiplier_bp,
                sp_hit_milli,
                entangle_delay_bp,
                entangle_dot_bp,
            } => {
                self.notify_active_ability(actor);
                let target = self
                    .random_party_target_matching(|battle, unit| {
                        battle.units[unit].entanglement.is_none()
                    })
                    .or_else(|| self.select_official_enemy_target(actor));
                if let Some(target) = target {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Quantum,
                        multiplier_bp,
                        sp_hit_milli,
                        Some(EnemyOnHit::Entanglement {
                            base_chance_bp: 10_000,
                            delay_bp: entangle_delay_bp,
                            damage_multiplier_bp: entangle_dot_bp,
                        }),
                    );
                }
                self.summon_specific_enemy(actor, "8022031", None);
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsStarcrusherCannibalism { growth_atk_bp } => {
                self.notify_active_ability(actor);
                if self.units[actor].enemy_state.as_starcrusher_eggs > 0 {
                    self.units[actor].enemy_state.as_starcrusher_eggs -= 1;
                }
                let minions: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && (self.is_official_enemy_id(unit, "8022031")
                                || self.is_official_enemy_id(unit, "8022021"))
                    })
                    .collect();
                for minion in minions {
                    let reached_max = {
                        let st = &mut self.units[minion].enemy_state;
                        let prev = st.as_starcrusher_growth_stacks;
                        st.as_starcrusher_growth_stacks = prev.saturating_add(1).min(3);
                        st.as_starcrusher_growth_atk_bp = growth_atk_bp;
                        st.attack_bonus_bp = u32::from(st.as_starcrusher_growth_stacks)
                            .saturating_mul(growth_atk_bp);
                        prev < 3 && st.as_starcrusher_growth_stacks == 3
                    };
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(minion),
                    );
                    if reached_max && self.is_official_enemy_id(minion, "8022021") {
                        self.shift_gauge(actor, minion, 0, true);
                    }
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsStarcrusherNestCharge {
                eggs_gain,
                next_turn_delay_ratio_bp,
            } => {
                self.notify_active_ability(actor);
                let max_eggs = match kit.passive {
                    EnemyPassiveKind::AsStarcrusherBoss { max_eggs, .. } => max_eggs,
                    _ => 7,
                };
                let state = &mut self.units[actor].enemy_state;
                state.as_starcrusher_charged = true;
                state.toughness_locked = true;
                state.as_starcrusher_eggs = state
                    .as_starcrusher_eggs
                    .saturating_add(eggs_gain)
                    .min(max_eggs);
                state.next_turn_delay_ratio_bp = Some(next_turn_delay_ratio_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::EndTurn
            }
            EnemySkillAction::AsStarcrusherCollapseAoe {
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.as_starcrusher_charged = false;
                self.units[actor].enemy_state.toughness_locked = false;
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let targets: Vec<_> = allies
                    .iter()
                    .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Quantum,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsStarcrusherGnawAttack {
                multiplier_bp,
                sp_hit_milli,
                entangle_delay_bp,
                entangle_dot_bp,
            } => {
                self.notify_active_ability(actor);
                let target = self
                    .random_party_target_matching(|battle, unit| {
                        battle.units[unit].entanglement.is_some()
                    })
                    .or_else(|| self.select_official_enemy_target(actor));
                if let Some(target) = target {
                    let already_entangled = self.units[target].entanglement.is_some();
                    let growth_maxed =
                        self.units[actor].enemy_state.as_starcrusher_growth_stacks >= 3;
                    let on_hit = if !already_entangled && growth_maxed {
                        Some(EnemyOnHit::Entanglement {
                            base_chance_bp: 10_000,
                            delay_bp: entangle_delay_bp,
                            damage_multiplier_bp: entangle_dot_bp,
                        })
                    } else {
                        None
                    };
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Quantum,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsStarcrusherLesserCharge => {
                self.notify_active_ability(actor);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsStarcrusherLesserDetonate {
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                outrage_turns,
            } => {
                self.notify_active_ability(actor);
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let mut targets = vec![(primary, main_multiplier_bp, sp_hit_milli)];
                    for adj in self.as_adjacent_allies(primary) {
                        targets.push((adj, adjacent_multiplier_bp, sp_hit_milli));
                    }
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Wind,
                        Some(EnemyOnHit::Outrage {
                            base_chance_bp: 10_000,
                            turns: outrage_turns,
                        }),
                    );
                }
                if self.units[actor].hp > 0 {
                    self.units[actor].hp = 0;
                    self.confirm_defeat(actor, actor);
                }
                EnemyTurnFlow::EndTurn
            }
            EnemySkillAction::AsCocoliaSingleWithExtra {
                element,
                multiplier_bp,
                sp_hit_milli,
                freeze_chance_bp,
                freeze_turns,
                freeze_dot_bp,
                imprison_chance_bp,
                imprison_delay_bp,
                imprison_slow_bp,
            } => {
                self.notify_active_ability(actor);
                let target = self
                    .random_party_target_matching(|battle, unit| {
                        battle.units[unit].as_cocolia_locked_by.is_none()
                    })
                    .or_else(|| self.select_official_enemy_target(actor));
                let on_hit = if freeze_chance_bp > 0 {
                    Some(EnemyOnHit::Freeze {
                        base_chance_bp: freeze_chance_bp,
                        damage_multiplier_bp: freeze_dot_bp,
                        turns: freeze_turns,
                    })
                } else if imprison_chance_bp > 0 {
                    Some(EnemyOnHit::Imprisonment {
                        base_chance_bp: imprison_chance_bp,
                        delay_bp: imprison_delay_bp,
                        slow_bp: u32::from(imprison_slow_bp),
                    })
                } else {
                    None
                };
                let bonus_bp = self.as_cocolia_freeze_dmg_bonus_bp(actor);
                let prev_bonus = self.units[actor].enemy_state.enhanced_damage_bonus_bp;
                self.units[actor].enemy_state.enhanced_damage_bonus_bp =
                    prev_bonus.saturating_add(bonus_bp);
                if let Some(target) = target {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                // 逃无可逃: extra-cast on every ally locked by an active unbroken Ice Edge.
                let locked_allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| {
                        self.can_enemy_target(unit)
                            && self.units[unit].as_cocolia_locked_by.is_some_and(|edge| {
                                self.units[edge].hp > 0 && self.units[edge].toughness > 0
                            })
                    })
                    .collect();
                for locked in locked_allies {
                    if self.units[locked].hp > 0 {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            locked,
                            element,
                            multiplier_bp,
                            sp_hit_milli,
                            on_hit,
                        );
                    }
                }
                self.units[actor].enemy_state.enhanced_damage_bonus_bp = prev_bonus;
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsCocoliaSummonIceEdges => {
                self.notify_active_ability(actor);
                self.as_cocolia_summon_ice_edges(actor);
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsCocoliaShatterBlast {
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                let primary = self
                    .random_party_target_matching(|battle, unit| battle.is_frozen(unit))
                    .or_else(|| self.select_official_enemy_target(actor));
                if let Some(primary) = primary {
                    let bonus_bp = self.as_cocolia_freeze_dmg_bonus_bp(actor);
                    let prev_bonus = self.units[actor].enemy_state.enhanced_damage_bonus_bp;
                    self.units[actor].enemy_state.enhanced_damage_bonus_bp =
                        prev_bonus.saturating_add(bonus_bp);
                    let adjs = self.as_adjacent_allies(primary);
                    let adj_was_frozen = adjs.iter().any(|&u| self.is_frozen(u));
                    let mut targets = vec![(primary, main_multiplier_bp, sp_hit_milli)];
                    for &adj in &adjs {
                        targets.push((adj, adjacent_multiplier_bp, sp_hit_milli));
                    }
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Ice,
                        None,
                    );
                    if self.units[primary].frozen.take().is_some() {
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Frozen),
                            Some(actor),
                            Some(primary),
                        );
                    }
                    if adj_was_frozen && self.units[primary].hp > 0 {
                        let repeat_targets: Vec<_> =
                            std::iter::once((primary, main_multiplier_bp, sp_hit_milli))
                                .chain(
                                    adjs.into_iter()
                                        .filter(|&u| self.units[u].hp > 0)
                                        .map(|u| (u, adjacent_multiplier_bp, sp_hit_milli)),
                                )
                                .collect();
                        self.resolve_official_enemy_multi_hit(
                            actor,
                            primary,
                            &repeat_targets,
                            Element::Ice,
                            None,
                        );
                    }
                    self.units[actor].enemy_state.enhanced_damage_bonus_bp = prev_bonus;
                }
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsCocoliaCharge { damage_bonus_bp } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.as_cocolia_charged = true;
                state.as_cocolia_charge_dmg_bp = damage_bonus_bp;
                state.enhanced_damage_bonus_bp = state
                    .enhanced_damage_bonus_bp
                    .saturating_add(damage_bonus_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::EndTurn
            }
            EnemySkillAction::AsCocoliaUltimateAoe {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                let bonus_bp = self.as_cocolia_freeze_dmg_bonus_bp(actor);
                let prev_bonus = self.units[actor].enemy_state.enhanced_damage_bonus_bp;
                self.units[actor].enemy_state.enhanced_damage_bonus_bp =
                    prev_bonus.saturating_add(bonus_bp);
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let targets: Vec<_> = allies
                    .iter()
                    .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                let state = &mut self.units[actor].enemy_state;
                let charge_bp = state.as_cocolia_charge_dmg_bp;
                state.as_cocolia_charged = false;
                state.as_cocolia_charge_dmg_bp = 0;
                state.enhanced_damage_bonus_bp = prev_bonus.saturating_sub(charge_bp);
                EnemyTurnFlow::EndTurn
            }
            EnemySkillAction::AsCocoliaGepardGuard { shield_ratio_bp } => {
                self.notify_active_ability(actor);
                let shield_amount = percentage_of(self.effective_max_hp(actor), shield_ratio_bp);
                let mates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0 && !self.units[unit].departed)
                    .collect();
                self.units[actor].enemy_state.as_cocolia_gepard_guard_active = true;
                for mate in mates {
                    if shield_amount > 0 {
                        self.apply_official_shield(actor, mate, shield_amount, 2, None);
                    }
                    if mate != actor {
                        self.units[mate].enemy_state.toughness_locked = true;
                    }
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsCocoliaGepardCounter {
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.counter_stance = true;
                state.counter_attack = Some(EnemyCounterSpec {
                    element: Element::Ice,
                    multiplier_bp,
                    sp_hit_milli,
                });
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }
            EnemySkillAction::AsCocoliaIceEdgeAoe {
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                let bonus_bp = self.as_cocolia_freeze_dmg_bonus_bp(actor);
                let prev_bonus = self.units[actor].enemy_state.enhanced_damage_bonus_bp;
                self.units[actor].enemy_state.enhanced_damage_bonus_bp =
                    prev_bonus.saturating_add(bonus_bp);
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let targets: Vec<_> = allies
                    .iter()
                    .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Ice,
                        None,
                    );
                }
                self.units[actor].enemy_state.enhanced_damage_bonus_bp = prev_bonus;
                EnemyTurnFlow::Continue
            }
        };
        if nikador_should_clear_glory {
            let war_armor_dr = match kit.passive {
                EnemyPassiveKind::NikadorBoss { dr_bp, .. } => dr_bp,
                _ => 0,
            };
            let state = &mut self.units[actor].enemy_state;
            let had_titan = state.nikador_titan_body_layers > 0;
            state.nikador_titan_body_layers = 0;
            state.nikador_glory_clear_pending = false;
            state.nikador_titan_imprison_this_action = false;
            state.enhanced_damage_bonus_bp = 0;
            state.damage_reduction_bp = if state.war_armor_layers > 0 {
                war_armor_dr
            } else {
                0
            };
            if had_titan {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
            self.clear_all_nikador_glory();
        }
        if self.units[actor].hp > 0 && self.units[actor].enemy_state.zandar_law_punishment_bp > 0 {
            let loss_bp = self.units[actor].enemy_state.zandar_law_punishment_bp;
            let loss = percentage_of(self.effective_max_hp(actor), loss_bp).max(1);
            let before = self.units[actor].hp;
            if before <= loss {
                self.units[actor].hp = 0;
                self.emit(
                    EventKind::HpSpent { amount: before },
                    Some(actor),
                    Some(actor),
                );
                self.confirm_defeat(actor, actor);
                return EnemyTurnFlow::EndTurn;
            } else {
                self.units[actor].hp = before - loss;
                self.emit(
                    EventKind::HpSpent { amount: loss },
                    Some(actor),
                    Some(actor),
                );
            }
        }
        if std::mem::take(&mut self.units[actor].enemy_state.death_end_turn_after_action) {
            return EnemyTurnFlow::EndTurn;
        }
        if matches!(kit.passive, EnemyPassiveKind::SamSecondaryCombustion { .. })
            && self.units[actor].enemy_state.enhanced_state
            && matches!(
                skill.action,
                EnemySkillAction::SingleAttack { .. } | EnemySkillAction::AllAttack { .. }
            )
            && let EnemyPassiveKind::SamSecondaryCombustion {
                self_hp_cost_bp, ..
            } = kit.passive
        {
            self.apply_sam_self_hp_cost(actor, self_hp_cost_bp);
        }
        if kit.passive == EnemyPassiveKind::HarpySwiftMonitor {
            let harpies: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].hp > 0
                        && matches!(
                            &self.plan.units[unit].kit,
                            Kit::OfficialEnemy(other)
                                if other.passive == EnemyPassiveKind::HarpySwiftMonitor
                        )
                })
                .collect();
            for harpy in harpies {
                self.units[harpy].enemy_state.harpy_skill_used = true;
            }
        }
        flow
    }

    pub(super) fn blast_enemy_targets(
        &self,
        primary: usize,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        main_sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
    ) -> Vec<(usize, u32, u32)> {
        let mut targets = vec![(primary, main_multiplier_bp, main_sp_hit_milli)];
        if primary < self.plan.ally_count {
            if let Some(left) = primary.checked_sub(1)
                && self.can_enemy_target(left)
            {
                targets.push((left, adjacent_multiplier_bp, adjacent_sp_hit_milli));
            }
            let right = primary + 1;
            if right < self.plan.ally_count && self.can_enemy_target(right) {
                targets.push((right, adjacent_multiplier_bp, adjacent_sp_hit_milli));
            }
        }
        targets
    }

    pub(super) fn count_enemy_passive_dot_targets(
        &self,
        kit: &OfficialEnemyKit,
        targets: &[usize],
    ) -> usize {
        match kit.passive {
            EnemyPassiveKind::SearingMelt { .. } => targets
                .iter()
                .filter(|&&unit| self.has_elemental_dot(unit, Element::Fire))
                .count(),
            EnemyPassiveKind::StormbringerWindBuff { .. } => targets
                .iter()
                .filter(|&&unit| self.has_elemental_dot(unit, Element::Wind))
                .count(),
            _ => 0,
        }
    }

    pub(super) fn apply_enemy_after_attack_passive(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        dot_hits: usize,
    ) {
        if self.units[actor].hp == 0 {
            return;
        }
        if matches!(
            kit.selector,
            EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Fragmentum(
                super::enemy::jarilo::fragmentum::Ai::SearingProwler
            )))
        ) {
            self.units[actor].enemy_state.aux_flag = false;
        }
        if dot_hits == 0 {
            return;
        }
        match kit.passive {
            EnemyPassiveKind::SearingMelt {
                damage_per_stack_bp,
                max_stacks,
                turns,
            } => {
                let expires = self.units[actor].normal_turns.saturating_add(turns);
                self.units[actor].enemy_state.add_temp_damage_stack(
                    damage_per_stack_bp,
                    max_stacks,
                    expires,
                );
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
            EnemyPassiveKind::StormbringerWindBuff {
                attack_per_stack_bp,
                max_stacks,
                turns,
            } => {
                let expires = self.units[actor].normal_turns.saturating_add(turns);
                for _ in 0..dot_hits {
                    self.units[actor].enemy_state.add_temp_attack_stack(
                        attack_per_stack_bp,
                        max_stacks,
                        expires,
                    );
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
            _ => {}
        }
    }

    pub(super) fn notify_enemies_ally_skill(&mut self, ally: usize) {
        if !self.can_enemy_target(ally) {
            return;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let is_monitor = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::MaleficApeGustoMonitor
            );
            if !is_monitor || self.units[enemy].enemy_state.aux_counter == 0 {
                continue;
            }
            let previous = self.units[enemy].enemy_state.locked_target;
            if previous == Some(ally) {
                continue;
            }
            self.units[enemy].enemy_state.locked_target = Some(ally);
            if let Some(old) = previous {
                self.emit(
                    EventKind::StatusExpired(StatusKind::TargetLock),
                    Some(enemy),
                    Some(old),
                );
            }
            self.emit(
                EventKind::StatusApplied(StatusKind::TargetLock),
                Some(enemy),
                Some(ally),
            );
        }
    }

    pub(super) fn notify_enemies_strong_reverberation(&mut self, ally: usize) {
        if !self.can_enemy_target(ally) {
            return;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0
                || self.units[enemy].toughness == 0
                || self.is_crowd_controlled(enemy)
            {
                continue;
            }
            let is_envoy = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::EnvoySoulLock
            );
            if !is_envoy || self.units[enemy].enemy_state.aux_flag {
                continue;
            }
            let state = &mut self.units[enemy].enemy_state;
            state.aux_flag = true;
            state.locked_target = Some(ally);
            state.extra_action_enabled = false;
            self.emit(
                EventKind::StatusApplied(StatusKind::TargetLock),
                Some(enemy),
                Some(ally),
            );
        }
    }

    #[expect(clippy::too_many_lines)]
    pub(super) fn expire_official_enemy_buffs(&mut self, actor: usize) {
        self.dispatch_enemy_expire_buffs(actor);
        let turns = self.units[actor].normal_turns;
        let is_grizzly = matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(kit)
                if matches!(
                    kit.selector,
                    EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Automaton(super::enemy::jarilo::automaton::Ai::AutomatonGrizzly)))
                )
        );
        let state = &mut self.units[actor].enemy_state;
        if state.command_mark_cd > 0 {
            state.command_mark_cd = state.command_mark_cd.saturating_sub(1);
        }
        let mut expired = false;
        if state.temp_attack_stacks > 0 && state.temp_attack_expires_after_turn <= turns {
            state.temp_attack_stacks = 0;
            state.temp_attack_per_stack_bp = 0;
            expired = true;
        }
        if state.temp_damage_stacks > 0 && state.temp_damage_expires_after_turn <= turns {
            state.temp_damage_stacks = 0;
            state.temp_damage_per_stack_bp = 0;
            if is_grizzly {
                state.enhanced_state = false;
            }
            expired = true;
        }
        let before_len = state.dispellable_buffs.len();
        state.dispellable_buffs.retain(|buff| match *buff {
            EnemyBuffKind::VagrantInspire {
                expires_after_turn, ..
            }
            | EnemyBuffKind::MaskFocusAttack {
                expires_after_turn, ..
            }
            | EnemyBuffKind::RockRebelSpeed {
                expires_after_turn, ..
            } => expires_after_turn > turns,
            EnemyBuffKind::Rebirth
            | EnemyBuffKind::RebirthAccelerate { .. }
            | EnemyBuffKind::ValkyrieWrath
            | EnemyBuffKind::ScholarPreach { .. }
            | EnemyBuffKind::FastAction
            | EnemyBuffKind::ZandarPotentialRealized { .. }
            | EnemyBuffKind::ZandarPermanentFastAction => true,
        });
        if state.dispellable_buffs.len() < before_len {
            expired = true;
        }
        let mut vuln_expired = false;
        if state.temp_vulnerability_bp > 0 && state.temp_vulnerability_expires_after_turn <= turns {
            state.temp_vulnerability_bp = 0;
            state.temp_vulnerability_expires_after_turn = 0;
            vuln_expired = true;
        }
        if state.temp_element_res_expires_after_turn > 0
            && state.temp_element_res_expires_after_turn <= turns
        {
            state.temp_element_res_delta_bp = [0; Element::COUNT];
            state.temp_element_res_expires_after_turn = 0;
        }
        if vuln_expired {
            self.emit(
                EventKind::StatusExpired(StatusKind::Vulnerability),
                Some(actor),
                Some(actor),
            );
        }
        let passive = match &self.plan.units[actor].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => EnemyPassiveKind::None,
        };
        match passive {
            EnemyPassiveKind::JuvenileStingSplit { .. }
            | EnemyPassiveKind::SamJuvenileSting { .. } => {
                self.units[actor].enemy_state.aux_flag = false;
                if self.units[actor].enemy_state.speed_bonus_micros > 0
                    && self.units[actor].normal_turns
                        >= self.units[actor]
                            .enemy_state
                            .temp_defense_expires_after_turn
                {
                    self.units[actor].enemy_state.speed_bonus_micros = 0;
                }
            }
            EnemyPassiveKind::WarArmor { dr_bp, .. } => {
                let state = &mut self.units[actor].enemy_state;
                let max_layers = state.effective_war_armor_max();
                if max_layers > 0 && state.war_armor_layers < max_layers {
                    state.war_armor_layers = max_layers;
                    state.damage_reduction_bp = dr_bp;
                    state.war_armor_broken_this_attack = false;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
            }
            EnemyPassiveKind::NikadorBoss {
                dr_bp, titan_dr_bp, ..
            } => {
                let state = &mut self.units[actor].enemy_state;
                let max_layers = state.effective_war_armor_max();
                if max_layers > 0 && state.war_armor_layers < max_layers {
                    state.war_armor_layers = max_layers;
                    state.damage_reduction_bp = if state.nikador_titan_body_layers > 0 {
                        titan_dr_bp.max(dr_bp)
                    } else {
                        dr_bp
                    };
                    state.war_armor_broken_this_attack = false;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
            }
            EnemyPassiveKind::JudgeOfOblivionPassive { .. } => {
                let state = &mut self.units[actor].enemy_state;
                if state.judge_of_oblivion_charge01_turns > 0 {
                    state.judge_of_oblivion_charge01_turns -= 1;
                    if state.judge_of_oblivion_charge01_turns == 0 {
                        state.judge_of_oblivion_charge01_target = None;
                        state.judge_of_oblivion_attack_flag = 0;
                        state.speed_ratio_bonus_bp = 0;
                        self.emit(
                            EventKind::StatusExpired(StatusKind::SpeedUp),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
            }
            _ => {}
        }
        let consumed_fast_action = if self.units[actor].hp > 0 {
            if let Some(pos) = self.units[actor]
                .enemy_state
                .dispellable_buffs
                .iter()
                .position(|buff| matches!(buff, EnemyBuffKind::FastAction))
            {
                self.units[actor].enemy_state.dispellable_buffs.remove(pos);
                expired = true;
                true
            } else if self.units[actor]
                .enemy_state
                .dispellable_buffs
                .iter()
                .any(|buff| matches!(buff, EnemyBuffKind::ZandarPermanentFastAction))
            {
                if self.units[actor].enemy_state.zandar_in_fast_action_turn {
                    self.units[actor].enemy_state.zandar_in_fast_action_turn = false;
                    false
                } else {
                    self.units[actor].enemy_state.zandar_in_fast_action_turn = true;
                    true
                }
            } else {
                false
            }
        } else {
            false
        };
        let state = &self.units[actor].enemy_state;
        if expired
            && !state.enhanced_state
            && state.total_attack_bonus_bp() == 0
            && state.total_damage_bonus_bp() == 0
            && state.dispellable_buffs.is_empty()
        {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        if consumed_fast_action {
            self.advance_ally_immediate(actor, actor);
        }
    }

    pub(super) fn is_official_enemy_id(&self, unit: usize, enemy_id: &str) -> bool {
        matches!(
            &self.plan.units[unit].kit,
            Kit::OfficialEnemy(kit) if kit.enemy_id == enemy_id
        )
    }

    pub(super) fn link_supporting_fire(&mut self, actor: usize) {
        let preferred: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != actor
                    && self.units[unit].hp > 0
                    && !self.is_official_enemy_id(unit, "1002030")
                    && self.units[unit].enemy_state.supported_by.is_empty()
            })
            .collect();
        let candidates = if !preferred.is_empty() {
            preferred
        } else {
            self.enemies()
                .filter(|&unit| {
                    unit != actor
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.supported_by.is_empty()
                })
                .collect()
        };
        if let Some(&chosen) = candidates.get(self.random_index(candidates.len())) {
            let supporters = &mut self.units[chosen].enemy_state.supported_by;
            if !supporters.contains(&actor) {
                supporters.push(actor);
            }
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(chosen),
            );
        }
    }

    fn clear_supporting_fire_from(&mut self, supporter: usize) {
        let enemies: Vec<_> = self.enemies().collect();
        let mut removed_any = false;
        for unit in enemies {
            let before = self.units[unit].enemy_state.supported_by.len();
            self.units[unit]
                .enemy_state
                .supported_by
                .retain(|&id| id != supporter);
            if self.units[unit].enemy_state.supported_by.len() < before {
                removed_any = true;
            }
        }
        if removed_any {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(supporter),
                Some(supporter),
            );
        }
    }

    pub(super) fn trigger_supporting_fire(&mut self, attacker: usize, primary_target: usize) {
        if self.enemy_turn != Some(attacker) || !self.enemies().contains(&attacker) {
            return;
        }
        if !self.can_enemy_target(primary_target) {
            return;
        }
        let supporters = self.units[attacker].enemy_state.supported_by.clone();
        for supporter in supporters {
            if !self.can_enemy_target(primary_target) {
                break;
            }
            if self.units[supporter].hp == 0
                || self.units[supporter].toughness == 0
                || self.is_crowd_controlled(supporter)
            {
                continue;
            }
            let spec = match &self.plan.units[supporter].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::SupportingFire {
                        element,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    } => Some((
                        element,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    )),
                    _ => None,
                },
                _ => None,
            };
            let Some((
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
            )) = spec
            else {
                continue;
            };
            self.units[attacker]
                .enemy_state
                .supported_by
                .retain(|&id| id != supporter);
            let targets = self.blast_enemy_targets(
                primary_target,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
            );
            self.resolve_official_enemy_multi_hit(
                supporter,
                primary_target,
                &targets,
                element,
                None,
            );
        }
    }

    pub(super) fn on_official_enemy_turn_start(&mut self, actor: usize) {
        if let Some(caster) = self.units[actor].enemy_state.rock_rebel_dizzy_caster.take()
            && self.units[caster].hp > 0
            && !self.units[caster].enemy_state.enhanced_state
            && self.units[caster].toughness > 0
            && !self.is_crowd_controlled(caster)
        {
            let sweep = match &self.plan.units[caster].kit {
                Kit::OfficialEnemy(kit) => {
                    kit.skills.first().and_then(|skill| match skill.action {
                        EnemySkillAction::Erxiang(super::enemy::erxiang::Skill::ElitesA(
                            super::enemy::erxiang::elites_a::Skill::RockRebelSweep {
                                element,
                                multiplier_bp,
                                sp_hit_milli,
                                ..
                            },
                        )) => Some((element, multiplier_bp, sp_hit_milli)),
                        _ => None,
                    })
                }
                _ => None,
            };
            if let Some((element, multiplier_bp, sp_hit_milli)) = sweep {
                let from_right = self.rng.below(2) == 1;
                self.resolve_rock_rebel_sweep(
                    caster,
                    from_right,
                    element,
                    multiplier_bp,
                    sp_hit_milli,
                );
            }
        }
        let is_magical = matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::MagicalTroupeWeather { .. })
        );
        if is_magical && self.units[actor].enemy_state.enhanced_state {
            // MMonster_W5_Magical_00_Passive_ChangeToRain: OnPhase1 reverts Sun -> Rain.
            let state = &mut self.units[actor].enemy_state;
            state.enhanced_state = false;
            state.aux_flag = false;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        // Expire Ebon Deer Skill07 (蕉覆) DEF buff & Weakness Lock at turn start.
        if self.units[actor].enemy_state.temp_defense_bonus_bp > 0
            && self.units[actor].normal_turns
                >= self.units[actor]
                    .enemy_state
                    .temp_defense_expires_after_turn
        {
            let state = &mut self.units[actor].enemy_state;
            state.temp_defense_bonus_bp = 0;
            state.temp_defense_expires_after_turn = 0;
            if !state.yanqing_sword_formation_active {
                state.toughness_locked = false;
            }
        }
        // Hoolay SkillP03 (听我孤嚎，群狼追从): periodically summon Borisin wolves when < 5 enemies.
        if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
            && let EnemyPassiveKind::HoolayWarhead { wolf_delay_bp, .. } = kit.passive
            && self.units[actor].hp > 0
        {
            if self.units[actor].enemy_state.hoolay_summon_cd == 0 {
                let living_enemies = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                if living_enemies < 5 {
                    self.summon_hoolay_wolves(actor, wolf_delay_bp);
                    self.units[actor].enemy_state.hoolay_summon_cd = 2;
                }
            } else {
                self.units[actor].enemy_state.hoolay_summon_cd = self.units[actor]
                    .enemy_state
                    .hoolay_summon_cd
                    .saturating_sub(1);
            }
        }
        self.as_immortal_on_enemy_turn_start(actor);
    }

    pub(super) fn on_official_enemy_turn_end(&mut self, actor: usize) {
        if self.units[actor].enemy_state.svarog_arm_summon_cd > 0 {
            self.units[actor].enemy_state.svarog_arm_summon_cd -= 1;
        }
        // Reset Kafka Pursuit follow-up trigger budget at the end of Kafka's turn.
        if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit {
            match kit.passive {
                EnemyPassiveKind::KafkaPursuit {
                    max_triggers_per_turn,
                    ..
                } => {
                    self.units[actor].enemy_state.kafka_pursuit_charges = max_triggers_per_turn;
                }
                EnemyPassiveKind::AsKafkaDominator { .. } => {
                    self.units[actor].enemy_state.kafka_pursuit_charges = 1;
                }
                EnemyPassiveKind::AsHoolayAlpha { .. } => {
                    self.as_hoolay_on_turn_end(actor);
                }
                _ => {}
            }
        }
        let is_peacock = matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::PalettePeacock { .. })
        );
        if is_peacock
            && self.units[actor].hp > 0
            && self.units[actor].toughness > 0
            && self.units[actor].enemy_state.peacock_colorful
            && self.units[actor].enemy_state.peacock_pigments.is_empty()
        {
            // MMonster_W5_Peacock_00_SkillP01_Colorful: OnPhase2 -> if CurrentColorSlotIndex == 0, exit Colorful -> Colorless.
            let state = &mut self.units[actor].enemy_state;
            state.peacock_colorful = false;
            state.min_toughness_one = true;
            state.extra_action_enabled = false;
            state.dynamic_weaknesses = [false; Element::COUNT];
            state.dynamic_res_delta_bp = [0; Element::COUNT];
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        let is_civilian_mech = matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(kit)
                if matches!(kit.passive, EnemyPassiveKind::CivilianMechFoeMalfunction { .. })
        );
        if is_civilian_mech
            && self.units[actor].hp > 0
            && self.units[actor].enemy_state.enhanced_state
            && (self.units[actor].toughness == 0 || self.is_crowd_controlled(actor))
        {
            // Monster_W3_Clock_03_Initiate_02: OnActionEnd removes Charge if CC'd/Broken.
            let state = &mut self.units[actor].enemy_state;
            state.enhanced_state = false;
            state.aux_flag = false;
            state.aux_counter = 0;
            state.ai_flag = 1;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        if let Some(delay_ratio_bp) = self.units[actor]
            .enemy_state
            .next_turn_delay_ratio_bp
            .take()
            && self.units[actor].hp > 0
        {
            let gauge = u64::try_from(u128::from(GAUGE_FULL) * u128::from(delay_ratio_bp) / 10_000)
                .unwrap_or(GAUGE_FULL);
            self.units[actor].gauge_quanta = gauge;
        }
    }

    pub(super) fn on_enemy_aha_instant_start(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let spec = match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::RockRebelElation {
                        charge_punchline,
                        charge_vuln_bp,
                        charge_vuln_turns,
                    } => Some((charge_punchline, charge_vuln_bp, charge_vuln_turns)),
                    _ => None,
                },
                _ => None,
            };
            let Some((charge_punchline, charge_vuln_bp, charge_vuln_turns)) = spec else {
                continue;
            };
            // MModifier_Monster_W4_Claymore_02_Status: OnListenElationTimeStart -> gain 狂奏 (Elation).
            self.units[enemy].enemy_state.aux_flag = true;
            // MModifier_Monster_W4_Claymore_02_Skill03_Aim: OnListenElationTimeStart -> cancel charge,
            // grant 10 Punchline, apply +40% Vulnerability for 2 turns, restore OneMorePerTurn & AIFlag = 2.
            if self.units[enemy].enemy_state.enhanced_state {
                let expires_after_turn = self.units[enemy]
                    .normal_turns
                    .saturating_add(charge_vuln_turns);
                let state = &mut self.units[enemy].enemy_state;
                state.enhanced_state = false;
                state.ai_flag = 2;
                state.extra_action_enabled = true;
                state.temp_vulnerability_bp = charge_vuln_bp;
                state.temp_vulnerability_expires_after_turn = expires_after_turn;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(enemy),
                    Some(enemy),
                );
                self.emit(
                    EventKind::StatusApplied(StatusKind::Vulnerability),
                    Some(enemy),
                    Some(enemy),
                );
                self.grant_punchline_from_enemy(enemy, charge_punchline);
            }
        }
    }

    pub(super) fn resolve_rock_rebel_sweep(
        &mut self,
        actor: usize,
        from_right: bool,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    ) {
        let living: Vec<_> = self
            .party_units()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let targets: Vec<_> = if from_right {
            living
                .into_iter()
                .rev()
                .take(3)
                .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                .collect()
        } else {
            living
                .into_iter()
                .take(3)
                .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                .collect()
        };
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
        }
    }

    pub(super) fn resolve_peacock_color_followup(
        &mut self,
        actor: usize,
        targets: &[usize],
        pigment: Element,
    ) {
        let (extra_mult_bp, diff_bonus_bp) = match &self.plan.units[actor].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::PalettePeacock {
                    color_extra_multiplier_bp,
                    color_diff_dmg_bonus_bp,
                    ..
                } => (color_extra_multiplier_bp, color_diff_dmg_bonus_bp),
                _ => return,
            },
            _ => return,
        };
        for &target in targets {
            if self.units[actor].hp == 0 || self.units[target].hp == 0 {
                continue;
            }
            let mismatch = self.plan.units[target]
                .combat_type
                .is_none_or(|kind| kind.element != pigment);
            if mismatch {
                self.units[actor].enemy_state.enhanced_damage_bonus_bp = self.units[actor]
                    .enemy_state
                    .enhanced_damage_bonus_bp
                    .saturating_add(diff_bonus_bp);
            }
            self.strike(
                actor,
                target,
                DamageKind::Additional,
                Hit {
                    element: pigment,
                    multiplier_bp: extra_mult_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            if mismatch {
                self.units[actor].enemy_state.enhanced_damage_bonus_bp = self.units[actor]
                    .enemy_state
                    .enhanced_damage_bonus_bp
                    .saturating_sub(diff_bonus_bp);
            }
        }
    }

    pub(super) fn notify_enemies_elation_skill_used(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp > 0 {
                self.switch_magical_troupe_to_sun(enemy, true);
            }
        }
    }

    fn switch_magical_troupe_to_sun(&mut self, enemy: usize, apply_delay: bool) {
        let (sun_punchline, sun_self_delay_bp) = match &self.plan.units[enemy].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::MagicalTroupeWeather {
                    sun_punchline,
                    sun_self_delay_bp,
                    ..
                } => (sun_punchline, sun_self_delay_bp),
                _ => return,
            },
            _ => return,
        };
        let state = &mut self.units[enemy].enemy_state;
        if state.enhanced_state || state.aux_flag {
            return;
        }
        state.enhanced_state = true;
        state.aux_flag = true;
        self.emit(
            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
            Some(enemy),
            Some(enemy),
        );
        if sun_punchline > 0 {
            self.add_punchline(enemy, sun_punchline);
        }
        if apply_delay && self.units[enemy].hp > 0 && sun_self_delay_bp > 0 {
            self.delay_action(enemy, enemy, sun_self_delay_bp);
        }
    }

    #[expect(clippy::too_many_lines)]
    pub(super) fn on_official_enemy_allow_action(&mut self, actor: usize, kit: &OfficialEnemyKit) {
        if self.dispatch_enemy_allow_action(actor, kit) {
            return;
        }
        if self.units[actor]
            .enemy_state
            .stealth_break_vuln_pending_clear
        {
            self.units[actor]
                .enemy_state
                .stealth_break_vuln_pending_clear = false;
            let had_vuln = self.units[actor].enemy_state.incoming_vulnerability_bp > 0;
            self.units[actor].enemy_state.incoming_vulnerability_bp = 0;
            if had_vuln {
                self.emit(
                    EventKind::StatusExpired(StatusKind::Vulnerability),
                    Some(actor),
                    Some(actor),
                );
            }
        }
        if matches!(
            kit.selector,
            EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Fragmentum(
                super::enemy::jarilo::fragmentum::Ai::FrigidProwler
            )))
        ) {
            self.remove_debuff(actor, actor, DebuffKind::DefenseDown);
        }
        if matches!(kit.passive, EnemyPassiveKind::SanctionRate { .. })
            && self.units[actor].enemy_state.aux_flag
            && !self.units[actor].enemy_state.enhanced_state
            && self.units[actor].toughness > 0
            && !self.is_crowd_controlled(actor)
        {
            self.units[actor].enemy_state.aux_flag = false;
            self.enter_sanction_mode(actor);
        }
        if matches!(
            kit.selector,
            EnemyActionSelector::Elite(EliteAiKind::Amphoreus(
                super::enemy::amphoreus::Ai::Minions(super::enemy::amphoreus::minions::Ai::Scholar)
            ))
        ) {
            self.clear_scholar_preach_from(actor);
        }
        if matches!(kit.passive, EnemyPassiveKind::AventurineBoss { .. })
            && self.units[actor].enemy_state.aventurine_gamble_active
        {
            self.resolve_aventurine_gamble(actor);
        }
        let zandar_heal_bp = self.units[actor]
            .enemy_state
            .dispellable_buffs
            .iter()
            .find_map(|buff| match *buff {
                EnemyBuffKind::ZandarPotentialRealized {
                    turn_start_heal_bp, ..
                } => Some(turn_start_heal_bp),
                _ => None,
            })
            .unwrap_or(0);
        if zandar_heal_bp > 0 && self.units[actor].hp > 0 {
            let heal = percentage_of(self.effective_max_hp(actor), zandar_heal_bp);
            if heal > 0 {
                self.restore_hp_unmodified(actor, actor, heal);
            }
        }
        if matches!(kit.passive, EnemyPassiveKind::ApoliFallenBlood { .. }) {
            let allies: Vec<_> = self.allies().collect();
            for ally in allies {
                if self.units[ally].apoli_phantom_turns > 0 {
                    self.units[ally].apoli_phantom_turns -= 1;
                    if self.units[ally].apoli_phantom_turns == 0 {
                        self.units[ally].departed = false;
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Imprisoned),
                            Some(actor),
                            Some(ally),
                        );
                    }
                }
            }
        }
        if matches!(kit.passive, EnemyPassiveKind::JudgeOfOblivionPassive { .. })
            && self.units[actor]
                .enemy_state
                .judge_of_oblivion_charge01_turns
                > 0
        {
            let target_alive = self.units[actor]
                .enemy_state
                .judge_of_oblivion_charge01_target
                .is_some_and(|unit| self.can_enemy_target(unit));
            if target_alive {
                let state = &mut self.units[actor].enemy_state;
                let next = state.judge_of_oblivion_next_attack_flag;
                state.judge_of_oblivion_attack_flag = next;
                state.judge_of_oblivion_next_attack_flag = if next == 1 { 2 } else { 1 };
            } else {
                let state = &mut self.units[actor].enemy_state;
                state.judge_of_oblivion_charge01_turns = 0;
                state.judge_of_oblivion_charge01_target = None;
                state.judge_of_oblivion_attack_flag = 0;
                state.speed_ratio_bonus_bp = 0;
            }
        }
        if matches!(kit.passive, EnemyPassiveKind::StarcrusherCarapace { .. })
            && self.units[actor].enemy_state.enhanced_state
        {
            // 【增殖】 lasts until Starcrusher Swarm King's next action.
            let state = &mut self.units[actor].enemy_state;
            state.enhanced_state = false;
            state.damage_reduction_bp = 0;
            state.aux_flag = false;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        if let EnemyPassiveKind::AsStarcrusherBoss {
            turn_end_eggs,
            max_eggs,
            ..
        } = kit.passive
            && self.units[actor].hp > 0
            && self.units[actor].toughness > 0
        {
            let state = &mut self.units[actor].enemy_state;
            state.as_starcrusher_eggs = state
                .as_starcrusher_eggs
                .saturating_add(turn_end_eggs)
                .min(max_eggs);
        }
        if let EnemyPassiveKind::JuvenileStingSplit {
            split_delay_ratio_bp,
            ..
        }
        | EnemyPassiveKind::SamJuvenileSting {
            split_delay_ratio_bp,
            ..
        } = kit.passive
            && self.units[actor].hp > 0
            && self.units[actor].toughness > 0
            && !self.is_crowd_controlled(actor)
        {
            let state = &mut self.units[actor].enemy_state;
            if state.aux_counter > 0 {
                state.aux_counter -= 1;
            }
            if state.aux_counter == 0 {
                let break_recover = state.aux_flag;
                let living_enemies = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                if living_enemies < 5 && !break_recover {
                    self.units[actor].enemy_state.aux_counter = 2;
                    if matches!(kit.passive, EnemyPassiveKind::SamJuvenileSting { .. }) {
                        self.summon_specific_enemy(actor, "8022012", Some(split_delay_ratio_bp));
                    } else {
                        self.summon_official_enemies(actor, 1, false, &[split_delay_ratio_bp]);
                    }
                } else {
                    self.units[actor].enemy_state.aux_counter = 1;
                }
            }
        }
    }

    pub(super) fn activate_dormant_summon(
        &mut self,
        actor: usize,
        slot: usize,
        inherit_current_hp: bool,
        delay_ratio_bp: Option<u32>,
    ) {
        let caster_hp = self.units[actor].hp;
        let plan = &self.plan.units[slot];
        let max_hp = plan.stats.hp;
        let spawn_hp = if inherit_current_hp {
            caster_hp.min(max_hp).max(1)
        } else {
            max_hp
        };
        let max_toughness = plan.kit.max_toughness();
        let delay_bp = delay_ratio_bp
            .filter(|&bp| bp > 0)
            .unwrap_or_else(|| plan.kit.initial_delay_ratio_bp());
        let initial_gauge = u64::try_from(u128::from(GAUGE_FULL) * u128::from(delay_bp) / 10_000)
            .unwrap_or(GAUGE_FULL);
        let mut runtime = match &plan.kit {
            Kit::OfficialEnemy(kit) => kit.init_runtime_state(),
            _ => Default::default(),
        };
        let has_initial_buffs = !runtime.dispellable_buffs.is_empty();
        runtime.dormant_summon = true;
        runtime.summon_owner = Some(actor);
        let state = &mut self.units[slot];
        state.hp = spawn_hp;
        state.toughness = max_toughness;
        state.gauge_quanta = initial_gauge;
        state.departed = false;
        state.advanced_to_front = false;
        state.frozen = None;
        state.debuffs.clear();
        state.skill_dots.clear();
        state.break_dots.clear();
        state.shocks.clear();
        state.entanglement = None;
        state.enemy_state = runtime;
        if has_initial_buffs {
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(slot),
                Some(slot),
            );
        }
        // 8033020 「灯塔」 OnListenCharacterCreate: any enemy spawned while Beacon is in Charge
        // inherits Protect_Weakness (toughness_locked) and Enhanced DR matching current Honor layers.
        if let Some((beacon, layers, dr_per_layer_bp)) = self.active_beacon_charge() {
            let _ = beacon;
            self.units[slot].enemy_state.toughness_locked = true;
            self.units[slot].enemy_state.beacon_enhanced_dr_bp =
                u32::from(layers).saturating_mul(dr_per_layer_bp);
        }
        // 8024011 PassiveSkill01 传衍信息素: whenever a Swarm bug is spawned while True Sting is alive,
        // all living Swarm units gain +1 stack of +8% DMG dealt (only 1 Pheromone aura active).
        let spawned_is_swarm = matches!(
            &self.plan.units[slot].kit,
            Kit::OfficialEnemy(other)
                if matches!(other.enemy_id.as_str(), "8022010" | "8022020" | "8022030")
        );
        if spawned_is_swarm {
            self.trigger_true_sting_pheromone();
        }
    }

    pub(super) fn enemy_damage_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    ) {
        if self.units[target].hp == 0 {
            return;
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
        if self.units[target].hp > 0 && sp_hit_milli > 0 {
            self.gain_energy(actor, target, sp_hit_milli);
        }
    }

    pub(super) fn random_party_target_matching<F>(&mut self, mut predicate: F) -> Option<usize>
    where
        F: FnMut(&Self, usize) -> bool,
    {
        let candidates: Vec<_> = self
            .party_units()
            .filter(|&unit| self.can_enemy_target(unit) && predicate(self, unit))
            .collect();
        if candidates.is_empty() {
            return None;
        }
        let idx = self.random_index(candidates.len());
        Some(candidates[idx])
    }

    pub(super) fn eater_dirty_hp_ratio_bp(&self, target: usize) -> u32 {
        self.enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .filter_map(|unit| self.units[unit].enemy_state.eater_devour)
            .filter(|devour| devour.victim == target && devour.max_count > 0)
            .map(|devour| {
                devour.dirty_hp_ratio_bp * u32::from(devour.count) / u32::from(devour.max_count)
            })
            .fold(0, u32::saturating_add)
    }

    pub(super) fn eater_stolen_attack_from(&self, target: usize) -> u32 {
        self.enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .filter_map(|unit| self.units[unit].enemy_state.eater_devour)
            .filter(|devour| devour.victim == target && devour.max_count > 0)
            .map(|devour| devour.stolen_atk * u32::from(devour.count) / u32::from(devour.max_count))
            .fold(0, u32::saturating_add)
    }

    fn is_ally_devoured_by_eater(&self, target: usize) -> bool {
        self.enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .any(|unit| {
                self.units[unit]
                    .enemy_state
                    .eater_devour
                    .is_some_and(|devour| devour.victim == target)
            })
    }

    fn has_eater_devour_target(&self, actor: usize) -> bool {
        if let Some(taunter) = self.taunted_enemy_source(actor) {
            return self.allies().contains(&taunter)
                && self.can_enemy_target(taunter)
                && !self.is_ally_devoured_by_eater(taunter);
        }
        self.allies()
            .any(|unit| self.can_enemy_target(unit) && !self.is_ally_devoured_by_eater(unit))
    }

    pub(super) fn select_eater_devour_target(&mut self, actor: usize) -> Option<usize> {
        // Skill02 AllowEnemyServant=Forbidden, excludes allies already holding Ate.
        if let Some(taunter) = self.taunted_enemy_source(actor) {
            if self.allies().contains(&taunter)
                && self.can_enemy_target(taunter)
                && !self.is_ally_devoured_by_eater(taunter)
            {
                return Some(taunter);
            }
            return None;
        }
        let candidates: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit) && !self.is_ally_devoured_by_eater(unit))
            .collect();
        if candidates.is_empty() {
            return None;
        }
        let idx = self.random_index(candidates.len());
        Some(candidates[idx])
    }

    fn release_eater_devour(&mut self, eater: usize, reward_recipient: Option<usize>) {
        let Some(devour) = self.units[eater].enemy_state.eater_devour.take() else {
            return;
        };
        self.units[eater].enemy_state.attack_bonus_bp = 0;
        self.units[eater].enemy_state.ai_flag = 1;
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(eater),
            Some(eater),
        );
        self.emit(
            EventKind::StatusExpired(StatusKind::PranaSiphon),
            Some(eater),
            Some(devour.victim),
        );
        if self.units[devour.victim].hp > 0 && devour.count > 0 && devour.max_count > 0 {
            let remaining_ratio_bp =
                devour.dirty_hp_ratio_bp * u32::from(devour.count) / u32::from(devour.max_count);
            let heal = percentage_of(self.effective_max_hp(devour.victim), remaining_ratio_bp);
            if heal > 0 {
                self.restore_hp_unmodified(eater, devour.victim, heal);
            }
        }
        if let Some(recipient) = reward_recipient
            && self.units[recipient].hp > 0
            && self.is_party_unit(recipient)
        {
            let flat_atk = percentage_of(devour.stolen_atk, devour.return_atk_ratio_bp);
            if flat_atk > 0 {
                self.apply_ally_buff_with_id(
                    eater,
                    recipient,
                    super::support::AllyBuffKind::AttackFlat,
                    flat_atk,
                    devour.return_atk_turns,
                    Some("eater_rumination_atk"),
                );
            }
        }
    }

    fn on_eater_attacked_by_ally(&mut self, eater: usize, attacker: usize) {
        let Some(mut devour) = self.units[eater].enemy_state.eater_devour else {
            return;
        };
        if devour.count == 0 || devour.max_count == 0 {
            return;
        }
        devour.count -= 1;
        let new_atk_buff_bp =
            devour.atk_buff_bp * u32::from(devour.count) / u32::from(devour.max_count);
        self.units[eater].enemy_state.eater_devour = Some(devour);
        self.units[eater].enemy_state.attack_bonus_bp = new_atk_buff_bp;
        // Restore 1/max_count of DirtyHP to victim.
        if self.units[devour.victim].hp > 0 {
            let step_ratio_bp = devour.dirty_hp_ratio_bp / u32::from(devour.max_count);
            let base_max = self.plan.units[devour.victim].stats.hp;
            let heal = percentage_of(base_max, step_ratio_bp);
            if heal > 0 {
                self.restore_hp_unmodified(eater, devour.victim, heal);
            }
        }
        if devour.count == 0 {
            let recipient = self.memosprite_owner(attacker).unwrap_or(attacker);
            self.release_eater_devour(eater, Some(recipient));
        }
    }

    fn active_beacon_charge(&self) -> Option<(usize, u8, u32)> {
        for enemy in self.enemies() {
            if self.units[enemy].hp == 0 || !self.units[enemy].enemy_state.enhanced_state {
                continue;
            }
            let layers = self.units[enemy].enemy_state.beacon_honor_layers;
            if layers == 0 {
                continue;
            }
            if let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit
                && let EnemyPassiveKind::W4ClaymoreBeacon {
                    dr_per_layer_bp, ..
                } = kit.passive
            {
                return Some((enemy, layers, dr_per_layer_bp));
            }
        }
        None
    }

    pub(super) fn sync_beacon_charge_buffs(&mut self, beacon: usize) {
        let dr_per_layer_bp = match &self.plan.units[beacon].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::W4ClaymoreBeacon {
                    dr_per_layer_bp, ..
                } => dr_per_layer_bp,
                _ => return,
            },
            _ => return,
        };
        let layers = self.units[beacon].enemy_state.beacon_honor_layers;
        let dr_bp = u32::from(layers).saturating_mul(dr_per_layer_bp);
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp > 0 {
                self.units[enemy].enemy_state.toughness_locked = layers > 0;
                self.units[enemy].enemy_state.beacon_enhanced_dr_bp = dr_bp;
            }
        }
    }

    pub(super) fn clear_beacon_charge_state(&mut self, beacon: usize) {
        let had_charge = self.units[beacon].enemy_state.enhanced_state
            || self.units[beacon].enemy_state.beacon_honor_layers > 0;
        self.units[beacon].enemy_state.enhanced_state = false;
        self.units[beacon].enemy_state.beacon_honor_layers = 0;
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            self.units[enemy].enemy_state.toughness_locked = false;
            self.units[enemy].enemy_state.beacon_enhanced_dr_bp = 0;
        }
        if had_charge {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(beacon),
                Some(beacon),
            );
        }
    }

    fn clear_beacon_effects_if_source(&mut self, dead_enemy: usize) {
        if matches!(
            &self.plan.units[dead_enemy].kit,
            Kit::OfficialEnemy(kit)
                if matches!(kit.passive, EnemyPassiveKind::W4ClaymoreBeacon { .. })
        ) {
            self.clear_beacon_charge_state(dead_enemy);
        }
    }

    fn on_beacon_attacked_by_ally(&mut self, beacon: usize) {
        if self.units[beacon].hp == 0
            || !self.units[beacon].enemy_state.enhanced_state
            || self.units[beacon].enemy_state.beacon_honor_layers == 0
        {
            return;
        }
        let (defeated_vuln_bp, defeated_turns, self_delay_bp) = match &self.plan.units[beacon].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::W4ClaymoreBeacon {
                    defeated_vuln_bp,
                    defeated_turns,
                    self_delay_bp,
                    ..
                } => (defeated_vuln_bp, defeated_turns, self_delay_bp),
                _ => return,
            },
            _ => return,
        };
        self.units[beacon].enemy_state.beacon_honor_layers -= 1;
        if self.units[beacon].enemy_state.beacon_honor_layers > 0 {
            self.sync_beacon_charge_buffs(beacon);
            return;
        }
        // Honor reached 0 -> SkillP01_InsertAbility:
        // Dispel control debuffs on self, reset AIFlag=1, delay self 50%, clear Charge/Enhanced/Protect_Weakness,
        // and apply Defeated (+100% Vulnerability, 2 turns) to all living enemies.
        self.units[beacon].frozen = None;
        self.units[beacon].entanglement = None;
        self.units[beacon]
            .debuffs
            .retain(|status| !status.kind.is_control());
        self.units[beacon].enemy_state.ai_flag = 1;
        self.clear_beacon_charge_state(beacon);
        if self_delay_bp > 0 {
            self.delay_action(beacon, beacon, self_delay_bp);
        }
        let living_enemies: Vec<_> = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for enemy in living_enemies {
            self.apply_vulnerability(beacon, enemy, defeated_vuln_bp, defeated_turns);
        }
    }

    fn notify_beacon_enemy_attacked_party(&mut self) {
        let beacons: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.enhanced_state
                    && !self.units[unit].enemy_state.beacon_in_skill04
                    && self.units[unit].enemy_state.beacon_honor_layers > 0
                    && self.units[unit].enemy_state.beacon_honor_layers
                        < self.units[unit].enemy_state.beacon_max_honor_layers
            })
            .collect();
        for beacon in beacons {
            self.units[beacon].enemy_state.beacon_honor_layers = self.units[beacon]
                .enemy_state
                .beacon_honor_layers
                .saturating_add(1)
                .min(self.units[beacon].enemy_state.beacon_max_honor_layers);
            self.sync_beacon_charge_buffs(beacon);
        }
    }

    fn spawn_xp_elite_split_clones(
        &mut self,
        dead_enemy: usize,
        clone_enemy_id: &str,
        hp_ratio_bp: u32,
        stance_ratio_bp: u32,
        delays_bp: [u32; 2],
        punchline_gain: u32,
    ) {
        let living = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .count();
        let to_spawn = 2_usize.min(5_usize.saturating_sub(living));
        let owner_root = self.units[dead_enemy]
            .enemy_state
            .summon_owner
            .unwrap_or(dead_enemy);
        let owner_prefix = format!("{}:summon:", self.plan.units[owner_root].id);
        let candidates: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != dead_enemy
                    && self.units[unit].enemy_state.dormant_summon
                    && self.units[unit].hp == 0
                    && self.plan.units[unit].id.starts_with(&owner_prefix)
                    && self.is_official_enemy_id(unit, clone_enemy_id)
            })
            .take(to_spawn)
            .collect();
        for (spawn_idx, slot) in candidates.into_iter().enumerate() {
            let delay_bp = delays_bp[spawn_idx];
            self.activate_dormant_summon(dead_enemy, slot, false, Some(delay_bp));
            self.units[slot].enemy_state.summon_owner = Some(owner_root);
            // InitHP_LV1/LV2: LoseHPByRatio(1 - hp_ratio), ReduceStanceRatio(1 - stance_ratio), AIFlag = 7.
            let max_hp = self.plan.units[slot].stats.hp;
            let init_hp = percentage_of(max_hp, hp_ratio_bp).max(1);
            let max_tough = self.plan.units[slot].kit.max_toughness();
            let init_tough =
                u16::try_from(u32::from(max_tough) * stance_ratio_bp / 10_000).unwrap_or(max_tough);
            self.units[slot].hp = init_hp;
            self.units[slot].toughness = init_tough.max(1);
            self.units[slot].enemy_state.ai_flag = 7;
        }
        if punchline_gain > 0 {
            self.grant_punchline_from_enemy(dead_enemy, punchline_gain);
        }
    }

    pub(super) fn summon_official_enemies(
        &mut self,
        actor: usize,
        count: u8,
        inherit_current_hp: bool,
        delay_ratios_bp: &[u32],
    ) {
        let living = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .count();
        let to_spawn = usize::from(count).min(5_usize.saturating_sub(living));
        let owner_root = self.units[actor].enemy_state.summon_owner.unwrap_or(actor);
        let owner_prefix = format!("{}:summon:", self.plan.units[owner_root].id);
        let candidates: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != actor
                    && self.units[unit].enemy_state.dormant_summon
                    && self.units[unit].hp == 0
                    && self.plan.units[unit].id.starts_with(&owner_prefix)
            })
            .take(to_spawn)
            .collect();
        for (spawn_idx, slot) in candidates.into_iter().enumerate() {
            let delay_ratio_bp = delay_ratios_bp.get(spawn_idx).copied();
            self.activate_dormant_summon(actor, slot, inherit_current_hp, delay_ratio_bp);
        }
    }

    pub(super) fn summon_team_leader_grunts(
        &mut self,
        actor: usize,
        grunt_a_delay_bp: u32,
        grunt_b_delay_bp: u32,
        damage_per_stack_bp: u32,
    ) {
        // 8033010 Skill05 团建: summons 1x 8032010 (0.5 AV), 1x 8032020 (1.0 AV), and a 50/50 3rd grunt
        // (8032020 @ 1.0 AV or 8032010 @ 0.5 AV), up to the 5-enemy field cap.
        let third_is_security = self.random_index(2) == 0;
        let desired = [
            ("8032010", grunt_a_delay_bp),
            ("8032020", grunt_b_delay_bp),
            if third_is_security {
                ("8032020", grunt_b_delay_bp)
            } else {
                ("8032010", grunt_a_delay_bp)
            },
        ];
        for (enemy_id, delay_bp) in desired {
            let living = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .count();
            if living >= 5 {
                break;
            }
            let slot = self
                .enemies()
                .find(|&unit| {
                    unit != actor
                        && self.units[unit].enemy_state.dormant_summon
                        && self.units[unit].hp == 0
                        && self.is_official_enemy_id(unit, enemy_id)
                })
                .or_else(|| {
                    self.enemies().find(|&unit| {
                        unit != actor
                            && self.units[unit].enemy_state.dormant_summon
                            && self.units[unit].hp == 0
                    })
                });
            if let Some(slot) = slot {
                self.activate_dormant_summon(actor, slot, false, Some(delay_bp));
            }
        }
        // Grant 1 Performance Point (Monster_Company_Coin) to all living IPC Grunt teammates without one.
        let grunts: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != actor
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.performance_points == 0
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit)
                            if matches!(
                                kit.passive,
                                EnemyPassiveKind::PerformancePoint { max_stacks: 1, .. }
                            )
                    )
            })
            .collect();
        for grunt in grunts {
            let state = &mut self.units[grunt].enemy_state;
            state.performance_points = 1;
            state.performance_point_damage_bp = damage_per_stack_bp;
            state.performance_point_transferred = false;
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(grunt),
            );
        }
    }

    pub(super) fn resolve_team_leader_appraisal(&mut self, actor: usize) {
        let (damage_per_stack_bp, max_stacks) = match &self.plan.units[actor].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::PerformancePoint {
                    damage_per_stack_bp,
                    max_stacks,
                } => (damage_per_stack_bp, max_stacks),
                _ => return,
            },
            _ => return,
        };
        let donors: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != actor
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.performance_points > 0
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit)
                            if matches!(
                                kit.passive,
                                EnemyPassiveKind::PerformancePoint { max_stacks: 1, .. }
                            )
                    )
            })
            .collect();
        let mut absorbed = 0_u8;
        for donor in donors {
            let donor_state = &mut self.units[donor].enemy_state;
            donor_state.performance_points = 0;
            donor_state.performance_point_damage_bp = 0;
            absorbed = absorbed.saturating_add(1);
            if !donor_state.enhanced_state && donor_state.total_damage_bonus_bp() == 0 {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(donor),
                );
            }
        }
        if absorbed > 0 {
            let state = &mut self.units[actor].enemy_state;
            state.performance_points = state
                .performance_points
                .saturating_add(absorbed)
                .min(max_stacks);
            state.performance_point_damage_bp = damage_per_stack_bp;
            state.performance_point_transferred = false;
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
    }

    pub(super) fn refresh_shape_shifter_draining_hit(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 || !self.units[enemy].enemy_state.enhanced_state {
                continue;
            }
            let is_draining = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, EnemyPassiveKind::DrainingHit { .. })
            );
            if !is_draining {
                continue;
            }
            let any_rebirth_teammate = self.enemies().any(|unit| {
                unit != enemy
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.has_rebirth()
            });
            if !any_rebirth_teammate {
                self.units[enemy].enemy_state.enhanced_state = false;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(enemy),
                    Some(enemy),
                );
            }
        }
    }

    fn grant_ally_performance_points(
        &mut self,
        source: usize,
        recipient: usize,
        stacks: u8,
        per_stack_bp: u32,
    ) {
        if stacks == 0 || self.units[recipient].hp == 0 || !self.allies().contains(&recipient) {
            return;
        }
        let state = &mut self.units[recipient];
        state.ipc_performance_points = state.ipc_performance_points.saturating_add(stacks).min(3);
        state.ipc_performance_point_bp = per_stack_bp;
        state.ipc_performance_points_gained_in_attack = state
            .ipc_performance_points_gained_in_attack
            .saturating_add(stacks)
            .min(3);
        self.emit(
            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
            Some(source),
            Some(recipient),
        );
    }

    pub(super) fn consume_ally_performance_points_after_attack(&mut self, actor: usize) {
        let state = &mut self.units[actor];
        let carry_over = std::mem::take(&mut state.ipc_performance_points_gained_in_attack).min(3);
        if state.ipc_performance_points == 0 {
            return;
        }
        if carry_over > 0 {
            state.ipc_performance_points = carry_over;
        } else {
            state.ipc_performance_points = 0;
            state.ipc_performance_point_bp = 0;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
    }

    pub(super) fn begin_ally_corrosion_attack(&mut self, actor: usize) {
        let state = &mut self.units[actor];
        state.corrosion_attack_hit_targets.clear();
        if state.corrosion_strongth_active {
            state.corrosion_strongth_triggered_in_attack = true;
        }
    }

    pub(super) fn finish_ally_corrosion_attack(&mut self, actor: usize) {
        if self.units[actor].corrosion_strongth_triggered_in_attack {
            self.units[actor].corrosion_strongth_active = false;
            self.units[actor].corrosion_strongth_triggered_in_attack = false;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        let hit_count = self.units[actor].corrosion_attack_hit_targets.len() as u32;
        self.units[actor].corrosion_attack_hit_targets.clear();
        if hit_count > 0 && self.units[actor].hp > 0 && self.units[actor].corrosion_rally_bp > 0 {
            let max_hp = self.effective_max_hp(actor);
            let current_hp = self.units[actor].hp;
            let rally_hp = percentage_of(max_hp, self.units[actor].corrosion_rally_bp);
            let gap_hp = rally_hp.saturating_sub(current_hp);
            if gap_hp > 0 {
                let per_target_bp = self.units[actor].corrosion_heal_per_target_bp;
                let heal_ratio_bp = hit_count.saturating_mul(per_target_bp).min(10_000);
                let raw_heal = percentage_of(gap_hp, heal_ratio_bp).min(gap_hp);
                if raw_heal > 0 {
                    self.heal_unit(actor, actor, raw_heal);
                }
            }
        }
        if self.units[actor].hp > 0 && self.units[actor].deadlock_owner.is_some() {
            self.units[actor].deadlock_powerup_stacks =
                self.units[actor].deadlock_powerup_stacks.saturating_add(1);
        }
    }

    pub(super) fn apply_black_tide_corrosion(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        hp_before: &[(usize, u32)],
    ) {
        let EnemyPassiveKind::BlackTideCorrosion {
            transfer_ratio_bp,
            heal_per_target_bp,
            strongth_damage_bonus_bp,
        } = kit.passive
        else {
            return;
        };
        self.apply_corrosion_with_params(
            actor,
            hp_before,
            transfer_ratio_bp,
            heal_per_target_bp,
            strongth_damage_bonus_bp,
        );
    }

    pub(super) fn apply_corrosion_with_params(
        &mut self,
        actor: usize,
        hp_before: &[(usize, u32)],
        transfer_ratio_bp: u32,
        heal_per_target_bp: u32,
        strongth_damage_bonus_bp: u32,
    ) {
        for &(target, before_hp) in hp_before {
            let after_hp = self.units[target].hp;
            if after_hp == 0 || after_hp >= before_hp {
                continue;
            }
            let max_hp = self.effective_max_hp(target);
            if max_hp == 0 {
                continue;
            }
            let before_bp =
                u32::try_from(u64::from(before_hp) * 10_000 / u64::from(max_hp)).unwrap_or(10_000);
            let after_bp =
                u32::try_from(u64::from(after_hp) * 10_000 / u64::from(max_hp)).unwrap_or(10_000);
            if after_bp >= before_bp {
                continue;
            }
            let keep_bp = 10_000_u32.saturating_sub(transfer_ratio_bp);
            let state = &mut self.units[target];
            let new_rally_bp = if state.corrosion_rally_bp > 0 {
                let loss_bp = before_bp - after_bp;
                let drop_bp = u32::try_from(u64::from(keep_bp) * u64::from(loss_bp) / 10_000)
                    .unwrap_or(loss_bp);
                state
                    .corrosion_rally_bp
                    .saturating_sub(drop_bp)
                    .max(after_bp.saturating_add(1))
                    .min(10_000)
            } else {
                let blended = (u64::from(keep_bp) * u64::from(after_bp)
                    + u64::from(transfer_ratio_bp) * u64::from(before_bp))
                    / 10_000;
                u32::try_from(blended)
                    .unwrap_or(10_000)
                    .max(after_bp.saturating_add(1))
                    .min(10_000)
            };
            state.corrosion_rally_bp = new_rally_bp;
            state.corrosion_heal_per_target_bp = heal_per_target_bp;
            state.corrosion_strongth_bonus_bp = strongth_damage_bonus_bp;
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(actor),
                Some(target),
            );
        }
    }

    pub(super) fn count_ally_buffs(&self, unit: usize) -> usize {
        let state = &self.units[unit];
        let mut count = state.ally_buffs.len() + state.shields.len() + state.heals_over_time.len();
        if state.attack_bonus.is_some() {
            count += 1;
        }
        if state.invigoration.is_some() {
            count += 1;
        }
        if state.scholar_fire_damage_bp > 0 {
            count += 1;
        }
        if state.deadlock_win_bonus_bp > 0 {
            count += 1;
        }
        if state.corrosion_strongth_active {
            count += 1;
        }
        count
    }

    pub(super) fn finish_claymore_deadlock(&mut self, claymore: usize, party_won: bool) {
        let had_deadlock = self.units[claymore].enemy_state.deadlock_target.is_some();
        if !had_deadlock {
            return;
        }
        let target = self.units[claymore].enemy_state.deadlock_target.take();
        let win_bonus_bp = self.units[claymore].enemy_state.deadlock_win_bonus_bp;
        let enemy_state = &mut self.units[claymore].enemy_state;
        enemy_state.deadlock_hp_remaining = 0;
        enemy_state.deadlock_dr_bp = 0;
        enemy_state.deadlock_powerup_bp = 0;
        enemy_state.deadlock_win_bonus_bp = 0;
        enemy_state.speed_ratio_bonus_bp = 0;
        enemy_state.temp_damage_stacks = 0;
        enemy_state.temp_damage_per_stack_bp = 0;
        enemy_state.enhanced_state = false;
        if party_won {
            enemy_state.ai_flag = 1;
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(claymore),
            Some(claymore),
        );
        if let Some(ally) = target
            && self.units[ally].deadlock_owner == Some(claymore)
        {
            self.units[ally].deadlock_owner = None;
            self.units[ally].deadlock_speed_bp = 0;
            self.units[ally].deadlock_powerup_stacks = 0;
            self.units[ally].deadlock_powerup_bp = 0;
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(claymore),
                Some(ally),
            );
        }
        if party_won && win_bonus_bp > 0 {
            let party: Vec<_> = self
                .party_units()
                .filter(|&unit| self.units[unit].hp > 0)
                .collect();
            for ally in party {
                let expires = self.units[ally].normal_turns.saturating_add(2);
                self.units[ally].deadlock_win_bonus_bp = win_bonus_bp;
                self.units[ally].deadlock_win_expires_after_turn = expires;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(claymore),
                    Some(ally),
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_griffin_heat_death(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        hit_splits_bp: &[u16],
        sp_hit_milli: u32,
        rally_detonate_ratio_bp: u32,
    ) {
        let targets: Vec<_> = self
            .party_units()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        if targets.is_empty() {
            return;
        }
        let shielded: Vec<_> = targets
            .iter()
            .map(|&target| (target, self.shield_amount(target) > 0))
            .collect();
        for &target in &targets {
            if let Some(rules) = self.mechanics(target) {
                rules.on_enemy_targeted(self, target);
            }
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(
            EventKind::EnemyAttack,
            Some(actor),
            targets.first().copied(),
        );
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                for &target in &targets {
                    mechanics.before_enemy_attack_seen(self, owner, target);
                }
            }
        }
        let mut energy_totals = vec![0_u32; targets.len()];
        for (hit_idx, &split_bp) in hit_splits_bp.iter().enumerate() {
            let hit_mult = u32::try_from(u64::from(multiplier_bp) * u64::from(split_bp) / 10_000)
                .unwrap_or(multiplier_bp);
            let hit_sp = u32::try_from(u64::from(sp_hit_milli) * u64::from(split_bp) / 10_000)
                .unwrap_or(sp_hit_milli);
            for (idx, &target) in targets.iter().enumerate() {
                if self.units[target].hp == 0 {
                    continue;
                }
                let scale = if hit_idx == 0 && self.units[target].corrosion_rally_bp > 0 {
                    let max_hp = self.effective_max_hp(target);
                    let cur_bp = if max_hp > 0 {
                        u32::try_from(u64::from(self.units[target].hp) * 10_000 / u64::from(max_hp))
                            .unwrap_or(10_000)
                    } else {
                        10_000
                    };
                    let excess_bp = self.units[target].corrosion_rally_bp.saturating_sub(cur_bp);
                    let flat_extra = u64::from(percentage_of(
                        percentage_of(max_hp, excess_bp),
                        rally_detonate_ratio_bp,
                    ));
                    if flat_extra > 0 {
                        DamageScale::AttackAndMaxHp {
                            max_hp_bp: 0,
                            flat_base_bp: flat_extra.saturating_mul(10_000),
                        }
                    } else {
                        DamageScale::Attack
                    }
                } else {
                    DamageScale::Attack
                };
                self.strike(
                    actor,
                    target,
                    DamageKind::Direct,
                    Hit {
                        element,
                        multiplier_bp: hit_mult,
                        toughness: 0,
                        origin: None,
                        scale,
                    },
                );
                energy_totals[idx] = energy_totals[idx].saturating_add(hit_sp);
            }
        }
        for &target in &targets {
            self.on_ally_attacked_by_enemy(target);
            self.apply_enemy_post_hit_effects(actor, target, None);
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        for (idx, &target) in targets.iter().enumerate() {
            let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
            let gain = energy_totals[idx];
            if self.units[energy_recipient].hp > 0 && gain > 0 {
                self.gain_energy(actor, energy_recipient, gain);
            }
        }
        for (target, was_shielded) in shielded {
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
    }

    fn trigger_griffin_shadow_followups(&mut self, griffin: usize) {
        let shadows: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.shadow_archer
                    && self.units[unit].enemy_state.summon_owner == Some(griffin)
            })
            .collect();
        for shadow in shadows {
            if self.units[shadow].hp == 0 {
                continue;
            }
            let is_broken = self.units[shadow].toughness == 0;
            let is_controlled = self.units[shadow].frozen.is_some()
                || self.units[shadow].entanglement.is_some()
                || self.units[shadow]
                    .debuffs
                    .iter()
                    .any(|d| d.kind.is_control());
            if is_broken || is_controlled {
                // Monster_W4_Shooter_01_Skill01_Abort: dispels control & exits Break state
                self.units[shadow].frozen = None;
                self.units[shadow].entanglement = None;
                self.units[shadow].debuffs.retain(|d| !d.kind.is_control());
                if is_broken {
                    let max_t = self.plan.units[shadow].kit.max_toughness();
                    self.units[shadow].toughness = max_t;
                }
                continue;
            }
            // Monster_W4_Shooter_01_Skill01_Phase02_Insert:
            // +10 Energy to all living allies, then 1-hit AoE 250% Physical + Corrosion
            let Kit::OfficialEnemy(shadow_kit) = self.plan.units[shadow].kit.clone() else {
                continue;
            };
            let party: Vec<_> = self
                .party_units()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect();
            for ally in &party {
                let recipient = self.memosprite_owner(*ally).unwrap_or(*ally);
                if self.units[recipient].hp > 0 {
                    self.restore_energy_flat(shadow, recipient, 10_000);
                }
            }
            if let Some(first_skill) = shadow_kit.skills.first()
                && let EnemySkillAction::Amphoreus(super::enemy::amphoreus::Skill::ElitesA(
                    super::enemy::amphoreus::elites_a::Skill::AllAttackWithCorrosion {
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                    },
                )) = first_skill.action
            {
                let targets: Vec<_> = party
                    .iter()
                    .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let hp_before: Vec<_> = party
                        .iter()
                        .map(|&unit| (unit, self.units[unit].hp))
                        .collect();
                    self.resolve_official_enemy_multi_hit(shadow, primary, &targets, element, None);
                    self.apply_black_tide_corrosion(shadow, &shadow_kit, &hp_before);
                }
            }
        }
    }

    pub(super) fn unicorn_summon_weakened(
        &mut self,
        actor: usize,
        max_to_summon: u8,
        weak_hp_ratio_bp: u32,
        weak_def_down_bp: u32,
        weak_delay_bp: u32,
        self_hp_loss_bp: u32,
    ) {
        let count_avail = self.units[actor].enemy_state.unicorn_summon_count;
        let attempts = usize::from(max_to_summon.min(count_avail));
        let owner_root = self.units[actor].enemy_state.summon_owner.unwrap_or(actor);
        let owner_prefix = format!("{}:summon:", self.plan.units[owner_root].id);
        for _ in 0..attempts {
            let living_teammates = self
                .enemies()
                .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                .count();
            if living_teammates < 4
                && let Some(slot) = self.enemies().find(|&unit| {
                    unit != actor
                        && self.units[unit].enemy_state.dormant_summon
                        && self.units[unit].hp == 0
                        && self.plan.units[unit].id.starts_with(&owner_prefix)
                })
            {
                self.activate_dormant_summon(actor, slot, false, Some(weak_delay_bp));
                let max_hp = self.effective_max_hp(slot);
                let start_hp = percentage_of(max_hp, weak_hp_ratio_bp).max(1);
                self.units[slot].hp = start_hp;
                self.apply_debuff(actor, slot, DebuffKind::DefenseDown, weak_def_down_bp, 99);
            }
            self.units[actor].enemy_state.unicorn_summon_count = self.units[actor]
                .enemy_state
                .unicorn_summon_count
                .saturating_sub(1);
        }
        // Lose 5% of Unicorn's Max HP (non-lethal floor 1)
        let max_hp = self.effective_max_hp(actor);
        let loss = percentage_of(max_hp, self_hp_loss_bp);
        if loss > 0 && self.units[actor].hp > 1 {
            self.units[actor].hp = self.units[actor].hp.saturating_sub(loss).max(1);
        }
        if self.units[actor].enemy_state.unicorn_summon_count == 0 {
            let state = &mut self.units[actor].enemy_state;
            state.enhanced_state = false;
            state.incoming_direct_reduction_bp = 0;
            let any_mirage = self
                .enemies()
                .any(|unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "4052020"));
            if any_mirage {
                let state = &mut self.units[actor].enemy_state;
                state.ai_flag = 6;
                state.toughness_locked = true;
            } else {
                let state = &mut self.units[actor].enemy_state;
                state.ai_flag = 1;
                state.toughness_locked = false;
                state.extra_action_enabled = true;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
        }
    }

    fn check_unicorn_ultra_ready_clear(&mut self) {
        let any_mirage = self
            .enemies()
            .any(|unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "4052020"));
        if any_mirage {
            return;
        }
        let unicorns: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "4053020")
                    && self.units[unit].enemy_state.toughness_locked
            })
            .collect();
        for unicorn in unicorns {
            let state = &mut self.units[unicorn].enemy_state;
            state.toughness_locked = false;
            state.ai_flag = 1;
            state.extra_action_enabled = true;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(unicorn),
                Some(unicorn),
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_mirage_child_bite(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        base_multiplier_bp: u32,
        bonus_multiplier_bp: u32,
        sp_hit_milli: u32,
        command_active: bool,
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
                multiplier_bp: base_multiplier_bp,
                toughness: 0,
                origin: None,
                scale: DamageScale::Attack,
            },
        );
        if command_active && self.units[target].hp > 0 {
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: bonus_multiplier_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
        }
        self.on_ally_attacked_by_enemy(target);
        self.apply_enemy_post_hit_effects(actor, target, None);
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

    pub(super) fn reset_all_black_tide_revenge_flags(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
            ) {
                self.units[enemy].enemy_state.aux_counter = 0;
            }
        }
    }

    pub(super) fn abort_black_tide_revenge_if_triggered(&mut self, target: usize) {
        if !self.enemies().contains(&target) {
            return;
        }
        let is_revenge = matches!(
            &self.plan.units[target].kit,
            Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
        );
        if !is_revenge || self.units[target].enemy_state.aux_counter != 1 {
            return;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
            ) {
                self.units[enemy].enemy_state.aux_counter = 0;
                self.units[enemy].enemy_state.ai_flag = 1;
            }
        }
    }

    fn trigger_black_tide_revenge_on_enemy_death(&mut self, dead_enemy: usize) {
        let dead_was_triggered = matches!(
            &self.plan.units[dead_enemy].kit,
            Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
        ) && self.units[dead_enemy].enemy_state.aux_counter == 1;
        if dead_was_triggered {
            self.units[dead_enemy].enemy_state.aux_counter = 3;
            let enemies: Vec<_> = self.enemies().collect();
            for enemy in enemies {
                if enemy != dead_enemy
                    && matches!(
                        &self.plan.units[enemy].kit,
                        Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
                    )
                    && self.units[enemy].enemy_state.aux_counter != 3
                {
                    self.units[enemy].enemy_state.aux_counter = 0;
                }
            }
        }
        let eligible: Vec<_> = self
            .enemies()
            .filter(|&enemy| {
                enemy != dead_enemy
                    && self.units[enemy].hp > 0
                    && self.units[enemy].toughness > 0
                    && !self.is_crowd_controlled(enemy)
                    && matches!(
                        &self.plan.units[enemy].kit,
                        Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
                    )
                    && self.units[enemy].enemy_state.aux_counter == 0
            })
            .collect();
        if eligible.is_empty() {
            return;
        }
        let chosen = eligible[self.rng.below(eligible.len() as u64) as usize];
        self.units[chosen].enemy_state.aux_counter = 1;
        self.units[chosen].enemy_state.ai_flag = 2;
        self.shift_gauge(dead_enemy, chosen, 0, true);
        let others: Vec<_> = self.enemies().collect();
        for enemy in others {
            if enemy != chosen
                && self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
                )
                && self.units[enemy].enemy_state.aux_counter != 1
            {
                self.units[enemy].enemy_state.aux_counter = 2;
            }
        }
    }

    pub(super) fn clear_enemy_stealth(&mut self, actor: usize, preserve_vuln: bool) {
        let state = &mut self.units[actor].enemy_state;
        if !state.stealth {
            return;
        }
        state.stealth = false;
        let cleared_vuln = !preserve_vuln && state.incoming_vulnerability_bp > 0;
        if !preserve_vuln {
            state.incoming_vulnerability_bp = 0;
            state.stealth_break_vuln_pending_clear = false;
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(actor),
            Some(actor),
        );
        if cleared_vuln {
            self.emit(
                EventKind::StatusExpired(StatusKind::Vulnerability),
                Some(actor),
                Some(actor),
            );
        }
    }

    pub(super) fn check_clear_stealth_if_all_stealthed(&mut self) {
        let non_stealthed = self
            .enemies()
            .filter(|&enemy| self.units[enemy].hp > 0 && !self.units[enemy].enemy_state.stealth)
            .count();
        if non_stealthed == 0 {
            let stealthed: Vec<_> = self
                .enemies()
                .filter(|&enemy| self.units[enemy].hp > 0 && self.units[enemy].enemy_state.stealth)
                .collect();
            for enemy in stealthed {
                self.clear_enemy_stealth(enemy, false);
            }
        }
    }

    pub(super) fn mirage_command_target(&self) -> Option<usize> {
        self.enemies().find_map(|enemy| {
            if self.units[enemy].hp > 0
                && self.is_official_enemy_id(enemy, "4052020")
                && self.units[enemy].enemy_state.enhanced_state
                && let Some(target) = self.units[enemy].enemy_state.locked_target
                && self.can_enemy_target(target)
            {
                Some(target)
            } else {
                None
            }
        })
    }

    fn clear_mirage_command(&mut self, caster: usize) {
        let state = &mut self.units[caster].enemy_state;
        if !state.enhanced_state && !state.action_suspended {
            return;
        }
        state.enhanced_state = false;
        state.action_suspended = false;
        let locked = state.locked_target.take();
        if self.units[caster].hp > 0 {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(caster),
                Some(caster),
            );
        }
        if let Some(target) = locked {
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(caster),
                Some(target),
            );
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp > 0 {
                self.units[enemy].enemy_state.command_mark_cd = 1;
            }
        }
    }

    fn check_clear_mirage_command_if_alone(&mut self) {
        let living_mirage = self
            .enemies()
            .filter(|&enemy| {
                self.units[enemy].hp > 0 && self.is_official_enemy_id(enemy, "4052020")
            })
            .count();
        if living_mirage < 2 {
            let active: Vec<_> = self
                .enemies()
                .filter(|&enemy| {
                    self.units[enemy].hp > 0
                        && self.is_official_enemy_id(enemy, "4052020")
                        && self.units[enemy].enemy_state.enhanced_state
                })
                .collect();
            for enemy in active {
                self.clear_mirage_command(enemy);
            }
        }
    }

    fn check_clear_mirage_command_for_dead_target(&mut self, dead_party: usize) {
        let active: Vec<_> = self
            .enemies()
            .filter(|&enemy| {
                self.units[enemy].hp > 0
                    && self.is_official_enemy_id(enemy, "4052020")
                    && self.units[enemy].enemy_state.enhanced_state
                    && self.units[enemy].enemy_state.locked_target == Some(dead_party)
            })
            .collect();
        for enemy in active {
            self.clear_mirage_command(enemy);
        }
    }

    fn notify_enemies_sanction_rate_on_ally_attack(&mut self, origin: Action) {
        if !matches!(
            origin,
            Action::Skill | Action::EnhancedSkill | Action::Ultimate | Action::EnhancedUltimate
        ) {
            return;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let is_sanction = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, EnemyPassiveKind::SanctionRate { .. })
            );
            if !is_sanction {
                continue;
            }
            if !self.units[enemy].enemy_state.enhanced_state
                && self.units[enemy].toughness > 0
                && !self.is_crowd_controlled(enemy)
            {
                self.advance_sanction_rate(enemy);
            }
        }
    }

    pub(super) fn advance_sanction_rate(&mut self, enemy: usize) {
        if self.units[enemy].hp == 0 || self.units[enemy].enemy_state.enhanced_state {
            return;
        }
        let next = self.units[enemy]
            .enemy_state
            .aux_counter
            .saturating_add(1)
            .min(3);
        self.units[enemy].enemy_state.aux_counter = next;
        if next >= 3 {
            if self.units[enemy].toughness > 0 && !self.is_crowd_controlled(enemy) {
                self.enter_sanction_mode(enemy);
            } else {
                self.units[enemy].enemy_state.aux_flag = true;
            }
        }
    }

    fn enter_sanction_mode(&mut self, enemy: usize) {
        let speed_bonus_micros = match &self.plan.units[enemy].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SanctionRate { speed_bonus_micros } => speed_bonus_micros,
                _ => return,
            },
            _ => return,
        };
        let state = &mut self.units[enemy].enemy_state;
        state.aux_counter = 0;
        state.aux_flag = false;
        state.enhanced_state = true;
        state.toughness_locked = true;
        state.speed_bonus_micros = speed_bonus_micros;
        state.extra_action_enabled = true;
        state.ai_flag = 2;
        state.ai_phase = 2;
        self.emit(
            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
            Some(enemy),
            Some(enemy),
        );
        self.shift_gauge(enemy, enemy, 0, true);
        self.summon_official_enemies(enemy, 2, false, &[0, 0]);
    }

    pub(super) fn exit_sanction_mode(&mut self, enemy: usize) {
        let state = &mut self.units[enemy].enemy_state;
        if !state.enhanced_state {
            return;
        }
        state.enhanced_state = false;
        state.toughness_locked = false;
        state.speed_bonus_micros = 0;
        state.extra_action_enabled = false;
        state.ai_flag = 1;
        state.ai_phase = 1;
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(enemy),
            Some(enemy),
        );
    }

    pub(super) fn apply_sweet_gorilla_soda_bounce(
        &mut self,
        actor: usize,
        element: Element,
        bounce_max_hp_bp: u32,
        def_down_chance_bp: u32,
        def_down_bp: u32,
        def_down_turns: u32,
    ) {
        if self.units[actor].hp == 0 {
            return;
        }
        self.strike(
            actor,
            actor,
            DamageKind::Direct,
            Hit {
                element,
                multiplier_bp: bounce_max_hp_bp,
                toughness: 0,
                origin: None,
                scale: DamageScale::MaxHp,
            },
        );
        if self.units[actor].hp > 0 && self.roll_status(actor, actor, def_down_chance_bp, false) {
            self.apply_debuff(
                actor,
                actor,
                DebuffKind::DefenseDown,
                def_down_bp,
                def_down_turns,
            );
        }
    }

    pub(super) fn resolve_sweet_gorilla_quad_toss(
        &mut self,
        actor: usize,
        primary: usize,
        element: Element,
        hit_count: u8,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    ) -> u8 {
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
        let mut bounced_count = 0_u8;
        if let Some(rules) = self.mechanics(primary) {
            rules.on_enemy_targeted(self, primary);
        }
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
        for hit_idx in 0..hit_count {
            let target = if hit_idx == 0 {
                if self.can_enemy_target(primary) {
                    primary
                } else {
                    let living: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect();
                    let Some(&chosen) = living.get(self.random_index(living.len().max(1))) else {
                        break;
                    };
                    chosen
                }
            } else {
                let living: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if living.is_empty() {
                    break;
                }
                living[self.random_index(living.len())]
            };
            if self.shield_amount(target) > 0 {
                bounced_count = bounced_count.saturating_add(1);
            }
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
        self.notify_enemies_enemy_attacked();
        bounced_count
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_official_enemy_ratio_split_single(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        hit_ratios_bp: &[u16],
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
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
        for &ratio_bp in hit_ratios_bp {
            if self.units[target].hp == 0 {
                break;
            }
            let mult = percentage_of(total_multiplier_bp, u32::from(ratio_bp));
            let sp = percentage_of(total_sp_hit_milli, u32::from(ratio_bp));
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: mult,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            total_sp = total_sp.saturating_add(sp);
        }
        self.apply_enemy_post_hit_effects(actor, target, on_hit);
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
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_official_enemy_split_aoe(
        &mut self,
        actor: usize,
        primary: usize,
        targets: &[usize],
        element: Element,
        hit_ratios_bp: &[u16],
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    ) {
        let shielded: Vec<_> = targets
            .iter()
            .map(|&unit| (unit, self.shield_amount(unit) > 0, 0_u32))
            .collect();
        let mut hit_records = shielded;
        if let Some(rules) = self.mechanics(primary) {
            rules.on_enemy_targeted(self, primary);
        }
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
        for &ratio_bp in hit_ratios_bp {
            let mult = percentage_of(total_multiplier_bp, u32::from(ratio_bp));
            let sp = percentage_of(total_sp_hit_milli, u32::from(ratio_bp));
            for (target, _, total_sp) in &mut hit_records {
                if self.units[*target].hp == 0 {
                    continue;
                }
                self.strike(
                    actor,
                    *target,
                    DamageKind::Direct,
                    Hit {
                        element,
                        multiplier_bp: mult,
                        toughness: 0,
                        origin: None,
                        scale: DamageScale::Attack,
                    },
                );
                *total_sp = total_sp.saturating_add(sp);
            }
        }
        for &(target, _, _) in &hit_records {
            self.apply_enemy_post_hit_effects(actor, target, on_hit);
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
    }

    #[expect(clippy::too_many_lines)]
    fn on_enemies_attacked_by_ally(&mut self, attacker: usize, attacked_enemies: &[usize]) {
        self.dispatch_enemies_attacked_by_ally(attacker, attacked_enemies);
        self.cleanse_terrified_on_attack(attacker, attacked_enemies);
        for &enemy in attacked_enemies {
            if std::mem::take(&mut self.units[enemy].enemy_state.guard_triggered_in_attack)
                && let Some((guardian, punchline_gain)) =
                    self.units[enemy].enemy_state.guarded_by.take()
            {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(guardian),
                    Some(enemy),
                );
                self.grant_punchline_from_enemy(guardian, punchline_gain);
            }
            if self.units[enemy].hp == 0 {
                continue;
            }
            if let Some(crown) = self.units[enemy].enemy_state.vanity_crown {
                if self.units[enemy].toughness == 0 {
                    self.units[enemy].enemy_state.vanity_crown = None;
                    self.units[enemy].enemy_state.vanity_attack_damage = 0;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(attacker),
                        Some(enemy),
                    );
                } else {
                    let damage_taken = std::mem::replace(
                        &mut self.units[enemy].enemy_state.vanity_attack_damage,
                        0,
                    );
                    if damage_taken > 0 {
                        let heal = percentage_of(damage_taken, crown.heal_ratio_bp);
                        if heal > 0 {
                            self.restore_hp_unmodified(enemy, enemy, heal);
                        }
                    }
                }
            }
            let passive = match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => kit.passive,
                _ => continue,
            };
            self.trigger_reverberation_on_hit(attacker, enemy);
            if self.units[enemy].hp == 0 {
                continue;
            }
            match passive {
                EnemyPassiveKind::W5EaterRumination => {
                    self.on_eater_attacked_by_ally(enemy, attacker);
                }
                EnemyPassiveKind::W4ClaymoreBeacon { .. } => {
                    self.on_beacon_attacked_by_ally(enemy);
                }
                EnemyPassiveKind::SamSecondaryCombustion { .. }
                    if self.units[enemy].enemy_state.enhanced_state
                        && self.attack_sp_spent > 0
                        && !self.resolving_follow_up =>
                {
                    let spent = self.attack_sp_spent;
                    let remaining = self.units[enemy]
                        .enemy_state
                        .sam_molten_energy
                        .saturating_sub(spent);
                    self.units[enemy].enemy_state.sam_molten_energy = remaining;
                    if remaining == 0 {
                        self.exit_sam_secondary_combustion(enemy, attacker, true);
                    }
                }
                EnemyPassiveKind::WarArmor {
                    break_damage_max_hp_bp,
                    break_delay_bp,
                    break_energy_ratio_bp,
                    post_break_damage_max_hp_bp,
                    ..
                } => {
                    self.units[enemy].enemy_state.war_armor_broken_this_attack = false;
                    if self.units[enemy].enemy_state.war_armor_layers > 0 {
                        self.units[enemy].enemy_state.war_armor_layers -= 1;
                        if self.units[enemy].enemy_state.war_armor_layers == 0 {
                            self.units[enemy].enemy_state.damage_reduction_bp = 0;
                            self.units[enemy].enemy_state.war_armor_broken_this_attack = true;
                            self.clear_scholar_preach_from(enemy);
                            if std::mem::replace(
                                &mut self.units[enemy].enemy_state.war_armor_halo_active,
                                false,
                            ) {
                                self.refresh_war_armor_halos(false);
                            }
                            self.emit(
                                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                                Some(attacker),
                                Some(enemy),
                            );
                            if break_energy_ratio_bp > 0 {
                                let energy_recipient =
                                    self.memosprite_owner(attacker).unwrap_or(attacker);
                                if self.units[energy_recipient].hp > 0 {
                                    let max_energy =
                                        self.plan.units[energy_recipient].kit.max_energy_milli();
                                    let gain = percentage_of(max_energy, break_energy_ratio_bp);
                                    if gain > 0 {
                                        self.gain_energy(enemy, energy_recipient, gain);
                                    }
                                }
                            }
                            if break_delay_bp > 0 && self.units[enemy].hp > 0 {
                                self.delay_action(attacker, enemy, break_delay_bp);
                            }
                            if break_damage_max_hp_bp > 0 && self.units[enemy].hp > 0 {
                                let dmg = percentage_of(
                                    self.effective_max_hp(enemy),
                                    break_damage_max_hp_bp,
                                );
                                if dmg > 0 {
                                    self.true_damage(
                                        attacker,
                                        enemy,
                                        Action::Basic,
                                        dmg,
                                        Vec::new(),
                                    );
                                }
                            }
                        }
                    } else if post_break_damage_max_hp_bp > 0 && self.units[enemy].hp > 0 {
                        let dmg = percentage_of(
                            self.effective_max_hp(enemy),
                            post_break_damage_max_hp_bp,
                        );
                        if dmg > 0 {
                            self.true_damage(attacker, enemy, Action::Basic, dmg, Vec::new());
                        }
                    }
                }
                EnemyPassiveKind::NikadorBoss {
                    dr_bp,
                    break_damage_max_hp_bp,
                    break_delay_bp,
                    break_energy_ratio_bp,
                    post_break_damage_max_hp_bp,
                    titan_break_delay_bp,
                    titan_break_energy_bp,
                    titan_break_self_dmg_bp,
                    ..
                } => {
                    // 1) War Armor (战甲)
                    self.units[enemy].enemy_state.war_armor_broken_this_attack = false;
                    if self.units[enemy].enemy_state.war_armor_layers > 0 {
                        self.units[enemy].enemy_state.war_armor_layers -= 1;
                        if self.units[enemy].enemy_state.war_armor_layers == 0 {
                            if self.units[enemy].enemy_state.nikador_titan_body_layers == 0 {
                                self.units[enemy].enemy_state.damage_reduction_bp = 0;
                            }
                            self.units[enemy].enemy_state.war_armor_broken_this_attack = true;
                            self.emit(
                                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                                Some(attacker),
                                Some(enemy),
                            );
                            if break_energy_ratio_bp > 0 {
                                let energy_recipient =
                                    self.memosprite_owner(attacker).unwrap_or(attacker);
                                if self.units[energy_recipient].hp > 0 {
                                    let max_energy =
                                        self.plan.units[energy_recipient].kit.max_energy_milli();
                                    let gain = percentage_of(max_energy, break_energy_ratio_bp);
                                    if gain > 0 {
                                        self.gain_energy(enemy, energy_recipient, gain);
                                    }
                                }
                            }
                            if break_delay_bp > 0 && self.units[enemy].hp > 0 {
                                self.delay_action(attacker, enemy, break_delay_bp);
                            }
                            if break_damage_max_hp_bp > 0 && self.units[enemy].hp > 0 {
                                let dmg = percentage_of(
                                    self.effective_max_hp(enemy),
                                    break_damage_max_hp_bp,
                                );
                                if dmg > 0 {
                                    self.true_damage(
                                        attacker,
                                        enemy,
                                        Action::Basic,
                                        dmg,
                                        Vec::new(),
                                    );
                                }
                            }
                        }
                    } else if post_break_damage_max_hp_bp > 0 && self.units[enemy].hp > 0 {
                        let dmg = percentage_of(
                            self.effective_max_hp(enemy),
                            post_break_damage_max_hp_bp,
                        );
                        if dmg > 0 {
                            self.true_damage(attacker, enemy, Action::Basic, dmg, Vec::new());
                        }
                    }
                    // 2) Titan Body (泰坦神躯): reduced by attacker's Glory stacks
                    let glory_owner = self.memosprite_owner(attacker).unwrap_or(attacker);
                    let glory = self.units[glory_owner].nikador_glory_stacks;
                    if glory > 0
                        && self.units[enemy].hp > 0
                        && self.units[enemy].enemy_state.nikador_titan_body_layers > 0
                    {
                        let remaining = self.units[enemy]
                            .enemy_state
                            .nikador_titan_body_layers
                            .saturating_sub(glory);
                        self.units[enemy].enemy_state.nikador_titan_body_layers = remaining;
                        if remaining == 0 {
                            self.units[enemy].enemy_state.damage_reduction_bp =
                                if self.units[enemy].enemy_state.war_armor_layers > 0 {
                                    dr_bp
                                } else {
                                    0
                                };
                            self.emit(
                                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                                Some(attacker),
                                Some(enemy),
                            );
                            if titan_break_delay_bp > 0 && self.units[enemy].hp > 0 {
                                self.delay_action(attacker, enemy, titan_break_delay_bp);
                            }
                            if titan_break_energy_bp > 0 {
                                let allies: Vec<_> = self
                                    .party_units()
                                    .filter(|&unit| self.units[unit].hp > 0)
                                    .collect();
                                for ally in allies {
                                    let max_energy = self.plan.units[ally].kit.max_energy_milli();
                                    let gain = percentage_of(max_energy, titan_break_energy_bp);
                                    if gain > 0 {
                                        self.gain_energy(enemy, ally, gain);
                                    }
                                }
                            }
                            if titan_break_self_dmg_bp > 0 && self.units[enemy].hp > 0 {
                                let dmg = percentage_of(
                                    self.effective_max_hp(enemy),
                                    titan_break_self_dmg_bp,
                                );
                                if dmg > 0 {
                                    self.true_damage(
                                        attacker,
                                        enemy,
                                        Action::Basic,
                                        dmg,
                                        Vec::new(),
                                    );
                                }
                            }
                        }
                    }
                }
                EnemyPassiveKind::PolluxBoss { .. } => {
                    self.on_pollux_fragrance_hit(enemy, attacker);
                }
                EnemyPassiveKind::PolluxArmSharedHp { .. } => {
                    if let Some(boss) = self.units[enemy].enemy_state.summon_owner {
                        self.on_pollux_fragrance_hit(boss, attacker);
                    }
                }
                EnemyPassiveKind::DecayingShadowVeil { .. } => {
                    let state = &mut self.units[enemy].enemy_state;
                    if state.aux_counter > 0 {
                        state.aux_counter -= 1;
                    }
                }
                EnemyPassiveKind::GuardianShadowEdicts { counter, .. }
                    if self.consume_edict(attacker, enemy, EdictRule::AttackCaster)
                        && self.units[attacker].hp > 0
                        && self.can_enemy_target(attacker)
                        && self.units[enemy].toughness > 0
                        && !self.is_crowd_controlled(enemy) =>
                {
                    self.resolve_official_enemy_single_hit(
                        enemy,
                        attacker,
                        counter.element,
                        counter.multiplier_bp,
                        counter.sp_hit_milli,
                        None,
                    );
                }
                EnemyPassiveKind::StoveHeating { .. } => {
                    self.advance_stove_heating(enemy);
                }
                EnemyPassiveKind::ChainLockCounter { max_targets, .. }
                    if self.units[enemy].enemy_state.enhanced_state
                        && self.units[enemy].toughness > 0
                        && self.can_enemy_target(attacker)
                        && self.units[enemy].enemy_state.multi_locked_targets.len()
                            < usize::from(max_targets)
                        && !self.units[enemy]
                            .enemy_state
                            .multi_locked_targets
                            .contains(&attacker) =>
                {
                    self.units[enemy]
                        .enemy_state
                        .multi_locked_targets
                        .push(attacker);
                    self.emit(
                        EventKind::StatusApplied(StatusKind::TargetLock),
                        Some(enemy),
                        Some(attacker),
                    );
                }
                EnemyPassiveKind::DomescreenChannelFlip => {
                    let locked_fright =
                        self.units[enemy].toughness == 0 || self.is_crowd_controlled(enemy);
                    let state = &mut self.units[enemy].enemy_state;
                    state.ai_flag = 0;
                    if locked_fright {
                        if std::mem::replace(&mut state.enhanced_state, false) {
                            self.emit(
                                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                                Some(attacker),
                                Some(enemy),
                            );
                        }
                    } else {
                        state.enhanced_state = !state.enhanced_state;
                        let event = if state.enhanced_state {
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                        } else {
                            EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                        };
                        self.emit(event, Some(attacker), Some(enemy));
                    }
                }
                EnemyPassiveKind::DeathrattleLuckyDraw { .. } => {
                    // Non-lethal attack resets DeathType so only the lethal attack determines the prize.
                    self.units[enemy].enemy_state.aux_counter = 0;
                }
                EnemyPassiveKind::SmileMagic {
                    punchline_gain,
                    attack_bonus_bp,
                    advance_bp,
                    shake_delay_bp,
                    weight_attack_bp,
                    weight_advance_bp,
                    weight_shake_bp,
                } if !self.units[enemy].enemy_state.aux_flag
                    && self.units[enemy].toughness > 0
                    && !self.is_crowd_controlled(enemy) =>
                {
                    self.units[enemy].enemy_state.aux_flag = true;
                    self.grant_punchline_from_enemy(enemy, punchline_gain);
                    let total_weight = u64::from(weight_attack_bp)
                        + u64::from(weight_advance_bp)
                        + u64::from(weight_shake_bp);
                    if total_weight > 0 {
                        let roll = self.rng.below(total_weight);
                        let w1 = u64::from(weight_attack_bp);
                        let w2 = w1 + u64::from(weight_advance_bp);
                        if roll < w1 {
                            self.units[enemy].enemy_state.attack_bonus_bp = self.units[enemy]
                                .enemy_state
                                .attack_bonus_bp
                                .saturating_add(attack_bonus_bp);
                            self.emit(
                                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                                Some(enemy),
                                Some(enemy),
                            );
                        } else if roll < w2 {
                            let teammates: Vec<_> = self
                                .enemies()
                                .filter(|&unit| self.units[unit].hp > 0)
                                .collect();
                            for mate in teammates {
                                let advanced = self
                                    .gauge_quanta(mate)
                                    .saturating_sub(gauge_for(advance_bp));
                                self.shift_gauge(enemy, mate, advanced, advanced == 0);
                            }
                        } else {
                            let teammates: Vec<_> = self
                                .enemies()
                                .filter(|&unit| unit != enemy && self.units[unit].hp > 0)
                                .collect();
                            for mate in teammates {
                                if self.roll_status(enemy, mate, 10_000, true)
                                    && self.apply_debuff(
                                        enemy,
                                        mate,
                                        DebuffKind::StrongReverberation,
                                        0,
                                        1,
                                    )
                                {
                                    self.delay_action(enemy, mate, shake_delay_bp);
                                }
                            }
                        }
                    }
                }
                EnemyPassiveKind::CivilianMechFoeMalfunction {
                    normal_hit_traitor_chance_bp,
                    ..
                } if self.units[enemy].enemy_state.enhanced_state => {
                    if !self.units[enemy].enemy_state.aux_flag
                        && self.units[enemy].enemy_state.aux_counter == 0
                    {
                        self.units[enemy].enemy_state.aux_flag = true;
                        if self.rng.below(10_000) < u64::from(normal_hit_traitor_chance_bp) {
                            self.units[enemy].enemy_state.aux_counter = 1;
                        }
                    }
                    if self.units[enemy].toughness > 0 {
                        // Monster_W3_Clock_03_Charge: OnAfterBeingAttacked -> SetActionDelay(0).
                        self.shift_gauge(enemy, enemy, 0, true);
                    }
                }
                EnemyPassiveKind::PalettePeacock {
                    color_res_down_bp,
                    elation_extra_pigments,
                    punchline_per_max_color,
                    ..
                } if !self.units[enemy].enemy_state.peacock_colorful
                    && self.units[enemy].toughness > 0
                    && self.is_party_unit(attacker) =>
                {
                    if let Some(elem) = self.plan.units[attacker]
                        .combat_type
                        .map(|kind| kind.element)
                    {
                        let hit_elation = std::mem::replace(
                            &mut self.units[enemy].enemy_state.peacock_hit_by_elation,
                            false,
                        );
                        let add_count = 1 + if hit_elation {
                            usize::from(elation_extra_pigments)
                        } else {
                            0
                        };
                        let state = &mut self.units[enemy].enemy_state;
                        for _ in 0..add_count {
                            if state.peacock_pigments.len() < 6 {
                                state.peacock_pigments.push(elem);
                            }
                        }
                        if state.peacock_pigments.len() >= 6 {
                            state.peacock_colorful = true;
                            state.min_toughness_one = false;
                            state.extra_action_enabled = true;
                            let mut counts = [0_u32; Element::COUNT];
                            for &pigment in &state.peacock_pigments {
                                counts[pigment.index()] += 1;
                                state.dynamic_weaknesses[pigment.index()] = true;
                                state.dynamic_res_delta_bp[pigment.index()] = -color_res_down_bp;
                            }
                            let max_count = counts.into_iter().max().unwrap_or(0);
                            self.emit(
                                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                                Some(enemy),
                                Some(enemy),
                            );
                            let punchline = punchline_per_max_color.saturating_mul(max_count);
                            if punchline > 0 {
                                self.grant_punchline_from_enemy(enemy, punchline);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn on_enemy_punchline_gained(&mut self, source: Option<usize>, current: u32) {
        let targets: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.enhanced_state
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit)
                            if matches!(
                                kit.passive,
                                EnemyPassiveKind::CurseOfKnowledge {
                                    punchline_threshold,
                                    ..
                                } if current >= punchline_threshold
                            )
                    )
            })
            .collect();
        for unit in targets {
            let state = &mut self.units[unit].enemy_state;
            state.enhanced_state = false;
            state.enhanced_damage_bonus_bp = 0;
            state.damage_reduction_bp = 0;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                source,
                Some(unit),
            );
        }
    }

    pub(super) fn trigger_enemy_action_edicts(&mut self, attacker: usize, action: Action) {
        let rule = match action {
            Action::Basic => EdictRule::Basic,
            Action::Skill | Action::EnhancedSkill => EdictRule::Skill,
            _ => return,
        };
        let sources = self.active_edict_sources(attacker, rule);
        for enemy in sources {
            if !self.consume_edict(attacker, enemy, rule) {
                continue;
            }
            if self.units[attacker].hp == 0
                || !self.can_enemy_target(attacker)
                || self.units[enemy].hp == 0
                || self.units[enemy].toughness == 0
                || self.is_crowd_controlled(enemy)
            {
                continue;
            }
            let counter = match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::GuardianShadowEdicts { counter, .. } => Some(counter),
                    _ => None,
                },
                _ => None,
            };
            if let Some(counter) = counter {
                self.resolve_official_enemy_single_hit(
                    enemy,
                    attacker,
                    counter.element,
                    counter.multiplier_bp,
                    counter.sp_hit_milli,
                    None,
                );
            }
        }
    }

    pub(super) fn notify_enemies_enemy_attacked(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        let mut entered_moon_rage = false;
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let (threshold, moon_rage_speed_bp) = match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::HowlingCasketBloodlust {
                        threshold,
                        moon_rage_speed_bp,
                    } => (threshold, moon_rage_speed_bp),
                    _ => continue,
                },
                _ => continue,
            };
            if self.units[enemy].enemy_state.enhanced_state {
                continue;
            }
            self.units[enemy].enemy_state.aux_counter =
                self.units[enemy].enemy_state.aux_counter.saturating_add(1);
            if self.units[enemy].enemy_state.aux_counter >= threshold {
                self.units[enemy].enemy_state.aux_counter = 0;
                if self.units[enemy].toughness > 0 && !self.is_crowd_controlled(enemy) {
                    let state = &mut self.units[enemy].enemy_state;
                    state.enhanced_state = true;
                    state.speed_ratio_bonus_bp = moon_rage_speed_bp;
                    state.extra_action_enabled = false;
                    state.ai_phase = 2;
                    state.ai_flag = 4;
                    entered_moon_rage = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(enemy),
                        Some(enemy),
                    );
                }
            }
        }
        if entered_moon_rage && self.enemy_moon_rage_countdown.is_none() {
            self.enemy_moon_rage_countdown = Some(SummonTurn::with_action_advance(
                "moon_rage",
                MOON_RAGE_COUNTDOWN_SPEED_MICROS,
                false,
            ));
        }
    }

    pub(super) fn resolve_moon_rage_countdown_end(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let is_bloodlust = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, EnemyPassiveKind::HowlingCasketBloodlust { .. })
            );
            if !is_bloodlust || !self.units[enemy].enemy_state.enhanced_state {
                continue;
            }
            let state = &mut self.units[enemy].enemy_state;
            state.enhanced_state = false;
            state.speed_ratio_bonus_bp = 0;
            state.extra_action_enabled = true;
            state.ai_phase = 1;
            state.ai_flag = 1;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(enemy),
                Some(enemy),
            );
        }
    }

    fn refresh_moon_rage_countdown(&mut self) {
        if self.enemy_moon_rage_countdown.is_none() {
            return;
        }
        let any_in_moon_rage = self.enemies().any(|enemy| {
            self.units[enemy].hp > 0
                && (self.units[enemy].enemy_state.moon_rage
                    || (self.units[enemy].enemy_state.enhanced_state
                        && matches!(
                            &self.plan.units[enemy].kit,
                            Kit::OfficialEnemy(kit)
                                if matches!(kit.passive, EnemyPassiveKind::HowlingCasketBloodlust { .. })
                        )))
        });
        if !any_in_moon_rage {
            self.enemy_moon_rage_active = false;
            self.enemy_moon_rage_countdown = None;
        }
    }

    #[expect(clippy::too_many_lines)]
    pub(super) fn on_enemy_break_recovered(&mut self, actor: usize) {
        if self.dispatch_enemy_break_recovered(actor) {
            return;
        }
        let elite_kind = match &self.plan.units[actor].kit {
            Kit::OfficialEnemy(kit) => match kit.selector {
                EnemyActionSelector::Elite(kind) => Some(kind),
                _ => None,
            },
            _ => None,
        };
        match elite_kind {
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Fragmentum(super::enemy::jarilo::fragmentum::Ai::GuardianShadow))) => {
                let state = &mut self.units[actor].enemy_state;
                state.ai_flag = if state.ai_flag <= 3 { 1 } else { 3 };
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Fragmentum(super::enemy::jarilo::fragmentum::Ai::FrigidProwler))) => {
                self.units[actor].enemy_state.ai_flag = 1;
            }
            Some(EliteAiKind::Luofu(super::enemy::luofu::Ai::Aurumaton(super::enemy::luofu::aurumaton::Ai::AurumatonGatekeeper)))
                if self.units[actor].enemy_state.aux_flag
                    && !self.units[actor].enemy_state.enhanced_state
                    && !self.is_crowd_controlled(actor) =>
            {
                self.units[actor].enemy_state.aux_flag = false;
                self.enter_sanction_mode(actor);
            }
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::BossesB(super::enemy::penacony::bosses_b::Ai::SamSwarm)))
                // 易伤 from exiting 基因复制 clears when recovering from Weakness Break.
                if self.units[actor].enemy_state.sam_break_vuln_active =>
            {
                self.units[actor].enemy_state.sam_break_vuln_active = false;
                self.units[actor].enemy_state.incoming_vulnerability_bp = 0;
            }
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::BossesB(super::enemy::penacony::bosses_b::Ai::Sunday))) => {
                if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                    && let EnemyPassiveKind::SundayChoir {
                        p12_layers,
                        p3_layers,
                        ..
                    } = kit.passive
                {
                    let layers = if self.units[actor].enemy_state.boss_phase >= 3 {
                        p3_layers
                    } else {
                        p12_layers
                    };
                    self.units[actor].enemy_state.toughness_layers_remaining = layers;
                }
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::Titans(super::enemy::amphoreus::titans::Ai::JudgeOfOblivion))) => {
                if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                    && let EnemyPassiveKind::JudgeOfOblivionPassive {
                        stance_layers,
                        unbroken_dr_bp,
                        broken_vuln_bp,
                        ..
                    } = kit.passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.toughness_layers_remaining = stance_layers;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.judge_of_oblivion_broken_vuln_active {
                        state.judge_of_oblivion_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Vulnerability),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
                let as_passive = match &self.plan.units[actor].kit {
                    Kit::OfficialEnemy(kit) => Some(kit.passive),
                    _ => None,
                };
                if let Some(EnemyPassiveKind::AsFeixiaoShadowGeneral {
                    unbroken_dr_bp,
                    broken_vuln_bp,
                    ..
                }) = as_passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_feixiao_broken_vuln_active {
                        state.as_feixiao_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Vulnerability),
                            Some(actor),
                            Some(actor),
                        );
                    }
                    // Restore toughness on broken parts when Boss recovers from break.
                    let parts: Vec<_> = self
                        .enemies()
                        .filter(|&u| {
                            u != actor
                                && self.units[u].hp > 0
                                && self.units[u].enemy_state.summon_owner == Some(actor)
                                && self.units[u].toughness == 0
                        })
                        .collect();
                    for part in parts {
                        let max_t = self.plan.units[part].kit.max_toughness();
                        self.set_toughness(actor, part, max_t);
                    }
                }
                if let Some(EnemyPassiveKind::AsInstigatorPhantylia {
                    unbroken_dr_bp,
                    broken_vuln_bp,
                    ..
                }) = as_passive
                {
                    let lotus_dr = self.units[actor].enemy_state.as_instigator_lotus_dr_bp;
                    let state = &mut self.units[actor].enemy_state;
                    state.damage_reduction_bp = unbroken_dr_bp.saturating_add(lotus_dr).min(9_000);
                    if state.as_instigator_broken_vuln_active {
                        state.as_instigator_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Vulnerability),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
                if let Some(EnemyPassiveKind::AsInstigatorAbundanceLotus {
                    unbroken_dr_bp, ..
                }) = as_passive
                {
                    self.units[actor].enemy_state.damage_reduction_bp = unbroken_dr_bp;
                }
                if let Some(EnemyPassiveKind::AsInstigatorDestructionLotus {
                    unbroken_dr_bp,
                    broken_vuln_bp,
                    ..
                }) = as_passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_instigator_lotus_broken_vuln_active {
                        state.as_instigator_lotus_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Vulnerability),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
            }
            Some(EliteAiKind::AsDoomsdayRightHand | EliteAiKind::AsDoomsdayLeftHand) => {
                if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                    && let EnemyPassiveKind::AsDoomsdayPart {
                        has_safeguard: true,
                        unbroken_dr_bp,
                        broken_vuln_bp,
                        ..
                    } = kit.passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_doomsday_broken_vuln_active {
                        state.as_doomsday_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                    }
                }
            }
            Some(EliteAiKind::AsStarcrusherBoss) => {
                if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                    && let EnemyPassiveKind::AsStarcrusherBoss {
                        stance_layers,
                        unbroken_dr_bp,
                        broken_vuln_bp,
                        ..
                    } = kit.passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.toughness_layers_remaining = stance_layers;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_starcrusher_broken_vuln_active {
                        state.as_starcrusher_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                    }
                }
            }
            Some(EliteAiKind::AsCocoliaBoss) => {
                if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                    && let EnemyPassiveKind::AsCocoliaBoss {
                        unbroken_dr_bp,
                        broken_vuln_bp,
                        ..
                    } = kit.passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_cocolia_broken_vuln_active {
                        state.as_cocolia_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                    }
                }
            }
            Some(EliteAiKind::AsKafkaBoss) => {
                self.as_kafka_on_recover_from_break(actor);
            }
            Some(EliteAiKind::AsImmortalBoss) => {
                self.as_immortal_on_recover_from_break(actor);
            }
            Some(EliteAiKind::AsHoolayBoss) => {
                self.as_hoolay_on_recover_from_break(actor);
            }
            _ => {}
        }
    }

    fn trigger_enemy_counter_stances(&mut self, attacker: usize, attacked_enemies: &[usize]) {
        if self.units[attacker].hp == 0 || !self.can_enemy_target(attacker) {
            return;
        }
        for &enemy in attacked_enemies {
            if self.units[attacker].hp == 0 || !self.can_enemy_target(attacker) {
                break;
            }
            if self.units[enemy].hp == 0
                || self.units[enemy].toughness == 0
                || self.is_crowd_controlled(enemy)
                || !self.units[enemy].enemy_state.counter_stance
            {
                continue;
            }
            let Some(counter) = self.units[enemy].enemy_state.counter_attack else {
                continue;
            };
            self.resolve_official_enemy_single_hit(
                enemy,
                attacker,
                counter.element,
                counter.multiplier_bp,
                counter.sp_hit_milli,
                None,
            );
        }
        self.trigger_serpent_retaliations(attacker, attacked_enemies);
    }

    fn trigger_serpent_retaliations(&mut self, attacker: usize, attacked_enemies: &[usize]) {
        if !self.is_party_unit(attacker) {
            return;
        }
        for &enemy in attacked_enemies {
            if self.units[enemy].hp == 0
                || self.units[enemy].toughness == 0
                || self.is_crowd_controlled(enemy)
                || !self.units[enemy].enemy_state.enhanced_state
                || self.units[enemy].enemy_state.aux_counter == 0
            {
                continue;
            }
            let (counter_mult, counter_sp, transfer_bp, heal_bp, strongth_bp) =
                match &self.plan.units[enemy].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::GoldenBloodSerpent {
                            counter_multiplier_bp,
                            counter_sp_hit_milli,
                            corrosion_transfer_bp,
                            corrosion_heal_bp,
                            corrosion_strongth_bp,
                        } => (
                            counter_multiplier_bp,
                            counter_sp_hit_milli,
                            corrosion_transfer_bp,
                            corrosion_heal_bp,
                            corrosion_strongth_bp,
                        ),
                        _ => continue,
                    },
                    _ => continue,
                };
            let marker = self.memosprite_owner(attacker).unwrap_or(attacker);
            if self.units[enemy]
                .enemy_state
                .serpent_retaliated_this_turn
                .contains(&marker)
            {
                continue;
            }
            self.units[enemy]
                .enemy_state
                .serpent_retaliated_this_turn
                .push(marker);
            self.units[enemy].enemy_state.aux_counter =
                self.units[enemy].enemy_state.aux_counter.saturating_sub(1);
            let targets: Vec<_> = self
                .party_units()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect();
            let hp_before: Vec<_> = targets
                .iter()
                .map(|&unit| (unit, self.units[unit].hp))
                .collect();
            if let Some(&primary) = targets.first() {
                self.resolve_official_enemy_split_aoe(
                    enemy,
                    primary,
                    &targets,
                    Element::Imaginary,
                    &[10_000],
                    counter_mult,
                    counter_sp,
                    None,
                );
            }
            self.apply_corrosion_with_params(enemy, &hp_before, transfer_bp, heal_bp, strongth_bp);
            if self.units[enemy].enemy_state.aux_counter == 0 {
                self.clear_serpent_charge(enemy);
            }
        }
    }

    pub(super) fn clear_serpent_charge(&mut self, enemy: usize) {
        let state = &mut self.units[enemy].enemy_state;
        let was_enhanced = std::mem::replace(&mut state.enhanced_state, false);
        state.aux_counter = 0;
        state.extra_action_enabled = true;
        state.ai_flag = if matches!(state.ai_flag, 3 | 4) { 4 } else { 1 };
        if was_enhanced {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(enemy),
                Some(enemy),
            );
        }
    }

    pub(super) fn apply_sun_mark(&mut self, caster: usize, target: usize) {
        if self.units[target].hp == 0 || !self.is_party_unit(target) {
            return;
        }
        let (
            sp_cost_milli,
            sun_detonate_bp,
            mix_lose_hp_bp,
            entangle_chance_bp,
            entangle_turns,
            entangle_delay_bp,
            entangle_dot_bp,
        ) = match &self.plan.units[caster].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SunGriffinMark {
                    sp_cost_milli,
                    sun_detonate_bp,
                    mix_lose_hp_bp,
                    entangle_chance_bp,
                    entangle_turns,
                    entangle_delay_bp,
                    entangle_dot_bp,
                } => (
                    sp_cost_milli,
                    sun_detonate_bp,
                    mix_lose_hp_bp,
                    entangle_chance_bp,
                    entangle_turns,
                    entangle_delay_bp,
                    entangle_dot_bp,
                ),
                _ => return,
            },
            _ => return,
        };
        if self.units[target].moon_mark_owner.is_some() {
            self.units[target].sun_mark_owner = None;
            self.units[target].moon_mark_owner = None;
            self.apply_mixed_sun_moon_detonation(
                caster,
                target,
                sp_cost_milli,
                mix_lose_hp_bp,
                entangle_chance_bp,
                entangle_turns,
                entangle_delay_bp,
                entangle_dot_bp,
            );
        } else if self.units[target].sun_mark_owner.is_some() {
            self.units[target].sun_mark_owner = None;
            let energy_target = self.memosprite_owner(target).unwrap_or(target);
            self.units[energy_target].energy_milli = self.units[energy_target]
                .energy_milli
                .saturating_sub(sp_cost_milli);
            self.strike(
                caster,
                target,
                DamageKind::FollowUp,
                Hit {
                    element: Element::Fire,
                    multiplier_bp: sun_detonate_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(caster),
                Some(target),
            );
        } else {
            self.units[target].sun_mark_owner = Some(caster);
            self.emit(
                EventKind::StatusApplied(StatusKind::TargetLock),
                Some(caster),
                Some(target),
            );
        }
    }

    pub(super) fn apply_moon_mark(&mut self, caster: usize, target: usize) {
        if self.units[target].hp == 0 || !self.is_party_unit(target) {
            return;
        }
        let (
            sp_cost_milli,
            mix_lose_hp_bp,
            entangle_chance_bp,
            entangle_turns,
            entangle_delay_bp,
            entangle_dot_bp,
            moon_detonate_bp,
        ) = match &self.plan.units[caster].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::MoonUnicornMark {
                    sp_cost_milli,
                    mix_lose_hp_bp,
                    entangle_chance_bp,
                    entangle_turns,
                    entangle_delay_bp,
                    entangle_dot_bp,
                    moon_detonate_bp,
                } => (
                    sp_cost_milli,
                    mix_lose_hp_bp,
                    entangle_chance_bp,
                    entangle_turns,
                    entangle_delay_bp,
                    entangle_dot_bp,
                    moon_detonate_bp,
                ),
                _ => return,
            },
            _ => return,
        };
        if self.units[target].sun_mark_owner.is_some() {
            self.units[target].sun_mark_owner = None;
            self.units[target].moon_mark_owner = None;
            self.apply_mixed_sun_moon_detonation(
                caster,
                target,
                sp_cost_milli,
                mix_lose_hp_bp,
                entangle_chance_bp,
                entangle_turns,
                entangle_delay_bp,
                entangle_dot_bp,
            );
        } else if self.units[target].moon_mark_owner.is_some() {
            self.units[target].moon_mark_owner = None;
            self.strike(
                caster,
                target,
                DamageKind::FollowUp,
                Hit {
                    element: Element::Quantum,
                    multiplier_bp: moon_detonate_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            if self.units[target].hp > 0 && self.roll_effect(caster, target, entangle_chance_bp) {
                self.apply_enemy_entanglement(caster, target, entangle_delay_bp, entangle_dot_bp);
            }
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(caster),
                Some(target),
            );
        } else {
            self.units[target].moon_mark_owner = Some(caster);
            self.emit(
                EventKind::StatusApplied(StatusKind::TargetLock),
                Some(caster),
                Some(target),
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_mixed_sun_moon_detonation(
        &mut self,
        caster: usize,
        target: usize,
        sp_cost_milli: u32,
        mix_lose_hp_bp: u32,
        entangle_chance_bp: u32,
        _entangle_turns: u32,
        entangle_delay_bp: u16,
        entangle_dot_bp: u16,
    ) {
        let max_hp = self.effective_max_hp(target);
        let true_dmg = percentage_of(max_hp, mix_lose_hp_bp);
        if true_dmg > 0 {
            self.strike(
                caster,
                target,
                DamageKind::TrueDamage,
                Hit {
                    element: Element::Quantum,
                    multiplier_bp: 10_000,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::FixedDirectDamage(true_dmg),
                },
            );
        }
        let energy_target = self.memosprite_owner(target).unwrap_or(target);
        self.units[energy_target].energy_milli = self.units[energy_target]
            .energy_milli
            .saturating_sub(sp_cost_milli);
        if self.units[target].hp > 0 && self.roll_effect(caster, target, entangle_chance_bp) {
            self.apply_enemy_entanglement(caster, target, entangle_delay_bp, entangle_dot_bp);
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::TargetLock),
            Some(caster),
            Some(target),
        );
    }

    pub(super) fn end_manta_passive_up_countdown(&mut self) {
        self.enemy_manta_countdown = None;
        self.manta_passive_up_threshold_reduction = 0;
        self.manta_passive_up_transfer_bp = 0;
        self.manta_passive_up_virus_turns = 0;
        self.manta_passive_up_virus_trigger_bp = 0;
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            // Remove Virus_Monster DoT when PassiveUp_Sub is destroyed.
            self.units[enemy].manta_virus_pool = 0;
            self.units[enemy].manta_virus_turns = 0;
            let is_manta = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, EnemyPassiveKind::LadyOfCrashingWaves { .. })
            );
            if is_manta && self.units[enemy].enemy_state.enhanced_state {
                let state = &mut self.units[enemy].enemy_state;
                state.enhanced_state = false;
                state.ai_flag = 1;
                state.extra_action_enabled = true;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(enemy),
                    Some(enemy),
                );
            }
        }
    }

    #[expect(clippy::too_many_lines)]
    fn on_enemy_weakness_broken(&mut self, actor: usize, target: usize) {
        if self.dispatch_enemy_weakness_broken(actor, target) {
            return;
        }
        let (elite_kind, passive) = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => (
                match kit.selector {
                    EnemyActionSelector::Elite(kind) => Some(kind),
                    _ => None,
                },
                kit.passive,
            ),
            _ => return,
        };
        let state = &mut self.units[target].enemy_state;
        let mut had_enhanced = false;
        let mut applied_safeguard_vuln = false;
        let mut locked = None;
        let mut multi_locked = Vec::new();
        let mut had_counter = false;
        let mut extra_break_delay_bp: u16 = 0;
        let mut peacock_break_hits: Option<(usize, u32)> = None;
        let mut starcrusher_break_splash: Option<(u16, u8, u32, u8, u32)> = None;

        match elite_kind {
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Automaton(
                super::enemy::jarilo::automaton::Ai::AutomatonDirewolf,
            ))) => {
                // Direwolf clears pending Skill11 insert on break, preserving target lock.
                state.aux_flag = false;
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Fragmentum(
                super::enemy::jarilo::fragmentum::Ai::SearingProwler,
            ))) => {
                had_enhanced = state.enhanced_state
                    || state.attack_bonus_bp > 0
                    || state.speed_bonus_micros > 0
                    || state.temp_damage_stacks > 0;
                if state.enhanced_state {
                    state.aux_flag = true; // Burning_CD active for 1 attack
                }
                state.enhanced_state = false;
                state.attack_bonus_bp = 0;
                state.speed_bonus_micros = 0;
                state.temp_damage_stacks = 0;
                state.temp_damage_per_stack_bp = 0;
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Fragmentum(
                super::enemy::jarilo::fragmentum::Ai::Stormbringer,
            ))) => {
                state.ai_phase = 3;
                state.ai_flag = 1;
                state.extra_action_enabled = true;
                had_enhanced = state.temp_attack_stacks > 0;
                state.temp_attack_stacks = 0;
                state.temp_attack_per_stack_bp = 0;
                multi_locked = std::mem::take(&mut state.multi_locked_targets);
                extra_break_delay_bp = 5_000;
            }
            Some(EliteAiKind::Luofu(super::enemy::luofu::Ai::Aurumaton(
                super::enemy::luofu::aurumaton::Ai::AurumatonSpectralEnvoy,
            ))) => {
                if matches!(state.ai_flag, 2 | 4) {
                    state.ai_flag -= 1;
                }
                state.aux_flag = false;
                state.extra_action_enabled = true;
                locked = state.locked_target.take();
            }
            Some(EliteAiKind::Luofu(super::enemy::luofu::Ai::Abundance(
                super::enemy::luofu::abundance::Ai::MaleficApe,
            ))) => {
                if state.ai_flag == 8 {
                    state.ai_flag = 1;
                    state.aux_flag = false;
                }
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Fragmentum(
                super::enemy::jarilo::fragmentum::Ai::DecayingShadow,
            ))) => {
                had_enhanced = state.enhanced_state || state.aux_counter > 0;
                state.enhanced_state = false;
                state.aux_counter = 0;
                state.ai_flag = if state.ai_flag <= 1 {
                    1
                } else if state.ai_flag <= 5 {
                    4
                } else {
                    1
                };
                extra_break_delay_bp = 2_500;
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Fragmentum(
                super::enemy::jarilo::fragmentum::Ai::GuardianShadow,
            ))) => {
                // Edicts are cleared below after releasing the mutable borrow on state.
            }
            Some(EliteAiKind::Luofu(super::enemy::luofu::Ai::Abundance(
                super::enemy::luofu::abundance::Ai::TheAscended,
            ))) => {
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                if state.ai_flag == 5 {
                    state.ai_flag = 4;
                }
            }
            Some(EliteAiKind::Luofu(super::enemy::luofu::Ai::Borisin(
                super::enemy::luofu::borisin::Ai::HowlingCasket,
            ))) => {
                had_enhanced = state.enhanced_state;
                if state.enhanced_state {
                    state.enhanced_state = false;
                    state.speed_ratio_bonus_bp = 0;
                    state.extra_action_enabled = true;
                    state.ai_phase = 1;
                    state.ai_flag = 1;
                }
            }
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::Troupe(
                super::enemy::penacony::troupe::Ai::BeyondOvercooked,
            ))) => {
                let overload_threshold = match &self.plan.units[target].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::StoveHeating {
                            overload_threshold, ..
                        } => overload_threshold,
                        _ => 6,
                    },
                    _ => 6,
                };
                if state.enhanced_state && state.aux_counter >= overload_threshold.saturating_sub(1)
                {
                    // OnBeingBreak intentionally skips reset when already at 5+ stacks in Fury,
                    // allowing the breaking 6th hit to trigger Kitchen Mishap immediately after.
                } else {
                    had_enhanced = state.enhanced_state;
                    state.aux_flag = true;
                    state.aux_counter = 0;
                    state.enhanced_state = false;
                    state.extra_action_enabled = true;
                }
            }
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::Order(
                super::enemy::penacony::order::Ai::PastConfinedAndCaged,
            ))) => {
                if state.enhanced_state {
                    had_enhanced = true;
                    state.enhanced_state = false;
                    state.ai_flag = 7;
                    multi_locked = std::mem::take(&mut state.multi_locked_targets);
                    if let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
                        && let EnemyPassiveKind::ChainLockCounter { break_delay_bp, .. } =
                            kit.passive
                    {
                        extra_break_delay_bp = break_delay_bp;
                    }
                }
            }
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::Order(
                super::enemy::penacony::order::Ai::PresentInebriatedInRevelry,
            ))) => {
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.ai_flag = 7;
                multi_locked = std::mem::take(&mut state.multi_locked_targets);
            }
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::Meme(
                super::enemy::penacony::meme::Ai::ShellOfFadedRage,
            ))) => {
                had_enhanced = state.aux_counter > 0;
                state.aux_counter = 0;
                state.ai_flag = 1;
                // Safeguard break delay & vulnerability are handled in the passive match below.
            }
            Some(
                EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Silvermane(
                    super::enemy::jarilo::silvermane::Ai::Vagrant,
                ))
                | EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Silvermane(
                    super::enemy::jarilo::silvermane::Ai::SilvermaneCannoneer,
                ))
                | EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Fragmentum(
                    super::enemy::jarilo::fragmentum::Ai::MaskOfNoThought,
                ))
                | EliteAiKind::Luofu(super::enemy::luofu::Ai::Abundance(
                    super::enemy::luofu::abundance::Ai::MaraStruckSoldier,
                ))
                | EliteAiKind::Luofu(super::enemy::luofu::Ai::Abundance(
                    super::enemy::luofu::abundance::Ai::InternalAlchemist,
                ))
                | EliteAiKind::Luofu(super::enemy::luofu::Ai::Abundance(
                    super::enemy::luofu::abundance::Ai::MaraStruckWarden,
                )),
            ) => {
                // None of these units reset AI state or dispellable buffs on break;
                // Silvermane Cannoneer's Supporting Fire link is cleared below.
            }
            _ if matches!(passive, EnemyPassiveKind::DeathrattleExplodeAdjacent { .. }) => {
                // Automaton Spider preserves Charge state through Weakness Break.
            }
            Some(EliteAiKind::HertaStation(ai))
                if let Some(cleared) =
                    super::enemy::herta_station::on_weakness_broken(ai, state) =>
            {
                had_enhanced = cleared;
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Automaton(
                super::enemy::jarilo::automaton::Ai::AutomatonGrizzly,
            ))) => {
                // Monster_Mecha03_00_BreakResetCharge: if Overloaded (W1_Mecha02_AttackBuff), clear buff and reset AIFlag=4.
                if state.temp_damage_stacks > 0 {
                    had_enhanced = true;
                    state.enhanced_state = false;
                    state.temp_damage_stacks = 0;
                    state.temp_damage_per_stack_bp = 0;
                    state.ai_flag = 4;
                }
            }
            Some(EliteAiKind::Luofu(super::enemy::luofu::Ai::Abundance(
                super::enemy::luofu::abundance::Ai::DisciplesShapeShifter,
            ))) => {
                // Neither W2_Abomi04_00_AICounter nor Draining Hit clears on Weakness Break.
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Silvermane(
                super::enemy::jarilo::silvermane::Ai::SeniorStaffTeamLeader,
            ))) => {
                // Monster_W1_Mecha03_02_ResetAI: AIFlag <= 5 -> 9, else -> 10; clears ChargeEffect.
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.ai_flag = if state.ai_flag <= 5 { 9 } else { 10 };
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Fragmentum(
                super::enemy::jarilo::fragmentum::Ai::FrigidProwler,
            ))) => {
                had_enhanced = state.attack_bonus_bp > 0;
                state.attack_bonus_bp = 0;
                locked = state.locked_target.take();
            }
            Some(EliteAiKind::Luofu(super::enemy::luofu::Ai::Aurumaton(
                super::enemy::luofu::aurumaton::Ai::AurumatonGatekeeper,
            ))) => {
                // Sanction Rate accumulation persists across weakness break.
            }
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::Troupe(
                super::enemy::penacony::troupe::Ai::SweetGorilla,
            ))) => {
                state.toughness_locked = false;
                if state.enhanced_state {
                    had_enhanced = true;
                    state.enhanced_state = false;
                    state.ai_flag = 6;
                }
            }
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::Order(
                super::enemy::penacony::order::Ai::TomorrowInHarmoniousChords,
            ))) => {
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.ai_flag = 1;
            }
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::Troupe(
                super::enemy::penacony::troupe::Ai::MrDomescreen,
            ))) => {
                // OnModifierOnStack(Break) forces FlopSide = -1 (Fright Channel) and resets AIFlag = 0.
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.ai_flag = 0;
            }
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::Troupe(
                super::enemy::penacony::troupe::Ai::WinderGoon,
            ))) => {
                // OnBeingBreak clears Charge, removes OneMorePerTurn, and resets AIFlag = 1.
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.extra_action_enabled = false;
                state.ai_flag = 1;
            }
            Some(
                EliteAiKind::Penacony(super::enemy::penacony::Ai::Meme(
                    super::enemy::penacony::meme::Ai::InsatiableVanity,
                ))
                | EliteAiKind::Luofu(super::enemy::luofu::Ai::Abundance(
                    super::enemy::luofu::abundance::Ai::WoodenLupus,
                )),
            ) => {
                // Neither Insatiable Vanity nor Wooden Lupus resets AI state on Break.
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::Minions(
                super::enemy::amphoreus::minions::Ai::GoldenBloodPheasant,
            ))) => {
                // MMonster_W4_Turkey_00_Skill02_Power: OnBeingBreak -> RemoveSelfModifier.
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
            }
            Some(EliteAiKind::Erxiang(super::enemy::erxiang::Ai::Minions(
                super::enemy::erxiang::minions::Ai::CivilianMech,
            ))) => {
                // Monster_W3_Clock_03_Initiate_02: OnBeingBreak clears Charge, Is_BeingAttacked, Is_Traitor, resets AIFlag = 1.
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.aux_flag = false;
                state.aux_counter = 0;
                state.ai_flag = 1;
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::Minions(
                super::enemy::amphoreus::minions::Ai::BlackTideAxe,
            ))) => {
                // OnBeingBreak aborts revenge if triggered (handled via abort_black_tide_revenge_if_triggered below).
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::Minions(
                super::enemy::amphoreus::minions::Ai::BlackTideScholar,
            ))) => {
                if state.stealth {
                    had_enhanced = true;
                    state.stealth = false;
                    state.stealth_break_vuln_pending_clear = true;
                    if let EnemyPassiveKind::BlackTideStealth {
                        break_delay_bp,
                        vulnerability_bp,
                    } = passive
                    {
                        state.incoming_vulnerability_bp = vulnerability_bp;
                        extra_break_delay_bp = extra_break_delay_bp.saturating_add(break_delay_bp);
                    }
                }
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::Minions(
                super::enemy::amphoreus::minions::Ai::MirageChild,
            ))) => {
                // OnBeingBreak clears 向蜃楼冲锋 (handled via clear_mirage_command below).
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::ElitesA(
                super::enemy::amphoreus::elites_a::Ai::BlackTideDevourer,
            ))) => {
                // OnBeingBreak: Charge_Enhance clears; Charge_Complete resets AIFlag=4.
                if state.aux_flag {
                    had_enhanced = true;
                    state.aux_flag = false;
                }
                if state.enhanced_state {
                    state.ai_flag = 4;
                }
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::ElitesA(
                super::enemy::amphoreus::elites_a::Ai::BlackTideClaymore,
            ))) => {
                // OnBeingBreak during Duel triggers Skill02_InsertAbility (handled below via finish_claymore_deadlock).
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::ElitesA(
                super::enemy::amphoreus::elites_a::Ai::BlackSunGriffin,
            ))) => {
                // OnBeingBreak: resets AIFlag=1, clears Skill03_Enhance, restores OneMorePerTurn.
                if state.enhanced_state {
                    had_enhanced = true;
                    state.enhanced_state = false;
                }
                state.ai_flag = 1;
                state.extra_action_enabled = true;
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::ElitesA(
                super::enemy::amphoreus::elites_a::Ai::HurricaneMother,
            ))) => {
                // OnBeingBreak during Gestation triggers Skill05_Insert (handled below).
            }
            Some(EliteAiKind::Erxiang(super::enemy::erxiang::Ai::ElitesA(
                super::enemy::erxiang::elites_a::Ai::RockRebel,
            ))) => {
                // MModifier_Monster_W4_Claymore_02_Skill03_Aim: OnBeingBreak removes charge,
                // resets AIFlag = 2, restores OneMorePerTurn.
                if state.enhanced_state {
                    had_enhanced = true;
                    state.enhanced_state = false;
                    state.ai_flag = 2;
                    state.extra_action_enabled = true;
                }
            }
            Some(EliteAiKind::Erxiang(super::enemy::erxiang::Ai::ElitesA(
                super::enemy::erxiang::elites_a::Ai::PalettePeacock,
            ))) => {
                // ColorStateController OnBeingBreak removes +40% AllRes; RemoveOneMore removes OneMorePerTurn.
                state.all_res_bonus_bp = 0;
                state.extra_action_enabled = false;
                if state.peacock_colorful && !state.peacock_pigments.is_empty() {
                    let remaining_pigments = state.peacock_pigments.len();
                    state.peacock_pigments.clear();
                    if let EnemyPassiveKind::PalettePeacock {
                        color_break_max_hp_bp,
                        ..
                    } = passive
                    {
                        peacock_break_hits = Some((remaining_pigments, color_break_max_hp_bp));
                    }
                }
            }
            Some(EliteAiKind::Erxiang(super::enemy::erxiang::Ai::ElitesA(
                super::enemy::erxiang::elites_a::Ai::DawnRanger,
            ))) => {
                // MMonster_W5_Ranger_00_BreakListener + Shield OnBeingBreak:
                // clears Shield, restores OneMorePerTurn, resets AIFlag = 1.
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.toughness_locked = false;
                state.control_immune = false;
                state.aux_counter = 0;
                state.ai_flag = 1;
                state.extra_action_enabled = true;
            }
            Some(EliteAiKind::Erxiang(super::enemy::erxiang::Ai::ElitesB(
                super::enemy::erxiang::elites_b::Ai::XpElite0203,
            ))) => {
                // Monster_XP_Elite02_03_PhaseControl + ChargeEffect: OnBeingBreak clears Charge;
                // if AIFlag == 5, resets AIFlag = 7.
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                if state.ai_flag == 5 {
                    state.ai_flag = 7;
                }
            }
            Some(EliteAiKind::Erxiang(super::enemy::erxiang::Ai::ElitesB(
                super::enemy::erxiang::elites_b::Ai::W5Eater,
            ))) => {
                // MMonster_W5_Eater_00_Skill02_Eater: OnBeingBreak releases devour & grants Skill03 buff (handled below).
            }
            Some(EliteAiKind::Erxiang(super::enemy::erxiang::Ai::ElitesB(
                super::enemy::erxiang::elites_b::Ai::W5Snakeman,
            ))) => {
                // MMonster_W5_Snakeman_00_Break + ChargeEffect: OnBeingBreak resets AIFlag = 1, clears Charge,
                // and removes Fossil01 from all allies with 100% action advance (handled below).
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.ai_flag = 1;
            }
            Some(
                EliteAiKind::Erxiang(super::enemy::erxiang::Ai::ElitesB(
                    super::enemy::erxiang::elites_b::Ai::W4Claymore04,
                ))
                | EliteAiKind::W5Guardian,
            ) => {
                // Beacon uses Honor depletion (not Break) to exit Charge; Guardian does not reset on Break.
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::ElitesB(
                super::enemy::amphoreus::elites_b::Ai::StrifeClaymore,
            ))) => {
                // MModifier_Monster_W4_Claymore_00_Skill03_Aim: OnBeingBreak resets AIFlag=1, restores OneMorePerTurn.
                if state.enhanced_state {
                    had_enhanced = true;
                    state.enhanced_state = false;
                    state.ai_flag = 1;
                    state.extra_action_enabled = true;
                }
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::ElitesB(
                super::enemy::amphoreus::elites_b::Ai::SunGriffin,
            ))) => {
                // MMonster_W4_Griffin_00_Status: OnBeingBreak decrements AIFlag if 2|4, resets to 1 if 5,
                // restores OneMorePerTurn, clears UltraReady & SignOnAvatar.
                if matches!(state.ai_flag, 2 | 4) {
                    state.ai_flag -= 1;
                } else if state.ai_flag == 5 {
                    state.ai_flag = 1;
                }
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.extra_action_enabled = true;
                locked = state.locked_target.take();
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::ElitesB(
                super::enemy::amphoreus::elites_b::Ai::MoonUnicorn,
            ))) => {
                // MMonster_W4_Unicorn_00_Status: OnBeingBreak decrements AIFlag if 2|5, sets 4 if 3,
                // restores OneMorePerTurn, clears UltraReady & SignOnAvatar/SignOnAvatar2.
                if matches!(state.ai_flag, 2 | 5) {
                    state.ai_flag -= 1;
                } else if state.ai_flag == 3 {
                    state.ai_flag = 4;
                }
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.extra_action_enabled = true;
                multi_locked = std::mem::take(&mut state.multi_locked_targets);
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::ElitesA(
                super::enemy::amphoreus::elites_a::Ai::LadyOfCrashingWaves,
            ))) => {
                // MMonster_W4_Manta_00_Charge: OnBeingBreak -> OnDestroy restores OneMorePerTurn & resets AIFlag=1.
                if state.enhanced_state {
                    had_enhanced = true;
                    state.enhanced_state = false;
                    state.ai_flag = 1;
                    state.extra_action_enabled = true;
                }
            }
            Some(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::ElitesB(
                super::enemy::amphoreus::elites_b::Ai::GoldenBloodSerpent,
            ))) => {
                // MMonster_W4_Serpent_00_Charge: OnBeingBreak -> OnDestroy sets AIFlag = (3|4 => 4, else 1),
                // restores OneMorePerTurn, clears charge stacks.
                if state.enhanced_state {
                    had_enhanced = true;
                    state.enhanced_state = false;
                    state.aux_counter = 0;
                    state.extra_action_enabled = true;
                    state.ai_flag = if matches!(state.ai_flag, 3 | 4) { 4 } else { 1 };
                }
            }
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::Meme(
                super::enemy::penacony::meme::Ai::MirrorMeme,
            ))) => {
                // 3012010: revert copied form on Weakness Break.
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.dynamic_weaknesses = [false; Element::COUNT];
                state.mirror_copied_element = None;
                state.mirror_copied_multiplier_bp = 0;
                state.mirror_copied_sp_milli = 0;
                state.mirror_copied_blast = false;
                state.ai_flag = 1;
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Boss(
                super::enemy::jarilo::bosses::Ai::Cocolia,
            ))) => {
                // Boss_Cocolia_P1_StanceBreakInsert: cancel charge & Skill05 buff, reset AIFlag=1.
                had_enhanced = state.enhanced_state || state.enhanced_damage_bonus_bp > 0;
                state.enhanced_state = false;
                state.enhanced_damage_bonus_bp = 0;
                state.ai_flag = 1;
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Boss(
                super::enemy::jarilo::bosses::Ai::Gepard,
            ))) => {
                // MMonster_W1_Gepard_00_ListenSelfBreak: reset Gepard_AICounter = 1.
                state.ai_flag = 1;
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Boss(
                super::enemy::jarilo::bosses::Ai::Bronya,
            ))) => {
                // MMonster_W1_Bronya_00_ListenSelfBreak: +50% break delay, reset SummonMode=0, Act2=2.
                extra_break_delay_bp = extra_break_delay_bp.saturating_add(5_000);
                state.aux_flag = false;
                state.ai_flag = 2;
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Boss(
                super::enemy::jarilo::bosses::Ai::Svarog,
            ))) => {
                // Svarog does not reset DecisionFlag on Break.
            }
            Some(EliteAiKind::SvarogArm) => {
                // Monster_W1_SvarogPart_00_Break: +50% break delay; capture released below.
                extra_break_delay_bp = extra_break_delay_bp.saturating_add(5_000);
                had_enhanced = state.enhanced_state || state.svarog_captured_ally.is_some();
                state.enhanced_state = false;
                state.aux_flag = true;
            }
            _ if matches!(
                passive,
                EnemyPassiveKind::PerformancePoint { .. }
                    | EnemyPassiveKind::MagicalTroupeWeather { .. }
            ) =>
            {
                // IPC Grunts (8032010 / 8032020) and Magical Troupe (5012100) do not reset
                // enhanced_state on Weakness Break (Magical Troupe reverts Sun -> Rain at own turn start).
            }
            Some(EliteAiKind::Luofu(super::enemy::luofu::Ai::Boss(
                super::enemy::luofu::bosses::Ai::Yanqing,
            ))) => {
                // MMonster_W2_Yanqing_00_RemoveOneMore: OnBeingBreak decrements even AICounter {2,4,6,8} by 1.
                if matches!(state.ai_flag, 2 | 4 | 6 | 8) {
                    state.ai_flag -= 1;
                }
                had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
            }
            Some(EliteAiKind::Luofu(super::enemy::luofu::Ai::Boss(
                super::enemy::luofu::bosses::Ai::Kafka,
            )))
            | Some(EliteAiKind::Luofu(super::enemy::luofu::Ai::Boss(
                super::enemy::luofu::bosses::Ai::Xuanlu,
            ))) => {}
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::BossesA(
                super::enemy::penacony::bosses_a::Ai::DeathMeme,
            ))) => {
                // 3014020 忆域迷因「何物朝向死亡」: Break removes 锋锐悼词 & 白日西沉; preserves ai_flag and 夜幕将临.
                had_enhanced = state.temp_damage_stacks > 0 || state.death_sunset_active;
                state.temp_damage_stacks = 0;
                state.temp_damage_per_stack_bp = 0;
                state.temp_damage_expires_after_turn = 0;
                state.death_sunset_active = false;
                state.death_sunset_stacks = 0;
            }
            Some(EliteAiKind::DeathTomb) => {}
            Some(EliteAiKind::Penacony(super::enemy::penacony::Ai::BossesB(
                super::enemy::penacony::bosses_b::Ai::Sam,
            ))) => {}
            _ => {
                state.ai_phase = 1;
                state.ai_flag = 1;
                had_enhanced = state.enhanced_state || state.attack_bonus_bp > 0;
                state.enhanced_state = false;
                state.attack_bonus_bp = 0;
                locked = state.locked_target.take();
                had_counter = state.counter_stance;
                state.counter_stance = false;
                state.counter_attack = None;
            }
        }

        let mut transferred_pp: Option<(u8, u32)> = None;
        match passive {
            EnemyPassiveKind::Safeguard {
                extra_break_delay_bp: delay_bp,
                broken_vulnerability_bp,
                ..
            } => {
                if state.damage_reduction_bp > 0 {
                    had_enhanced = true;
                }
                state.damage_reduction_bp = 0;
                state.incoming_vulnerability_bp = broken_vulnerability_bp;
                applied_safeguard_vuln = broken_vulnerability_bp > 0;
                extra_break_delay_bp = extra_break_delay_bp.saturating_add(delay_bp);
            }
            EnemyPassiveKind::MoonRage { .. } if state.moon_rage => {
                state.moon_rage = false;
                state.speed_ratio_bonus_bp = 0;
                had_enhanced = true;
            }
            EnemyPassiveKind::HoolayWarhead { .. } => {
                state.ai_flag = 1;
                if state.moon_rage {
                    state.moon_rage = false;
                    state.speed_ratio_bonus_bp = 0;
                    state.hoolay_bloodlust = 0;
                    had_enhanced = true;
                }
            }
            EnemyPassiveKind::StarcrusherCarapace {
                break_vuln_stacks,
                break_vuln_per_stack_bp,
                break_vuln_max_stacks,
                break_vuln_turns,
                ..
            } if state.enhanced_state => {
                state.enhanced_state = false;
                state.damage_reduction_bp = 0;
                if state.aux_flag && state.ai_flag == 3 {
                    // Breaking during Phase 2 孕灾虫甲 cancels 坍星之卵 charge.
                    state.ai_flag = 4;
                }
                state.aux_flag = false;
                had_enhanced = true;
                let boss_max_toughness = self.plan.units[target].kit.max_toughness();
                starcrusher_break_splash = Some((
                    boss_max_toughness,
                    break_vuln_stacks,
                    break_vuln_per_stack_bp,
                    break_vuln_max_stacks,
                    break_vuln_turns,
                ));
            }
            EnemyPassiveKind::PerformancePoint { .. }
                if state.performance_points > 0 && !state.performance_point_transferred =>
            {
                let stacks = state.performance_points;
                let per_stack_bp = state.performance_point_damage_bp;
                state.performance_points = 0;
                state.performance_point_damage_bp = 0;
                state.performance_point_transferred = true;
                had_enhanced = true;
                transferred_pp = Some((stacks, per_stack_bp));
            }
            _ => {}
        }

        if matches!(passive, EnemyPassiveKind::SamSecondaryCombustion { .. })
            && self.units[target].enemy_state.enhanced_state
        {
            self.exit_sam_secondary_combustion(target, actor, false);
        }

        if let Some((stacks, per_stack_bp)) = transferred_pp {
            let recipient = self.memosprite_owner(actor).unwrap_or(actor);
            self.grant_ally_performance_points(target, recipient, stacks, per_stack_bp);
        }
        if matches!(passive, EnemyPassiveKind::W5EaterRumination)
            && self.units[target].enemy_state.eater_devour.is_some()
        {
            let recipient = self.memosprite_owner(actor).unwrap_or(actor);
            let reward = self.allies().contains(&recipient).then_some(recipient);
            self.release_eater_devour(target, reward);
        }
        if matches!(passive, EnemyPassiveKind::W5SnakemanBreakCleanse) {
            self.clear_beast_venom_from(target, true);
        }
        if matches!(passive, EnemyPassiveKind::SvarogRobotArm) {
            self.release_svarog_capture(target, true);
        }
        {
            let state = &mut self.units[target].enemy_state;
            let before = state.dispellable_buffs.len();
            state
                .dispellable_buffs
                .retain(|b| !matches!(b, EnemyBuffKind::ZandarPermanentFastAction));
            if state.dispellable_buffs.len() < before {
                state.zandar_in_fast_action_turn = false;
            }
        }
        if let EnemyPassiveKind::JudgeOfOblivionPassive {
            break_delay_bp,
            broken_vuln_bp,
            break_self_dmg_bp,
            ..
        } = passive
            && self.units[target].enemy_state.toughness_layers_remaining <= 1
        {
            let had_charge02 = self.units[target]
                .enemy_state
                .judge_of_oblivion_charge02_active;
            {
                let state = &mut self.units[target].enemy_state;
                state.damage_reduction_bp = 0;
                if !state.judge_of_oblivion_broken_vuln_active {
                    state.judge_of_oblivion_broken_vuln_active = true;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_add(broken_vuln_bp);
                }
                if had_charge02 {
                    state.judge_of_oblivion_charge02_active = false;
                    state.judge_of_oblivion_charge02_target = None;
                    if state.boss_phase >= 2 && state.ai_flag == 4 {
                        state.ai_flag = 5;
                    }
                }
            }
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(actor),
                Some(target),
            );
            if had_charge02 {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(target),
                    Some(target),
                );
            }
            if self.units[target].hp > 0 && break_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(break_delay_bp));
                self.shift_gauge(actor, target, delayed, false);
            }
            if self.units[target].hp > 0 && break_self_dmg_bp > 0 {
                let self_dmg = percentage_of(self.effective_max_hp(target), break_self_dmg_bp);
                if self_dmg > 0 {
                    let before = self.units[target].hp;
                    let after = before.saturating_sub(self_dmg);
                    let loss = before - after;
                    self.units[target].hp = after;
                    self.enemy_hp_lost = self.enemy_hp_lost.saturating_add(loss);
                    self.emit(
                        EventKind::Damage {
                            kind: DamageKind::Additional,
                            amount: loss,
                            hp_loss: loss,
                            absorbed: 0,
                            critical: false,
                        },
                        Some(target),
                        Some(target),
                    );
                    if after == 0 && !self.try_boss_phase_transition(target) {
                        self.confirm_defeat(actor, target);
                    }
                }
            }
        }
        if let EnemyPassiveKind::AsDoomsdayPart {
            has_safeguard: true,
            broken_vuln_bp,
            broken_delay_bp,
            ..
        } = passive
        {
            {
                let state = &mut self.units[target].enemy_state;
                state.damage_reduction_bp = 0;
                if !state.as_doomsday_broken_vuln_active {
                    state.as_doomsday_broken_vuln_active = true;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_add(broken_vuln_bp);
                }
            }
            if self.units[target].hp > 0 && broken_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(broken_delay_bp.min(u32::from(u16::MAX)) as u16));
                self.shift_gauge(actor, target, delayed, false);
            }
        }
        if let EnemyPassiveKind::AsStarcrusherBoss {
            broken_vuln_bp,
            broken_delay_bp,
            break_vuln_stacks,
            break_vuln_per_stack_bp,
            break_vuln_max_stacks,
            break_vuln_turns,
            ..
        } = passive
            && self.units[target].enemy_state.toughness_layers_remaining <= 1
        {
            {
                let state = &mut self.units[target].enemy_state;
                state.damage_reduction_bp = 0;
                state.as_starcrusher_charged = false;
                state.toughness_locked = false;
                if !state.as_starcrusher_broken_vuln_active {
                    state.as_starcrusher_broken_vuln_active = true;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_add(broken_vuln_bp);
                }
            }
            if self.units[target].hp > 0 && broken_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(broken_delay_bp.min(u32::from(u16::MAX)) as u16));
                self.shift_gauge(actor, target, delayed, false);
            }
            self.as_grant_break_party_reward(target);
            // 虫海吞噬: on Break, deals Quantum DMG, applies Vuln, and breaks all other enemies.
            let mates: Vec<_> = self
                .enemies()
                .filter(|&unit| unit != target && self.is_targetable(unit))
                .collect();
            for mate in mates {
                if self.units[mate].hp == 0 {
                    continue;
                }
                self.apply_swarm_vulnerability(
                    target,
                    mate,
                    break_vuln_stacks,
                    break_vuln_per_stack_bp,
                    break_vuln_max_stacks,
                    break_vuln_turns,
                );
                let cur_t = self.units[mate].toughness;
                if cur_t > 0 && !self.units[mate].enemy_state.toughness_locked {
                    self.set_toughness(actor, mate, 0);
                    self.resolve_weakness_break(
                        actor,
                        mate,
                        Element::Quantum,
                        None,
                        self.plan.units[actor].stats,
                    );
                }
            }
        }
        if let EnemyPassiveKind::AsCocoliaBoss {
            broken_vuln_bp,
            broken_delay_bp,
            ..
        } = passive
        {
            {
                let state = &mut self.units[target].enemy_state;
                state.damage_reduction_bp = 0;
                state.as_cocolia_charged = false;
                if !state.as_cocolia_broken_vuln_active {
                    state.as_cocolia_broken_vuln_active = true;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_add(broken_vuln_bp);
                }
            }
            if self.units[target].hp > 0 && broken_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(broken_delay_bp.min(u32::from(u16::MAX)) as u16));
                self.shift_gauge(actor, target, delayed, false);
            }
            self.as_grant_break_party_reward(target);
        }
        if matches!(passive, EnemyPassiveKind::AsCocoliaGepard { .. })
            && self.units[target]
                .enemy_state
                .as_cocolia_gepard_guard_active
        {
            self.units[target]
                .enemy_state
                .as_cocolia_gepard_guard_active = false;
            self.as_cocolia_unlock_boss_toughness(target);
        }
        if matches!(passive, EnemyPassiveKind::AsCocoliaIceEdge { .. }) {
            self.as_cocolia_clear_edge_lock(target);
        }
        match passive {
            EnemyPassiveKind::AsKafkaDominator { .. } => {
                self.as_kafka_on_steadfast_broken(actor, target);
            }
            EnemyPassiveKind::AsImmortalDeer { .. }
                if self.units[target].enemy_state.toughness_layers_remaining <= 1 =>
            {
                self.as_immortal_on_steadfast_broken(actor, target);
            }
            EnemyPassiveKind::AsHoolayAlpha { .. } => {
                self.as_hoolay_on_steadfast_broken(actor, target);
            }
            _ => {
                self.as_kafka_on_summon_broken(actor, target);
            }
        }
        if let EnemyPassiveKind::SundayChoir {
            p3_break_delay_bp,
            echo_break_delay_bp,
            shield_ratio_bp,
            ..
        } = passive
        {
            self.grant_sunday_team_shield(target, shield_ratio_bp);
            let extra_delay_bp = if self.units[target].enemy_state.boss_phase >= 3 {
                p3_break_delay_bp
            } else {
                echo_break_delay_bp
            };
            if self.units[target].hp > 0 && extra_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(extra_delay_bp));
                self.shift_gauge(actor, target, delayed, false);
            }
        }
        if let EnemyPassiveKind::SundayEchoSharedHp { break_delay_bp } = passive
            && self.units[target].hp > 0
            && break_delay_bp > 0
        {
            let delayed = self.units[target]
                .gauge_quanta
                .saturating_add(gauge_for(break_delay_bp));
            self.shift_gauge(actor, target, delayed, false);
        }
        if matches!(passive, EnemyPassiveKind::AquilaBoss { .. })
            && self.units[target].enemy_state.boss_phase == 2
        {
            let total_thunder = self.units[target]
                .enemy_state
                .aquila_thunder_dark
                .saturating_add(self.units[target].enemy_state.aquila_thunder_light);
            if total_thunder > 0 || self.units[target].enemy_state.aquila_ionized {
                {
                    let state = &mut self.units[target].enemy_state;
                    state.aquila_thunder_dark = 0;
                    state.aquila_thunder_light = 0;
                    state.aquila_ionized = false;
                    state.enhanced_state = false;
                    state.ai_flag = 1;
                }
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(target),
                );
                if total_thunder > 0 && self.units[target].hp > 0 {
                    self.aquila_deal_thunder_self_damage(actor, target, total_thunder);
                }
            }
        }
        if let EnemyPassiveKind::AquilaSunThunderCrow {
            temp_shift,
            thunder_shift,
        } = passive
            && let Some(owner) = self.units[target].enemy_state.summon_owner
            && self.units[owner].hp > 0
        {
            if self.units[owner].enemy_state.boss_phase <= 1 {
                self.units[owner].enemy_state.aquila_temperature = self.units[owner]
                    .enemy_state
                    .aquila_temperature
                    .saturating_sub(temp_shift);
            } else if self.units[owner].enemy_state.boss_phase == 2 {
                self.units[owner].enemy_state.aquila_thunder_dark = self.units[owner]
                    .enemy_state
                    .aquila_thunder_dark
                    .saturating_sub(thunder_shift);
            }
        }
        if let EnemyPassiveKind::AntiCreatorCore {
            break_hate_reduce_bp,
            ..
        } = passive
            && self.units[target].hp > 0
            && break_hate_reduce_bp > 0
        {
            self.anti_creator_reduce_hate(target, break_hate_reduce_bp);
        }
        if let EnemyPassiveKind::AsFeixiaoShadowGeneral {
            broken_vuln_bp,
            break_delay_bp,
            break_heal_bp,
            ..
        } = passive
        {
            self.as_feixiao_on_boss_broken(
                actor,
                target,
                broken_vuln_bp,
                break_delay_bp,
                break_heal_bp,
            );
        }
        if let EnemyPassiveKind::AsFeixiaoPart { .. } = passive {
            self.as_feixiao_on_part_broken(actor, target);
        }
        if let EnemyPassiveKind::AsInstigatorPhantylia {
            broken_vuln_bp,
            break_delay_bp,
            break_heal_bp,
            ..
        } = passive
        {
            self.as_instigator_on_boss_broken(
                actor,
                target,
                broken_vuln_bp,
                break_delay_bp,
                break_heal_bp,
            );
        }
        if let EnemyPassiveKind::AsInstigatorAbundanceLotus { .. } = passive {
            self.units[target].enemy_state.damage_reduction_bp = 0;
        }
        if let EnemyPassiveKind::AsInstigatorDestructionLotus {
            break_delay_bp,
            broken_vuln_bp,
            ..
        } = passive
        {
            let state = &mut self.units[target].enemy_state;
            state.damage_reduction_bp = 0;
            if !state.as_instigator_lotus_broken_vuln_active {
                state.as_instigator_lotus_broken_vuln_active = true;
                state.incoming_vulnerability_bp = state
                    .incoming_vulnerability_bp
                    .saturating_add(broken_vuln_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::Vulnerability),
                    Some(actor),
                    Some(target),
                );
            }
            if self.units[target].hp > 0 && break_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(u16::try_from(break_delay_bp).unwrap_or(5_000)));
                self.shift_gauge(actor, target, delayed, false);
            }
        }
        if let Some((
            boss_max_toughness,
            vuln_stacks,
            vuln_per_stack_bp,
            vuln_max_stacks,
            vuln_turns,
        )) = starcrusher_break_splash
        {
            let teammates: Vec<_> = self
                .enemies()
                .filter(|&unit| unit != target && self.units[unit].hp > 0)
                .collect();
            for mate in teammates {
                if self.units[mate].hp == 0 {
                    continue;
                }
                let current_toughness = self.units[mate].toughness;
                if current_toughness > 0 && !self.units[mate].enemy_state.toughness_locked {
                    let next_toughness = current_toughness.saturating_sub(boss_max_toughness);
                    self.set_toughness(actor, mate, next_toughness);
                    if next_toughness == 0 {
                        self.on_enemy_weakness_broken(actor, mate);
                    }
                }
                if self.units[mate].hp > 0 {
                    self.apply_swarm_vulnerability(
                        target,
                        mate,
                        vuln_stacks,
                        vuln_per_stack_bp,
                        vuln_max_stacks,
                        vuln_turns,
                    );
                }
            }
        }

        if let Some((remaining_pigments, color_break_max_hp_bp)) = peacock_break_hits {
            let per_slot_loss = percentage_of(self.effective_max_hp(target), color_break_max_hp_bp);
            for _ in 0..remaining_pigments {
                if self.units[target].hp == 0 {
                    break;
                }
                let loss = self.units[target].hp.min(per_slot_loss);
                if loss > 0 {
                    self.units[target].hp -= loss;
                    self.enemy_hp_lost = self.enemy_hp_lost.saturating_add(loss);
                    self.emit(
                        EventKind::Damage {
                            kind: DamageKind::Additional,
                            amount: loss,
                            hp_loss: loss,
                            absorbed: 0,
                            critical: false,
                        },
                        Some(target),
                        Some(target),
                    );
                }
            }
        }

        if matches!(passive, EnemyPassiveKind::SupportingFire { .. }) {
            self.clear_supporting_fire_from(target);
        }

        if matches!(
            elite_kind,
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Fragmentum(
                super::enemy::jarilo::fragmentum::Ai::GuardianShadow
            )))
        ) {
            self.clear_edicts_from(target);
        }
        if matches!(
            elite_kind,
            Some(EliteAiKind::Luofu(super::enemy::luofu::Ai::Borisin(
                super::enemy::luofu::borisin::Ai::HowlingCasket
            )))
        ) || matches!(
            passive,
            EnemyPassiveKind::MoonRage { .. } | EnemyPassiveKind::HoolayWarhead { .. }
        ) {
            self.refresh_moon_rage_countdown();
        }
        if matches!(passive, EnemyPassiveKind::YanqingFlyingSword) && self.units[target].hp > 0 {
            self.confirm_defeat(actor, target);
        }

        if had_enhanced {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(target),
            );
        }
        if applied_safeguard_vuln {
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(actor),
                Some(target),
            );
        }
        if let Some(locked_unit) = locked {
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(actor),
                Some(locked_unit),
            );
        }
        for locked_unit in multi_locked {
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(actor),
                Some(locked_unit),
            );
        }
        if had_counter {
            self.emit(
                EventKind::StatusExpired(StatusKind::CounterStance),
                Some(actor),
                Some(target),
            );
        }
        if extra_break_delay_bp > 0 {
            self.delay_action(actor, target, extra_break_delay_bp);
        }
        self.abort_black_tide_revenge_if_triggered(target);
        if self.is_official_enemy_id(target, "4052020")
            && self.units[target].enemy_state.enhanced_state
        {
            self.clear_mirage_command(target);
        }
        if self.is_official_enemy_id(target, "4033020")
            && self.units[target].enemy_state.deadlock_target.is_some()
        {
            self.finish_claymore_deadlock(target, true);
        }
        if self.is_official_enemy_id(target, "4053020")
            && self.units[target].enemy_state.enhanced_state
            && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
            && let EnemyPassiveKind::HurricaneMother {
                weak_hp_ratio_bp,
                weak_def_down_bp,
                weak_delay_bp,
                self_hp_loss_bp,
                ..
            } = kit.passive
        {
            let remaining = self.units[target].enemy_state.unicorn_summon_count;
            self.unicorn_summon_weakened(
                target,
                remaining,
                weak_hp_ratio_bp,
                weak_def_down_bp,
                weak_delay_bp,
                self_hp_loss_bp,
            );
        }
    }

    pub(super) fn on_enemy_toughness_recovered(&mut self, actor: usize) {
        let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit else {
            return;
        };
        match kit.passive {
            EnemyPassiveKind::Safeguard {
                damage_reduction_bp,
                ..
            } => {
                let had_vuln = self.units[actor].enemy_state.incoming_vulnerability_bp > 0;
                self.units[actor].enemy_state.incoming_vulnerability_bp = 0;
                self.units[actor].enemy_state.damage_reduction_bp = damage_reduction_bp;
                if had_vuln {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::Vulnerability),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
            EnemyPassiveKind::StoveHeating { .. } => {
                let state = &mut self.units[actor].enemy_state;
                state.aux_flag = false;
                state.ai_flag = 1;
                state.extra_action_enabled = true;
            }
            EnemyPassiveKind::JuvenileStingSplit { .. }
            | EnemyPassiveKind::SamJuvenileSting { .. } => {
                self.units[actor].enemy_state.aux_flag = true;
            }
            EnemyPassiveKind::PalettePeacock {
                all_res_bonus_bp, ..
            } => {
                let was_colorful = {
                    let state = &mut self.units[actor].enemy_state;
                    state.all_res_bonus_bp = all_res_bonus_bp;
                    let had = std::mem::replace(&mut state.peacock_colorful, false);
                    if had {
                        state.min_toughness_one = true;
                        state.extra_action_enabled = false;
                        state.dynamic_weaknesses = [false; Element::COUNT];
                        state.dynamic_res_delta_bp = [0; Element::COUNT];
                        state.peacock_pigments.clear();
                    }
                    had
                };
                if was_colorful {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
            }
            _ => {}
        }
    }

    pub(super) fn check_enemy_dot_charge_monitors(&mut self) {
        let any_ally_has_dot = self
            .party_units()
            .any(|unit| self.can_enemy_target(unit) && self.has_any_dot(unit));
        if any_ally_has_dot {
            return;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 || self.enemy_turn == Some(enemy) {
                continue;
            }
            let is_monitor = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::DotChargeMonitor
            );
            if is_monitor && self.units[enemy].enemy_state.enhanced_state {
                self.cancel_enemy_dot_charge(enemy);
            }
        }
    }

    fn cancel_enemy_dot_charge(&mut self, enemy: usize) {
        let state = &mut self.units[enemy].enemy_state;
        state.ai_flag = 7;
        let was_enhanced = std::mem::replace(&mut state.enhanced_state, false);
        let locked = std::mem::take(&mut state.multi_locked_targets);
        for unit in locked {
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(enemy),
                Some(unit),
            );
        }
        if was_enhanced {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(enemy),
                Some(enemy),
            );
        }
    }

    pub(super) fn on_enemy_attack_completed(&mut self, actor: usize) {
        if self.units[actor].hp > 0
            && let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
            && let EnemyPassiveKind::PerformancePoint {
                damage_per_stack_bp,
                max_stacks,
            } = kit.passive
        {
            let state = &mut self.units[actor].enemy_state;
            if state.performance_points > 0 {
                state.performance_points = 0;
                state.performance_point_damage_bp = 0;
                if !state.enhanced_state && state.total_damage_bonus_bp() == 0 {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
            } else {
                state.performance_points = 1_u8.min(max_stacks);
                state.performance_point_damage_bp = damage_per_stack_bp;
                state.performance_point_transferred = false;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
        }
        if self.units[actor].hp > 0
            && self.units[actor].enemy_state.moon_rage
            && let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
            && let EnemyPassiveKind::MoonRage {
                after_attack_heal_max_hp_bp,
                ..
            } = kit.passive
            && after_attack_heal_max_hp_bp > 0
        {
            let amount = percentage_of(self.effective_max_hp(actor), after_attack_heal_max_hp_bp);
            self.heal_unit(actor, actor, amount);
        }
        if self.units[actor].hp > 0
            && self.units[actor].enemy_state.deadlock_target.is_some()
            && self.units[actor].enemy_state.deadlock_powerup_bp > 0
        {
            let per_stack = self.units[actor].enemy_state.deadlock_powerup_bp;
            self.units[actor]
                .enemy_state
                .add_temp_damage_stack(per_stack, u8::MAX, u32::MAX);
        }
        if self.units[actor].hp > 0 && self.is_official_enemy_id(actor, "4033030") {
            self.trigger_griffin_shadow_followups(actor);
        }
        self.as_hoolay_on_enemy_attack();
        if self.enemy_moon_rage_active {
            self.on_hoolay_enemy_attack_in_moon_rage();
            return;
        }
        let threshold = self.enemies().find_map(|enemy| {
            if self.units[enemy].hp == 0 {
                return None;
            }
            let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit else {
                return None;
            };
            match kit.passive {
                EnemyPassiveKind::MoonRage { threshold, .. } if threshold > 0 => Some(threshold),
                EnemyPassiveKind::HoolayWarhead {
                    moon_rage_threshold,
                    ..
                } if moon_rage_threshold > 0 => Some(moon_rage_threshold),
                _ => None,
            }
        });
        let Some(threshold) = threshold else {
            return;
        };
        self.enemy_bloodlust_stacks = self.enemy_bloodlust_stacks.saturating_add(1);
        if self.enemy_bloodlust_stacks >= threshold {
            self.enter_enemy_moon_rage();
        }
    }

    fn enter_enemy_moon_rage(&mut self) {
        self.enemy_bloodlust_stacks = 0;
        self.enemy_moon_rage_active = true;
        self.enemy_moon_rage_countdown = Some(super::SummonTurn::with_action_advance(
            "moon_rage",
            70_000_000,
            false,
        ));
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let boss_phase = self.units[enemy].enemy_state.boss_phase;
            let rage_spec = match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::MoonRage { speed_bonus_bp, .. } => {
                        Some((speed_bonus_bp, None))
                    }
                    EnemyPassiveKind::HoolayWarhead {
                        phase1_speed_bp,
                        phase2_speed_bp,
                        start_bloodlust,
                        ..
                    } => {
                        let speed = if boss_phase >= 2 {
                            phase2_speed_bp
                        } else {
                            phase1_speed_bp
                        };
                        Some((speed, Some(start_bloodlust)))
                    }
                    _ => None,
                },
                _ => None,
            };
            if let Some((speed_bonus_bp, hoolay_start_bloodlust)) = rage_spec {
                let state = &mut self.units[enemy].enemy_state;
                let was_raging = state.moon_rage;
                state.moon_rage = true;
                state.speed_ratio_bonus_bp = speed_bonus_bp;
                if let Some(start_bloodlust) = hoolay_start_bloodlust {
                    state.hoolay_bloodlust = start_bloodlust;
                    if boss_phase >= 2 {
                        state.ai_flag = 5;
                    }
                }
                if !was_raging {
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(enemy),
                        Some(enemy),
                    );
                }
                if hoolay_start_bloodlust.is_some() {
                    self.advance(enemy, 10_000);
                }
            }
        }
    }

    pub(super) fn end_enemy_moon_rage(&mut self) {
        self.enemy_moon_rage_active = false;
        self.enemy_moon_rage_countdown = None;
        self.enemy_bloodlust_stacks = 0;
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            let is_hoolay = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::HoolayWarhead { .. })
            );
            let state = &mut self.units[enemy].enemy_state;
            if state.moon_rage {
                state.moon_rage = false;
                state.speed_ratio_bonus_bp = 0;
                state.hoolay_bloodlust = 0;
                if is_hoolay {
                    state.ai_flag = 1;
                }
                if self.units[enemy].hp > 0 {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(enemy),
                        Some(enemy),
                    );
                }
            }
        }
    }

    pub(super) fn activate_initial_war_armor_halos(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        let mut activated = false;
        for enemy in enemies {
            if self.units[enemy].hp > 0
                && self.units[enemy].enemy_state.has_war_armor()
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(
                            kit.passive,
                            EnemyPassiveKind::WarArmor {
                                choir_halo_bonus_layers,
                                ..
                            } if choir_halo_bonus_layers > 0
                        )
                )
            {
                self.units[enemy].enemy_state.war_armor_halo_active = true;
                activated = true;
                break;
            }
        }
        if activated {
            self.refresh_war_armor_halos(true);
        }
    }

    pub(super) fn refresh_war_armor_halos(&mut self, add_current_delta: bool) {
        let enemies: Vec<_> = self.enemies().collect();
        let active_choirs: Vec<(usize, u8)> = enemies
            .iter()
            .copied()
            .filter_map(|enemy| {
                if self.units[enemy].hp == 0
                    || !self.units[enemy].enemy_state.war_armor_halo_active
                    || !self.units[enemy].enemy_state.has_war_armor()
                {
                    return None;
                }
                match &self.plan.units[enemy].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::WarArmor {
                            choir_halo_bonus_layers,
                            ..
                        } if choir_halo_bonus_layers > 0 => Some((enemy, choir_halo_bonus_layers)),
                        _ => None,
                    },
                    _ => None,
                }
            })
            .collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let has_war_armor_passive = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(
                        kit.passive,
                        EnemyPassiveKind::WarArmor { .. } | EnemyPassiveKind::NikadorBoss { .. }
                    )
            );
            if !has_war_armor_passive {
                continue;
            }
            let new_bonus = active_choirs
                .iter()
                .filter(|&&(source, _)| source != enemy)
                .map(|&(_, bonus)| bonus)
                .max()
                .unwrap_or(0);
            let state = &mut self.units[enemy].enemy_state;
            let old_bonus = state.war_armor_halo_bonus;
            state.war_armor_halo_bonus = new_bonus;
            if add_current_delta && new_bonus > old_bonus && state.war_armor_layers > 0 {
                let delta = new_bonus - old_bonus;
                let max_layers = state.effective_war_armor_max();
                state.war_armor_layers =
                    state.war_armor_layers.saturating_add(delta).min(max_layers);
            } else {
                let max_layers = state.effective_war_armor_max();
                state.war_armor_layers = state.war_armor_layers.min(max_layers);
            }
        }
    }

    fn clear_scholar_preach_from(&mut self, source: usize) {
        if matches!(
            &self.plan.units[source].kit,
            Kit::OfficialEnemy(kit)
                if matches!(kit.selector, EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::enemy::amphoreus::Ai::Minions(super::enemy::amphoreus::minions::Ai::Scholar))))
        ) {
            self.units[source].enemy_state.enhanced_state = false;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            let before = self.units[enemy].enemy_state.dispellable_buffs.len();
            self.units[enemy].enemy_state.dispellable_buffs.retain(|buff| {
                !matches!(buff, EnemyBuffKind::ScholarPreach { source: s, .. } if *s == source)
            });
            if self.units[enemy].enemy_state.dispellable_buffs.len() < before
                && self.units[enemy].hp > 0
            {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(source),
                    Some(enemy),
                );
            }
        }
    }

    #[expect(clippy::too_many_lines)]
    fn on_official_enemy_defeated(&mut self, dead_enemy: usize, killer: usize) {
        if self.dispatch_enemy_defeated(dead_enemy, killer) {
            return;
        }
        self.units[dead_enemy].enemy_state.supported_by.clear();
        self.units[dead_enemy].enemy_state.vanity_crown = None;
        self.units[dead_enemy].enemy_state.vanity_attack_damage = 0;
        self.units[dead_enemy].enemy_state.guarded_by = None;
        self.units[dead_enemy].enemy_state.guard_triggered_in_attack = false;
        let guarded_by_dead: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != dead_enemy
                    && !self.units[unit].enemy_state.guard_triggered_in_attack
                    && matches!(
                        self.units[unit].enemy_state.guarded_by,
                        Some((guardian, _)) if guardian == dead_enemy
                    )
            })
            .collect();
        for unit in guarded_by_dead {
            self.units[unit].enemy_state.guarded_by = None;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(dead_enemy),
                Some(unit),
            );
        }
        self.clear_supporting_fire_from(dead_enemy);
        self.clear_team_target_lock_from(dead_enemy, None);
        self.clear_taunt_from(dead_enemy);
        self.clear_scholar_preach_from(dead_enemy);
        if std::mem::replace(
            &mut self.units[dead_enemy].enemy_state.war_armor_halo_active,
            false,
        ) {
            self.refresh_war_armor_halos(false);
        }
        self.refresh_shape_shifter_draining_hit();
        self.units[dead_enemy].enemy_state.stealth = false;
        self.units[dead_enemy]
            .enemy_state
            .stealth_break_vuln_pending_clear = false;
        self.check_clear_stealth_if_all_stealthed();
        if self.is_official_enemy_id(dead_enemy, "4052020")
            && self.units[dead_enemy].enemy_state.enhanced_state
        {
            self.clear_mirage_command(dead_enemy);
        } else {
            self.check_clear_mirage_command_if_alone();
        }
        if self.is_official_enemy_id(dead_enemy, "4052020") {
            self.check_unicorn_ultra_ready_clear();
        }
        if self.units[dead_enemy].enemy_state.deadlock_target.is_some() {
            self.finish_claymore_deadlock(dead_enemy, false);
        }
        if self.units[dead_enemy].enemy_state.shadow_archer
            && let Some(owner) = self.units[dead_enemy].enemy_state.summon_owner
            && self.units[owner].hp > 0
        {
            let loss_bp = self.units[dead_enemy].enemy_state.shadow_death_hp_loss_bp;
            let loss = percentage_of(self.effective_max_hp(owner), loss_bp);
            if loss > 0 {
                let hp_before = self.units[owner].hp;
                let hp_after = hp_before.saturating_sub(loss);
                self.units[owner].hp = hp_after;
                if hp_after == 0 {
                    self.clear_defeated_effects(owner);
                    self.emit(EventKind::UnitDefeated, Some(dead_enemy), Some(owner));
                    self.on_official_enemy_defeated(owner, killer);
                }
            }
        }
        self.trigger_black_tide_revenge_on_enemy_death(dead_enemy);
        // Sun Griffin Debuff_Avatar_Status: when an ally defeats an enemy, dispel 1 Sun Mark
        // (preferring the killer, else 1 random marked ally).
        if self.is_party_unit(killer) {
            if self.units[killer].sun_mark_owner.take().is_some() {
                self.emit(
                    EventKind::StatusExpired(StatusKind::TargetLock),
                    Some(killer),
                    Some(killer),
                );
            } else {
                let marked: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.units[unit].hp > 0 && self.units[unit].sun_mark_owner.is_some()
                    })
                    .collect();
                if !marked.is_empty() {
                    let chosen = marked[self.rng.below(marked.len() as u64) as usize];
                    self.units[chosen].sun_mark_owner = None;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(killer),
                        Some(chosen),
                    );
                }
            }
        }
        // Clear Sun/Moon marks owned by the defeated Griffin/Unicorn (RemoveWhenCasterDead).
        let party_units: Vec<_> = self.party_units().collect();
        for unit in party_units {
            if self.units[unit].sun_mark_owner == Some(dead_enemy) {
                self.units[unit].sun_mark_owner = None;
                self.emit(
                    EventKind::StatusExpired(StatusKind::TargetLock),
                    Some(dead_enemy),
                    Some(unit),
                );
            }
            if self.units[unit].moon_mark_owner == Some(dead_enemy) {
                self.units[unit].moon_mark_owner = None;
                self.emit(
                    EventKind::StatusExpired(StatusKind::TargetLock),
                    Some(dead_enemy),
                    Some(unit),
                );
            }
        }
        if self.enemy_manta_countdown.is_some() {
            let any_living_wave_berth = self.enemies().any(|enemy| {
                self.units[enemy].hp > 0
                    && matches!(
                        &self.plan.units[enemy].kit,
                        Kit::OfficialEnemy(kit)
                            if matches!(
                                kit.passive,
                                EnemyPassiveKind::LadyOfCrashingWaves { .. }
                                    | EnemyPassiveKind::WaveBerthAndDeathrattleAll { .. }
                                    | EnemyPassiveKind::WaveBerthAndDeathrattleAdjacent { .. }
                            )
                    )
            });
            if !any_living_wave_berth {
                self.end_manta_passive_up_countdown();
            }
        }
        // Yanqing Flying Sword defeat: when all swords are defeated, unlock Yanqing's weaknesses,
        // remove +50 SPD, and deal 10% Max HP (floor 1 HP) to Yanqing (Monster_W2_Yanqing_00_Skill02_Insert_Over).
        if let Some(owner) = self.units[dead_enemy].enemy_state.summon_owner
            && self.units[owner].hp > 0
            && self.units[owner].enemy_state.yanqing_sword_formation_active
            && matches!(
                &self.plan.units[dead_enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::YanqingFlyingSword
            )
        {
            let any_sword_alive = self.enemies().any(|unit| {
                unit != dead_enemy
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(owner)
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::YanqingFlyingSword
                    )
            });
            if !any_sword_alive {
                let break_hp_loss_bp = match &self.plan.units[owner].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::YanqingSwordFormation {
                            break_hp_loss_bp, ..
                        } => break_hp_loss_bp,
                        _ => 1_000,
                    },
                    _ => 1_000,
                };
                let state = &mut self.units[owner].enemy_state;
                state.yanqing_sword_formation_active = false;
                state.toughness_locked = false;
                state.speed_bonus_micros = 0;
                let max_hp = self.effective_max_hp(owner);
                let raw_loss = percentage_of(max_hp, break_hp_loss_bp);
                let max_allowed = self.units[owner].hp.saturating_sub(1);
                let loss = raw_loss.min(max_allowed);
                if loss > 0 {
                    self.units[owner].hp -= loss;
                    self.enemy_hp_lost = self.enemy_hp_lost.saturating_add(loss);
                    self.emit(
                        EventKind::Damage {
                            kind: DamageKind::Additional,
                            amount: loss,
                            hp_loss: loss,
                            absorbed: 0,
                            critical: false,
                        },
                        Some(owner),
                        Some(owner),
                    );
                }
            }
        }
        // Argenti final defeat: ForceKill all living statues without triggering deathrattles.
        if matches!(
            &self.plan.units[dead_enemy].kit,
            Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::ArgentiBoss
        ) {
            let statues: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != dead_enemy
                        && self.units[unit].hp > 0
                        && matches!(
                            &self.plan.units[unit].kit,
                            Kit::OfficialEnemy(other)
                                if matches!(
                                    other.enemy_id.as_str(),
                                    "3021020" | "3021030" | "3021040"
                                )
                        )
                })
                .collect();
            for statue in statues {
                self.units[statue].enemy_state.deathrattle_triggered = true;
                self.confirm_defeat(dead_enemy, statue);
            }
        }
        self.sparkle_con_on_enemy_defeated(dead_enemy);
        self.pom_pom_king_on_enemy_defeated(dead_enemy);
        // Aventurine final defeat: dismiss any active dice and clear NoGambling debuffs.
        if matches!(
            &self.plan.units[dead_enemy].kit,
            Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::AventurineBoss { .. })
        ) {
            self.cleanup_aventurine_gamble_artifacts(dead_enemy);
        }
        // Hoolay final defeat: ForceKill all living Borisin wolves (MMonster_W2_LycanKing_00_RageListener OnBeforeDying).
        if matches!(
            &self.plan.units[dead_enemy].kit,
            Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::HoolayWarhead { .. })
        ) {
            let wolves: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != dead_enemy
                        && self.units[unit].hp > 0
                        && matches!(
                            &self.plan.units[unit].kit,
                            Kit::OfficialEnemy(other)
                                if other.enemy_id == "2032010" || other.enemy_id == "2032020"
                        )
                })
                .collect();
            for wolf in wolves {
                self.confirm_defeat(dead_enemy, wolf);
            }
        }
        let any_living_moon_rage = self.enemies().any(|enemy| {
            self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(
                            kit.passive,
                            EnemyPassiveKind::MoonRage { .. }
                                | EnemyPassiveKind::HoolayWarhead { .. }
                        )
                )
        });
        if !any_living_moon_rage {
            self.enemy_bloodlust_stacks = 0;
            self.enemy_moon_rage_active = false;
            self.enemy_moon_rage_countdown = None;
        }
        if self.units[dead_enemy].enemy_state.deathrattle_triggered {
            return;
        }
        let passive = match &self.plan.units[dead_enemy].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => return,
        };
        match passive {
            EnemyPassiveKind::WaveBerthAndDeathrattleAll {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element,
                            multiplier_bp: caster_max_hp_ratio_bp,
                            toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                }
            }
            EnemyPassiveKind::DeathrattleExplodeAllTeammates {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                def_down_chance_bp,
                def_down_bp,
                def_down_turns,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element,
                            multiplier_bp: caster_max_hp_ratio_bp,
                            toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                    if self.units[mate].hp > 0
                        && self.roll_status(dead_enemy, mate, def_down_chance_bp, false)
                    {
                        self.apply_debuff(
                            dead_enemy,
                            mate,
                            DebuffKind::DefenseDown,
                            def_down_bp,
                            def_down_turns,
                        );
                    }
                }
            }
            EnemyPassiveKind::DeathrattleStingBurst {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                vuln_stacks_added,
                vuln_per_stack_bp,
                vuln_max_stacks,
                vuln_turns,
            }
            | EnemyPassiveKind::JuvenileStingSplit {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                vuln_stacks_added,
                vuln_per_stack_bp,
                vuln_max_stacks,
                vuln_turns,
                ..
            }
            | EnemyPassiveKind::SamJuvenileSting {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                vuln_stacks_added,
                vuln_per_stack_bp,
                vuln_max_stacks,
                vuln_turns,
                ..
            }
            | EnemyPassiveKind::TrueStingSwarm {
                deathrattle_element: element,
                deathrattle_max_hp_ratio_bp: caster_max_hp_ratio_bp,
                deathrattle_toughness: toughness,
                deathrattle_vuln_stacks: vuln_stacks_added,
                deathrattle_vuln_per_stack_bp: vuln_per_stack_bp,
                deathrattle_vuln_max_stacks: vuln_max_stacks,
                deathrattle_vuln_turns: vuln_turns,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element,
                            multiplier_bp: caster_max_hp_ratio_bp,
                            toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                    if self.units[mate].hp > 0 {
                        self.apply_swarm_vulnerability(
                            dead_enemy,
                            mate,
                            vuln_stacks_added,
                            vuln_per_stack_bp,
                            vuln_max_stacks,
                            vuln_turns,
                        );
                    }
                }
            }
            EnemyPassiveKind::StarcrusherCarapace {
                deathrattle_max_hp_ratio_bp,
                deathrattle_toughness,
                deathrattle_vuln_stacks,
                deathrattle_vuln_per_stack_bp,
                deathrattle_vuln_max_stacks,
                deathrattle_vuln_turns,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element: Element::Quantum,
                            multiplier_bp: deathrattle_max_hp_ratio_bp,
                            toughness: deathrattle_toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                    if self.units[mate].hp > 0 {
                        self.apply_swarm_vulnerability(
                            dead_enemy,
                            mate,
                            deathrattle_vuln_stacks,
                            deathrattle_vuln_per_stack_bp,
                            deathrattle_vuln_max_stacks,
                            deathrattle_vuln_turns,
                        );
                    }
                }
            }
            EnemyPassiveKind::AsDoomsdayPart { .. } => {
                if let Some(owner) = self.units[dead_enemy].enemy_state.summon_owner
                    && self.units[owner].hp > 0
                {
                    let any_part_alive = self.enemies().any(|unit| {
                        unit != dead_enemy
                            && self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(owner)
                            && matches!(
                                &self.plan.units[unit].kit,
                                Kit::OfficialEnemy(k)
                                    if matches!(k.passive, EnemyPassiveKind::AsDoomsdayPart { .. })
                            )
                    });
                    if !any_part_alive {
                        self.as_doomsday_expose_core(killer, owner);
                    }
                }
            }
            EnemyPassiveKind::AsStarcrusherBoss {
                deathrattle_max_hp_ratio_bp,
                deathrattle_toughness,
                deathrattle_vuln_stacks,
                deathrattle_vuln_per_stack_bp,
                deathrattle_vuln_max_stacks,
                deathrattle_vuln_turns,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element: Element::Quantum,
                            multiplier_bp: deathrattle_max_hp_ratio_bp,
                            toughness: deathrattle_toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                    if self.units[mate].hp > 0 {
                        self.apply_swarm_vulnerability(
                            dead_enemy,
                            mate,
                            deathrattle_vuln_stacks,
                            deathrattle_vuln_per_stack_bp,
                            deathrattle_vuln_max_stacks,
                            deathrattle_vuln_turns,
                        );
                    }
                }
            }
            EnemyPassiveKind::AsStarcrusherGnawSting {
                death_hp_ratio_bp,
                death_vuln_per_stack_bp,
                death_vuln_turns,
                death_vuln_max_stacks,
                death_party_heal_bp,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                self.as_starcrusher_minion_deathrattle(
                    dead_enemy,
                    Element::Quantum,
                    death_hp_ratio_bp,
                    death_vuln_per_stack_bp,
                    death_vuln_turns,
                    death_vuln_max_stacks,
                );
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for ally in allies {
                    let heal = percentage_of(self.effective_max_hp(ally), death_party_heal_bp);
                    if heal > 0 {
                        self.heal_unit(dead_enemy, ally, heal);
                    }
                }
            }
            EnemyPassiveKind::AsStarcrusherLesserSting {
                death_hp_ratio_bp,
                death_vuln_per_stack_bp,
                death_vuln_turns,
                death_vuln_max_stacks,
                death_party_sp,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                self.as_starcrusher_minion_deathrattle(
                    dead_enemy,
                    Element::Wind,
                    death_hp_ratio_bp,
                    death_vuln_per_stack_bp,
                    death_vuln_turns,
                    death_vuln_max_stacks,
                );
                if death_party_sp > 0 {
                    let cap = self.skill_point_cap();
                    self.skill_points = self.skill_points.saturating_add(death_party_sp).min(cap);
                }
            }
            EnemyPassiveKind::AsCocoliaGepard { .. } => {
                self.units[dead_enemy]
                    .enemy_state
                    .as_cocolia_gepard_guard_active = false;
                self.as_cocolia_unlock_boss_toughness(dead_enemy);
            }
            EnemyPassiveKind::AsCocoliaIceEdge { is_first, .. } => {
                self.as_cocolia_on_ice_edge_defeated(killer, dead_enemy, is_first);
            }
            EnemyPassiveKind::ArgentiHonoredStatue {
                deathrattle_dmg_bp,
                normal_stacks,
                soulfreed_stacks,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                if self.is_party_unit(killer) && self.units[killer].hp > 0 {
                    let stacks = if self.units[dead_enemy].enemy_state.enhanced_state {
                        soulfreed_stacks
                    } else {
                        normal_stacks
                    };
                    let bonus = u32::from(stacks).saturating_mul(deathrattle_dmg_bp);
                    let state = &mut self.units[killer].enemy_state;
                    state.enhanced_damage_bonus_bp =
                        state.enhanced_damage_bonus_bp.saturating_add(bonus);
                }
            }
            EnemyPassiveKind::ArgentiSpeartipStatue {
                normal_max_hp_ratio_bp,
                normal_toughness,
                soulfreed_max_hp_ratio_bp,
                soulfreed_toughness,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let (ratio_bp, toughness) = if self.units[dead_enemy].enemy_state.enhanced_state {
                    (soulfreed_max_hp_ratio_bp, soulfreed_toughness)
                } else {
                    (normal_max_hp_ratio_bp, normal_toughness)
                };
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element: Element::Physical,
                            multiplier_bp: ratio_bp,
                            toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                }
            }
            EnemyPassiveKind::ArgentiShieldStatue => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let soulfreed = self.units[dead_enemy].enemy_state.enhanced_state;
                let recipients: Vec<_> = if soulfreed {
                    self.party_units()
                        .filter(|&unit| self.units[unit].hp > 0)
                        .collect()
                } else if self.is_party_unit(killer) && self.units[killer].hp > 0 {
                    vec![killer]
                } else {
                    Vec::new()
                };
                for recipient in recipients {
                    if !self.units[recipient].enemy_state.barrier_active {
                        self.units[recipient].enemy_state.barrier_active = true;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::Barrier),
                            Some(dead_enemy),
                            Some(recipient),
                        );
                    }
                }
            }
            EnemyPassiveKind::WarArmor {
                scholar_death_buff: Some((speed_up_bp, damage_up_bp, turns)),
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                if killer < self.plan.ally_count && self.units[killer].hp > 0 {
                    self.apply_speed_up(dead_enemy, killer, speed_up_bp, turns);
                    let expires = self.units[killer].normal_turns.saturating_add(turns);
                    self.units[killer].scholar_fire_damage_bp = damage_up_bp;
                    self.units[killer].scholar_fire_expires_after_turn = expires;
                }
            }
            EnemyPassiveKind::DeathrattleAdvanceAdjacent => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let neighbors: Vec<_> = self
                    .adjacent_enemies(dead_enemy)
                    .filter(|&unit| self.is_targetable(unit))
                    .collect();
                for neighbor in neighbors {
                    self.shift_gauge(dead_enemy, neighbor, 0, true);
                }
            }
            EnemyPassiveKind::DeathrattleExplodeAdjacent {
                element,
                caster_max_hp_ratio_bp,
                toughness,
            }
            | EnemyPassiveKind::WaveBerthAndDeathrattleAdjacent {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let neighbors: Vec<_> = self
                    .adjacent_enemies(dead_enemy)
                    .filter(|&unit| self.is_targetable(unit))
                    .collect();
                for neighbor in neighbors {
                    if self.units[neighbor].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        neighbor,
                        DamageKind::Direct,
                        Hit {
                            element,
                            multiplier_bp: caster_max_hp_ratio_bp,
                            toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                }
            }
            EnemyPassiveKind::DeathrattleGrantPartyEnergy { energy_milli } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for ally in allies {
                    self.gain_energy(dead_enemy, ally, energy_milli);
                }
            }
            EnemyPassiveKind::DeathrattleDetonateMarked {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let marked_targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.can_enemy_target(unit)
                            && self.has_thunderwoe_mark_from(dead_enemy, unit)
                    })
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = marked_targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        dead_enemy,
                        primary,
                        &marked_targets,
                        element,
                        None,
                    );
                }
                self.clear_thunderwoe_marks_from(dead_enemy);
            }
            EnemyPassiveKind::SoulGladRevelry {
                max_stacks,
                explode_caster_max_hp_ratio_bp,
                explode_toughness,
                speed_up_bp,
                speed_up_turns,
                bleed_target_max_hp_bp,
                bleed_caster_hp_cap_multiplier,
                bleed_turns,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let stacks = self.units[dead_enemy]
                    .enemy_state
                    .aux_counter
                    .min(max_stacks);
                let neighbors: Vec<_> = self
                    .adjacent_enemies(dead_enemy)
                    .filter(|&unit| self.is_targetable(unit))
                    .collect();
                for &neighbor in &neighbors {
                    if self.units[neighbor].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        neighbor,
                        DamageKind::Direct,
                        Hit {
                            element: Element::Physical,
                            multiplier_bp: explode_caster_max_hp_ratio_bp,
                            toughness: explode_toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                }
                for neighbor in neighbors {
                    if self.units[neighbor].hp == 0 {
                        continue;
                    }
                    self.apply_speed_up(dead_enemy, neighbor, speed_up_bp, speed_up_turns);
                    if stacks > 0 {
                        self.inflict_skill_dot_stacks(
                            dead_enemy,
                            neighbor,
                            SkillDot {
                                element: Element::Physical,
                                damage: DotScale::TargetHpCasterHpCapped {
                                    hp_bp: bleed_target_max_hp_bp,
                                    caster_hp_cap_multiplier: bleed_caster_hp_cap_multiplier,
                                },
                                origin: Action::Basic,
                                turns: bleed_turns,
                                max_stacks: 5,
                            },
                            stacks,
                        );
                    }
                }
            }
            EnemyPassiveKind::DeathrattleLuckyDraw {
                sp_gain,
                energy_milli,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let death_type = self.units[dead_enemy].enemy_state.aux_counter;
                self.units[dead_enemy].enemy_state.aux_counter = 0;
                match death_type {
                    1 => {
                        // 歪了！: +2 SP
                        self.restore_skill_points(dead_enemy, sp_gain);
                    }
                    2 => {
                        // 保底！: +20 Energy to all living allies
                        let allies: Vec<_> = self
                            .allies()
                            .filter(|&unit| self.units[unit].hp > 0)
                            .collect();
                        for ally in allies {
                            self.gain_energy(dead_enemy, ally, energy_milli);
                        }
                    }
                    3 => {
                        // 出货！: +2 SP and +20 Energy to all living allies
                        self.restore_skill_points(dead_enemy, sp_gain);
                        let allies: Vec<_> = self
                            .allies()
                            .filter(|&unit| self.units[unit].hp > 0)
                            .collect();
                        for ally in allies {
                            self.gain_energy(dead_enemy, ally, energy_milli);
                        }
                    }
                    _ => {}
                }
            }
            EnemyPassiveKind::GoldenBloodHound { dot_ratio_bp } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let neighbors: Vec<_> = self
                    .adjacent_enemies(dead_enemy)
                    .filter(|&unit| self.is_targetable(unit))
                    .collect();
                for neighbor in neighbors {
                    self.units[neighbor].enemy_state.gold_blood_dot_ratio_bp = dot_ratio_bp;
                }
            }
            EnemyPassiveKind::MagicalTroupeWeather {
                rain_bounce_count,
                rain_bounce_multiplier_bp,
                rain_bounce_sp_hit_milli,
                rain_shock_chance_bp,
                rain_shock_multiplier_bp,
                rain_shock_turns,
                sun_crit_damage_bp,
                sun_crit_damage_turns,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                if self.units[dead_enemy].enemy_state.enhanced_state {
                    // Skill03 初吻❤天气晴: all living party units gain +25% CRIT DMG for 2 turns (Replace).
                    let party: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.units[unit].hp > 0)
                        .collect();
                    for unit in party {
                        self.apply_ally_buff_with_id(
                            unit,
                            unit,
                            super::support::AllyBuffKind::CritDamage,
                            sun_crit_damage_bp,
                            sun_crit_damage_turns,
                            Some("magical_deathrattle_sun"),
                        );
                    }
                } else {
                    // Skill02 柔雨❤好想你: 5 bounces (1 TauntOrRandomEnemy + 4 random AllEnemy),
                    // each Thunder 50% ATK, SP 10, 100% Shock (100% ATK, 2 turns).
                    let shock_on_hit = Some(EnemyOnHit::Dot {
                        element: Element::Thunder,
                        scale: EnemyDotScale::Attack(rain_shock_multiplier_bp),
                        base_chance_bp: rain_shock_chance_bp,
                        turns: rain_shock_turns,
                    });
                    for bounce in 0..rain_bounce_count {
                        let target = if bounce == 0 {
                            self.select_official_enemy_target(dead_enemy)
                        } else {
                            let candidates: Vec<_> = self
                                .party_units()
                                .filter(|&unit| self.can_enemy_target(unit))
                                .collect();
                            if candidates.is_empty() {
                                None
                            } else {
                                let idx = self.rng.below(candidates.len() as u64) as usize;
                                Some(candidates[idx])
                            }
                        };
                        let Some(target) = target else {
                            break;
                        };
                        self.resolve_official_enemy_single_hit(
                            dead_enemy,
                            target,
                            Element::Thunder,
                            rain_bounce_multiplier_bp,
                            rain_bounce_sp_hit_milli,
                            shock_on_hit,
                        );
                    }
                }
            }
            EnemyPassiveKind::LimaoReporterPhoto {
                rank_s_ratio_bp,
                rank_a_ratio_bp,
                rank_s_punchline,
                rank_a_punchline,
                rank_b_punchline,
                rank_s_elation_bp,
                rank_a_elation_bp,
                rank_b_elation_bp,
                elation_turns,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let total_damage =
                    u64::from(self.units[dead_enemy].enemy_state.limao_attack_damage);
                let max_hp = u64::from(self.effective_max_hp(dead_enemy).max(1));
                let (punchline, elation_bp) = if total_damage.saturating_mul(10_000)
                    >= max_hp.saturating_mul(u64::from(rank_s_ratio_bp))
                {
                    (rank_s_punchline, rank_s_elation_bp)
                } else if total_damage.saturating_mul(10_000)
                    >= max_hp.saturating_mul(u64::from(rank_a_ratio_bp))
                {
                    (rank_a_punchline, rank_a_elation_bp)
                } else {
                    (rank_b_punchline, rank_b_elation_bp)
                };
                if punchline > 0 {
                    self.add_punchline(dead_enemy, punchline);
                }
                let killer = self.units[dead_enemy]
                    .enemy_state
                    .limao_killer
                    .filter(|&unit| self.allies().contains(&unit) && self.units[unit].hp > 0)
                    .or_else(|| {
                        let living: Vec<_> = self
                            .allies()
                            .filter(|&unit| self.units[unit].hp > 0)
                            .collect();
                        if living.is_empty() {
                            None
                        } else {
                            let idx = self.rng.below(living.len() as u64) as usize;
                            Some(living[idx])
                        }
                    });
                if let Some(killer) = killer
                    && elation_bp > 0
                {
                    self.apply_ally_buff_with_id(
                        dead_enemy,
                        killer,
                        super::support::AllyBuffKind::Elation,
                        elation_bp,
                        elation_turns,
                        Some("limao_elation_up"),
                    );
                }
            }
            EnemyPassiveKind::XpEliteSplit {
                lv1_hp_ratio_bp,
                lv1_stance_ratio_bp,
                lv1_delays_bp,
                lv2_hp_ratio_bp,
                lv2_stance_ratio_bp,
                lv2_delays_bp,
                punchline_gain,
                stage,
            } => {
                if stage == 1 {
                    self.spawn_xp_elite_split_clones(
                        dead_enemy,
                        "5023011",
                        lv1_hp_ratio_bp,
                        lv1_stance_ratio_bp,
                        lv1_delays_bp,
                        punchline_gain,
                    );
                } else if stage == 2 {
                    self.spawn_xp_elite_split_clones(
                        dead_enemy,
                        "5023012",
                        lv2_hp_ratio_bp,
                        lv2_stance_ratio_bp,
                        lv2_delays_bp,
                        punchline_gain,
                    );
                }
            }
            _ => {}
        }
        // 3012040 本真沉沦 (SelfDestory_Controller): whenever any enemy dies and 0 living
        // non-3012040 enemies remain, any living 3012040 immediately self-destructs.
        let any_living_non_vanity = self.enemies().any(|unit| {
            self.units[unit].hp > 0
                && !matches!(
                    &self.plan.units[unit].kit,
                    Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::VanitySelfDestruct
                )
        });
        if !any_living_non_vanity {
            let living_vanities: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].hp > 0
                        && matches!(
                            &self.plan.units[unit].kit,
                            Kit::OfficialEnemy(kit)
                                if kit.passive == EnemyPassiveKind::VanitySelfDestruct
                        )
                })
                .collect();
            for ghost in living_vanities {
                if self.units[ghost].hp > 0 {
                    self.confirm_defeat(ghost, ghost);
                }
            }
        }
    }

    fn on_enemy_dot_hit(&mut self, enemy: usize) {
        if self.units[enemy].hp == 0 {
            return;
        }
        let passive = match &self.plan.units[enemy].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => return,
        };
        match passive {
            EnemyPassiveKind::StoveHeating { .. } => {
                self.advance_stove_heating(enemy);
            }
            EnemyPassiveKind::DeathrattleLuckyDraw { .. } => {
                self.units[enemy].enemy_state.aux_counter = 0;
            }
            _ => {}
        }
    }

    fn advance_stove_heating(&mut self, enemy: usize) {
        let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit else {
            return;
        };
        let EnemyPassiveKind::StoveHeating {
            heat_threshold,
            overload_threshold,
            self_damage_max_hp_bp,
            teammate_damage_max_hp_bp,
            self_defense_down_bp,
            charge_delay_bp,
        } = kit.passive
        else {
            return;
        };
        if self.units[enemy].hp == 0 || self.units[enemy].enemy_state.aux_flag {
            return;
        }
        if !self.units[enemy].enemy_state.enhanced_state {
            let count = self.units[enemy]
                .enemy_state
                .aux_counter
                .saturating_add(1)
                .min(heat_threshold);
            self.units[enemy].enemy_state.aux_counter = count;
            if count == heat_threshold {
                self.cleanse_crowd_control(enemy, enemy);
                if self.enemy_turn == Some(enemy) {
                    self.units[enemy].enemy_state.ai_flag = 7;
                } else if self.units[enemy].toughness > 0 && !self.is_crowd_controlled(enemy) {
                    let state = &mut self.units[enemy].enemy_state;
                    state.enhanced_state = true;
                    state.aux_counter = 0;
                    state.extra_action_enabled = false;
                    state.ai_flag = 8;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(enemy),
                        Some(enemy),
                    );
                    self.shift_gauge(enemy, enemy, gauge_for(charge_delay_bp), false);
                }
            }
        } else {
            let ai_flag = self.units[enemy].enemy_state.ai_flag;
            if matches!(ai_flag, 5 | 7)
                || self.units[enemy].enemy_state.aux_counter >= overload_threshold
            {
                return;
            }
            let count = self.units[enemy]
                .enemy_state
                .aux_counter
                .saturating_add(1)
                .min(overload_threshold);
            self.units[enemy].enemy_state.aux_counter = count;
            if count == overload_threshold {
                self.cleanse_crowd_control(enemy, enemy);
                if self.enemy_turn == Some(enemy) {
                    self.units[enemy].enemy_state.ai_flag = 6;
                } else {
                    self.trigger_kitchen_mishap(
                        enemy,
                        self_damage_max_hp_bp,
                        teammate_damage_max_hp_bp,
                        self_defense_down_bp,
                    );
                }
            }
        }
    }

    pub(super) fn trigger_kitchen_mishap(
        &mut self,
        enemy: usize,
        self_damage_max_hp_bp: u32,
        teammate_damage_max_hp_bp: u32,
        self_defense_down_bp: u32,
    ) {
        self.cleanse_crowd_control(enemy, enemy);
        let was_enhanced = {
            let state = &mut self.units[enemy].enemy_state;
            state.aux_counter = 0;
            state.ai_flag = 1;
            state.extra_action_enabled = true;
            std::mem::replace(&mut state.enhanced_state, false)
        };
        if was_enhanced {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(enemy),
                Some(enemy),
            );
        }
        let caster_max_hp = self.effective_max_hp(enemy);
        let teammate_damage = percentage_of(caster_max_hp, teammate_damage_max_hp_bp);
        let self_damage = percentage_of(caster_max_hp, self_damage_max_hp_bp);
        let teammates: Vec<_> = self
            .enemies()
            .filter(|&unit| unit != enemy && self.units[unit].hp > 0)
            .collect();
        for teammate in teammates {
            if teammate_damage > 0 {
                self.deal_damage(
                    enemy,
                    teammate,
                    DamageKind::Additional,
                    teammate_damage,
                    false,
                );
            }
        }
        if self_damage > 0 && self.units[enemy].hp > 0 {
            self.deal_damage(enemy, enemy, DamageKind::Additional, self_damage, false);
        }
        if self.units[enemy].hp > 0 {
            self.apply_permanent_debuff(
                enemy,
                enemy,
                DebuffKind::DefenseDown,
                self_defense_down_bp,
            );
            if self.units[enemy].toughness == 0 {
                self.units[enemy].enemy_state.aux_flag = true;
            }
        }
    }

    pub(super) fn resolve_official_enemy_non_repeating_bounce(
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

    pub(super) fn select_official_enemy_target(&mut self, actor: usize) -> Option<usize> {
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

    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_official_enemy_repeated_single_hit(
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
    pub(super) fn resolve_official_enemy_split_single_hit(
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

    pub(super) fn resolve_official_enemy_single_hit(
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

    pub(super) fn resolve_official_enemy_multi_hit(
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
    pub(super) fn resolve_official_enemy_multi_hit_with_random_debuff(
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

    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_official_enemy_bounce(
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

    pub(super) fn resolve_official_enemy_liberation_bounce(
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

    pub(super) fn on_ally_attacked_by_enemy(&mut self, target: usize) {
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

    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_official_enemy_split_single(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        splits_bp: &[u16],
        multiplier_bp: u32,
        sp_hit_milli: u32,
        clear_enhanced_after: bool,
        set_overheat_after: bool,
        on_final_hit: Option<EnemyOnHit>,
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
        for &split in splits_bp {
            if self.units[target].hp == 0 {
                break;
            }
            let hit_mult = u32::try_from(u64::from(multiplier_bp) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            let hit_sp = u32::try_from(u64::from(sp_hit_milli) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: hit_mult,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            total_sp = total_sp.saturating_add(hit_sp);
        }
        self.on_ally_attacked_by_enemy(target);
        self.apply_enemy_post_hit_effects(actor, target, on_final_hit);
        if clear_enhanced_after {
            let state = &mut self.units[actor].enemy_state;
            let had_enhanced = state.enhanced_state || state.enhanced_damage_bonus_bp > 0;
            state.enhanced_state = false;
            state.enhanced_damage_bonus_bp = 0;
            if had_enhanced {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
        }
        if set_overheat_after {
            self.units[actor].enemy_state.aux_flag = true;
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
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_official_enemy_split_all(
        &mut self,
        actor: usize,
        primary: usize,
        targets: &[usize],
        element: Element,
        hit_count: u8,
        per_hit_split_bp: u16,
        final_hit_split_bp: u16,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        clear_enhanced_after: bool,
    ) {
        let mut hit_records: Vec<_> = targets
            .iter()
            .map(|&target| (target, self.shield_amount(target) > 0, 0_u32))
            .collect();
        for &target in targets {
            if let Some(rules) = self.mechanics(target) {
                rules.on_enemy_targeted(self, target);
            }
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(primary));
        self.enemy_action = Some(actor);
        for &target in targets {
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.before_enemy_attack_seen(self, owner, target);
                }
            }
        }
        for step in 0..hit_count {
            let split = if step + 1 == hit_count {
                final_hit_split_bp
            } else {
                per_hit_split_bp
            };
            let hit_mult = u32::try_from(u64::from(multiplier_bp) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            let hit_sp = u32::try_from(u64::from(sp_hit_milli) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            for (target, _, total_sp) in &mut hit_records {
                if self.units[*target].hp == 0 {
                    continue;
                }
                self.strike(
                    actor,
                    *target,
                    DamageKind::Direct,
                    Hit {
                        element,
                        multiplier_bp: hit_mult,
                        toughness: 0,
                        origin: None,
                        scale: DamageScale::Attack,
                    },
                );
                *total_sp = total_sp.saturating_add(hit_sp);
            }
        }
        for &(target, _, _) in &hit_records {
            self.on_ally_attacked_by_enemy(target);
            self.apply_enemy_post_hit_effects(actor, target, None);
        }
        if clear_enhanced_after {
            let state = &mut self.units[actor].enemy_state;
            let had_enhanced = std::mem::replace(&mut state.enhanced_state, false);
            if had_enhanced {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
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

    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_official_enemy_split_single_tail(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        hit_count: u8,
        per_hit_split_bp: u16,
        final_hit_split_bp: u16,
        multiplier_bp: u32,
        sp_hit_milli: u32,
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
        for step in 0..hit_count {
            if self.units[target].hp == 0 {
                break;
            }
            let split = if step + 1 == hit_count {
                final_hit_split_bp
            } else {
                per_hit_split_bp
            };
            let hit_mult = u32::try_from(u64::from(multiplier_bp) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            let hit_sp = u32::try_from(u64::from(sp_hit_milli) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: hit_mult,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            total_sp = total_sp.saturating_add(hit_sp);
        }
        self.on_ally_attacked_by_enemy(target);
        self.apply_enemy_post_hit_effects(actor, target, None);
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

    pub(super) fn resolve_official_enemy_split_blast(
        &mut self,
        actor: usize,
        primary: usize,
        targets: &[(usize, u32, u32)],
        element: Element,
        splits_bp: &[u16],
    ) {
        let mut records: Vec<(usize, bool, u32)> = targets
            .iter()
            .map(|&(target, _, _)| (target, self.shield_amount(target) > 0, 0_u32))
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
        for &split in splits_bp {
            for (slot, &(target, multiplier_bp, sp_hit_milli)) in targets.iter().enumerate() {
                if self.units[target].hp == 0 {
                    continue;
                }
                let hit_mult = u32::try_from(u64::from(multiplier_bp) * u64::from(split) / 10_000)
                    .unwrap_or(u32::MAX);
                let hit_sp = u32::try_from(u64::from(sp_hit_milli) * u64::from(split) / 10_000)
                    .unwrap_or(u32::MAX);
                self.strike(
                    actor,
                    target,
                    DamageKind::Direct,
                    Hit {
                        element,
                        multiplier_bp: hit_mult,
                        toughness: 0,
                        origin: None,
                        scale: DamageScale::Attack,
                    },
                );
                records[slot].2 = records[slot].2.saturating_add(hit_sp);
            }
        }
        for &(target, _, _) in targets {
            self.on_ally_attacked_by_enemy(target);
            self.apply_enemy_post_hit_effects(actor, target, None);
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        for (target, was_shielded, total_sp) in records {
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
    }

    pub(super) fn resolve_official_enemy_sting_horn(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        hit_count: u8,
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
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
        let hits = u32::from(hit_count.max(1));
        let per_hit_mult = total_multiplier_bp / hits;
        let per_hit_sp = total_sp_hit_milli / hits;
        let mut total_sp = 0_u32;
        for step in 0..hit_count.max(1) {
            if self.units[target].hp == 0 {
                break;
            }
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: per_hit_mult,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            total_sp = total_sp.saturating_add(per_hit_sp);
            if step == 0 && self.units[target].hp > 0 {
                // Monster_SW_Minion01_02_Skill01_Phase02 TriggerModifierCustomEvent(4, 6):
                // adds 1 extra Entanglement stack on top of the normal attack stack.
                self.stack_entanglement(target);
            }
        }
        self.on_ally_attacked_by_enemy(target);
        self.apply_enemy_post_hit_effects(actor, target, None);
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
    }

    pub(super) fn enemy_targeting_weight(&self, unit: usize) -> u64 {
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

    pub(super) fn finish_enemy_action(&mut self) {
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

    pub(super) fn random_enemy_target(&mut self) -> Option<usize> {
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

    pub(super) fn can_enemy_target(&self, unit: usize) -> bool {
        self.is_targetable(unit)
            && !self
                .memosprite_owner(unit)
                .and_then(|owner| self.mechanics(owner))
                .is_some_and(|rules| rules.memosprite_is_backup())
    }

    fn target_auras_from(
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

    fn ally_damage_factor_from(&self, owner: usize, actor: usize, event: &DamageEvent) -> u32 {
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

    #[expect(clippy::too_many_lines)]
    fn damage_target(
        &self,
        actor: usize,
        target: usize,
        element: Element,
        event: &DamageEvent,
        allow_source: impl Fn(usize) -> bool,
    ) -> DamageTarget {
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
        let mut field_defense_down = 0_u32;
        let mut field_resistance_down = 0_u32;
        for owner in self.allies().filter(|&owner| allow_source(owner)) {
            let aura = self.target_auras_from(owner, actor, target, element, event);
            vulnerability = vulnerability.saturating_add(aura.vulnerability_bp);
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
            defense_down_bp: sum_matching(&DebuffKind::reduces_defense)
                .saturating_add(weightless_defense_down)
                .saturating_add(field_defense_down)
                .saturating_add(personal_defense_ignore)
                .saturating_add(u32::from(event.defense_ignore_bp)),
            resistance_down_bp: sum_matching(&|kind| kind.reduces_resistance_to(element))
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

    fn epiphany_applies(&self, kind: DebuffKind, target: usize) -> bool {
        matches!(
            kind,
            DebuffKind::Epiphany { only_on_turn, .. }
                if !only_on_turn || self.enemy_turn == Some(target)
        )
    }

    fn hit(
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

    pub(super) fn secondary_hit(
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

    pub(super) fn secondary_hit_with_credit(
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

    pub(super) fn secondary_hit_from_fixed_base(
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

    pub(super) fn fixed_critical_additional_hit(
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

    pub(super) fn secondary_hit_from_hp(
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

    pub(super) fn attack_extra_hit(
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

    pub(super) fn counter_attack(&mut self, actor: usize, target: usize, counter: CounterAttack) {
        if self.units[actor].hp == 0 || self.units[target].hp == 0 {
            return;
        }
        let origin = Action::Basic;
        let was_follow_up = std::mem::replace(&mut self.resolving_follow_up, true);
        let parent_debuff_targets = self.begin_debuff_action();
        self.begin_attack();
        self.emit(EventKind::FollowUp, Some(actor), Some(target));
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

    pub(super) fn strike(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        impact: Hit,
    ) -> bool {
        self.strike_scaled(actor, target, kind, impact, 10_000, None)
    }

    pub(super) fn elation_hit(&mut self, actor: usize, target: usize, hit: ElationHit) {
        self.resolve_elation_hit(actor, target, hit, true);
    }

    pub(super) fn elation_hit_using_actor_stats(
        &mut self,
        actor: usize,
        target: usize,
        hit: ElationHit,
    ) {
        self.resolve_elation_hit(actor, target, hit, false);
    }

    fn resolve_elation_hit(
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

    pub(super) fn periodic_hit(&mut self, actor: usize, target: usize, dot: PeriodicHit) {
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

    #[expect(clippy::too_many_lines)]
    fn strike_scaled(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        impact: Hit,
        ratio_bp: u16,
        assisted_by: Option<usize>,
    ) -> bool {
        let Hit {
            element,
            mut multiplier_bp,
            toughness,
            origin,
            scale,
        } = impact;
        let hp_before = self.units[target].hp;
        if hp_before == 0 {
            return false;
        }
        let is_attack = matches!(kind, DamageKind::Direct | DamageKind::FollowUp)
            || (kind == DamageKind::Elation && assisted_by.is_none());
        if self.enemies().contains(&target) {
            if matches!(
                &self.plan.units[target].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::AventurineDice
            ) {
                self.emit(
                    EventKind::Damage {
                        kind,
                        amount: 0,
                        hp_loss: 0,
                        absorbed: 0,
                        critical: false,
                    },
                    Some(actor),
                    Some(target),
                );
                if is_attack
                    && self.is_party_unit(actor)
                    && self.units[target].enemy_state.last_hit_attack_index != self.attack_index
                {
                    self.units[target].enemy_state.last_hit_attack_index = self.attack_index;
                    let credit = self.memosprite_owner(actor).unwrap_or(actor);
                    if let Some(owner) = self.units[target].enemy_state.summon_owner
                        && self.units[owner].hp > 0
                        && self.units[owner].enemy_state.aventurine_gamble_active
                    {
                        let roll = (self.rng.below(6) as u8) + 1;
                        if let Some(entry) = self.units[owner]
                            .enemy_state
                            .aventurine_gamble_scores
                            .iter_mut()
                            .find(|(ally, _)| *ally == credit)
                        {
                            entry.1 = entry.1.saturating_add(roll);
                        }
                    }
                }
                return false;
            }
            if (self.units[target].enemy_state.aventurine_gamble_active
                || self.units[target].enemy_state.anti_creator_skill07_charging
                || self.units[target].enemy_state.irontomb_linked_to_core)
                && self.is_party_unit(actor)
            {
                return false;
            }
        }
        let mut trigger_wave_berth_advance = false;
        if self.enemies().contains(&target)
            && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
        {
            match kit.passive {
                EnemyPassiveKind::WaveBerthAndDeathrattleAll { hit_threshold, .. }
                | EnemyPassiveKind::WaveBerthAndDeathrattleAdjacent { hit_threshold, .. }
                | EnemyPassiveKind::HurricaneMother { hit_threshold, .. }
                | EnemyPassiveKind::LadyOfCrashingWaves { hit_threshold, .. } => {
                    let effective_threshold = hit_threshold
                        .saturating_sub(self.manta_passive_up_threshold_reduction)
                        .max(1);
                    let is_eligible_hit = kind == DamageKind::Direct
                        && self.is_party_unit(actor)
                        && !self.resolving_follow_up
                        && (matches!(self.plan.units[actor].kit, Kit::Memosprite { .. })
                            || matches!(
                                origin,
                                Some(
                                    Action::Basic
                                        | Action::Skill
                                        | Action::EnhancedSkill
                                        | Action::Ultimate
                                        | Action::EnhancedUltimate
                                )
                            ));
                    if is_eligible_hit
                        && self.units[target].enemy_state.last_hit_attack_index != self.attack_index
                    {
                        let state = &mut self.units[target].enemy_state;
                        state.last_hit_attack_index = self.attack_index;
                        state.aux_counter = state.aux_counter.saturating_add(1);
                        if state.aux_counter >= effective_threshold {
                            state.aux_counter = 0;
                            trigger_wave_berth_advance = true;
                        }
                    }
                }
                EnemyPassiveKind::SoulGladRevelry { max_stacks, .. } => {
                    if kind == DamageKind::DamageOverTime {
                        let state = &mut self.units[target].enemy_state;
                        state.aux_counter = state.aux_counter.saturating_add(1).min(max_stacks);
                    } else if is_attack
                        && self.is_party_unit(actor)
                        && self.units[target].enemy_state.last_hit_attack_index != self.attack_index
                    {
                        let state = &mut self.units[target].enemy_state;
                        state.last_hit_attack_index = self.attack_index;
                        state.aux_counter = state.aux_counter.saturating_add(1).min(max_stacks);
                    }
                }
                EnemyPassiveKind::DeathrattleLuckyDraw { .. } => {
                    let hit_death_type = if kind == DamageKind::DamageOverTime {
                        1
                    } else if self.is_party_unit(actor) {
                        if origin.is_some_and(Action::is_ultimate) && !self.resolving_follow_up {
                            3
                        } else if kind == DamageKind::FollowUp
                            || matches!(self.plan.units[actor].kit, Kit::Memosprite { .. })
                            || matches!(
                                origin,
                                Some(Action::Skill | Action::EnhancedSkill | Action::AssistSkill)
                            )
                        {
                            2
                        } else if matches!(origin, Some(Action::Basic)) {
                            1
                        } else {
                            0
                        }
                    } else {
                        0
                    };
                    let state = &mut self.units[target].enemy_state;
                    state.aux_counter = state.aux_counter.max(hit_death_type);
                }
                EnemyPassiveKind::CivilianMechFoeMalfunction { .. } => {
                    // Monster_W3_Clock_03_Initiate: OnBeforeBeingHitAll -> ElationDamage forces Is_Traitor = 1.
                    let state = &mut self.units[target].enemy_state;
                    if state.enhanced_state && !state.aux_flag && kind == DamageKind::Elation {
                        state.aux_counter = 1;
                        state.aux_flag = true;
                    }
                }
                EnemyPassiveKind::LimaoReporterPhoto { .. } => {
                    // MMonster_W5_Limao_00_Status: reset attack damage accumulator on each new attack.
                    let state = &mut self.units[target].enemy_state;
                    if state.last_hit_attack_index != self.attack_index {
                        state.last_hit_attack_index = self.attack_index;
                        state.limao_attack_damage = 0;
                    }
                }
                EnemyPassiveKind::PalettePeacock { .. } => {
                    let state = &mut self.units[target].enemy_state;
                    if !state.peacock_colorful && kind == DamageKind::Elation {
                        state.peacock_hit_by_elation = true;
                    }
                }
                EnemyPassiveKind::DawnRanger {
                    own_element,
                    max_charge,
                    hit_charge,
                } => {
                    let mut should_advance = false;
                    let attacker_is_party = self.is_party_unit(actor);
                    let state = &mut self.units[target].enemy_state;
                    if state.enhanced_state && attacker_is_party {
                        if state.last_hit_attack_index != self.attack_index {
                            state.last_hit_attack_index = self.attack_index;
                            state.ranger_hit_this_attack = false;
                            state.ranger_special_this_attack = false;
                        }
                        if !state.ranger_hit_this_attack {
                            state.ranger_hit_this_attack = true;
                            state.aux_counter =
                                state.aux_counter.saturating_add(hit_charge).min(max_charge);
                        }
                        if !state.ranger_special_this_attack
                            && element == own_element
                            && !matches!(kind, DamageKind::DamageOverTime | DamageKind::Additional)
                        {
                            state.ranger_special_this_attack = true;
                            should_advance = true;
                        }
                        if state.aux_counter >= max_charge {
                            state.ai_flag = 6;
                            should_advance = true;
                        }
                    }
                    if should_advance && self.units[target].toughness > 0 {
                        self.shift_gauge(target, target, 0, true);
                    }
                }
                EnemyPassiveKind::AsStarcrusherBoss { .. } => {
                    let attacker_is_party = self.is_party_unit(actor);
                    let target_unbroken = self.units[target].toughness > 0;
                    let summon_id = {
                        let state = &mut self.units[target].enemy_state;
                        if attacker_is_party
                            && target_unbroken
                            && !matches!(kind, DamageKind::DamageOverTime | DamageKind::Additional)
                            && state.last_hit_attack_index != self.attack_index
                        {
                            state.last_hit_attack_index = self.attack_index;
                            if state.boss_phase >= 2 {
                                let next_idx = state.aux_counter;
                                state.aux_counter = state.aux_counter.wrapping_add(1);
                                Some(if next_idx.is_multiple_of(2) {
                                    "8022031"
                                } else {
                                    "8022021"
                                })
                            } else {
                                Some("8022031")
                            }
                        } else {
                            None
                        }
                    };
                    if let Some(enemy_id) = summon_id {
                        self.summon_specific_enemy(target, enemy_id, None);
                    }
                }
                EnemyPassiveKind::StarcrusherCarapace { .. } => {
                    let attacker_is_party = self.is_party_unit(actor);
                    let target_unbroken = self.units[target].toughness > 0;
                    let summon_id = {
                        let state = &mut self.units[target].enemy_state;
                        if attacker_is_party
                            && state.enhanced_state
                            && target_unbroken
                            && !matches!(kind, DamageKind::DamageOverTime | DamageKind::Additional)
                            && state.last_hit_attack_index != self.attack_index
                        {
                            state.last_hit_attack_index = self.attack_index;
                            if state.aux_flag {
                                // Phase 2 孕灾虫甲: alternates summoning 蚀蛰虫 (8022030) and 次蛰虫 (8022020).
                                let next_idx = state.aux_counter;
                                state.aux_counter = state.aux_counter.wrapping_add(1);
                                Some(if next_idx.is_multiple_of(2) {
                                    "8022030"
                                } else {
                                    "8022020"
                                })
                            } else {
                                // Phase 1 孳孽虫甲: summons 蚀蛰虫 (8022030).
                                Some("8022030")
                            }
                        } else {
                            None
                        }
                    };
                    if let Some(enemy_id) = summon_id {
                        self.summon_specific_enemy(target, enemy_id, None);
                    }
                }
                _ => {}
            }
        }
        if is_attack
            && origin.is_some()
            && matches!(
                self.plan.units[actor].kit,
                Kit::Official(_) | Kit::Memosprite { .. }
            )
            && self.enemies().contains(&target)
            && !self.attack_targets.contains(&target)
        {
            self.attack_targets.push(target);
            self.stack_entanglement(target);
            let follow_up = self.is_follow_up_damage(actor, origin, kind);
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.on_first_attack_hit(
                        self,
                        owner,
                        target,
                        kind == DamageKind::Direct,
                        follow_up,
                    );
                    mechanics.on_attack_target(self, owner, target);
                    mechanics.on_ally_first_attack_hit(self, owner, actor, target);
                }
            }
        }
        if is_attack
            && self.is_party_unit(actor)
            && self.enemies().contains(&target)
            && self.units[actor].corrosion_rally_bp > 0
            && !self.units[actor]
                .corrosion_attack_hit_targets
                .contains(&target)
        {
            self.units[actor].corrosion_attack_hit_targets.push(target);
        }
        let mut source = self.plan.units[actor].stats;
        let element_index = element.index();
        let ally_pp_bonus_bp = u32::from(self.units[actor].ipc_performance_points)
            .saturating_mul(self.units[actor].ipc_performance_point_bp);
        let corrosion_strongth_bp = if self.units[actor].corrosion_strongth_triggered_in_attack {
            self.units[actor].corrosion_strongth_bonus_bp
        } else {
            0
        };
        let deadlock_bonus_bp = u32::from(self.units[actor].deadlock_powerup_stacks)
            .saturating_mul(self.units[actor].deadlock_powerup_bp)
            .saturating_add(self.units[actor].deadlock_win_bonus_bp);
        let sparkle_con_reward_bonus_bp =
            u32::from(self.units[actor].sparkle_con_reward_stacks).saturating_mul(2_000);
        let as_immortal_nourish_bp =
            u32::from(self.units[actor].as_immortal_nourish_stacks).saturating_mul(1_000);
        let as_hoolay_fervor_bp =
            u32::from(self.units[actor].as_hoolay_battle_fervor_stacks).saturating_mul(500);
        source.attack = source
            .attack
            .saturating_add(self.units[actor].as_hoolay_duel_atk_bonus);
        source.break_effect_bp = source.break_effect_bp.saturating_add(as_hoolay_fervor_bp);
        source.element_damage_bp[element_index] = source.element_damage_bp[element_index]
            .saturating_add(self.units[actor].active_attack_bonus_bp)
            .saturating_add(ally_pp_bonus_bp)
            .saturating_add(corrosion_strongth_bp)
            .saturating_add(deadlock_bonus_bp)
            .saturating_add(sparkle_con_reward_bonus_bp)
            .saturating_add(as_immortal_nourish_bp)
            .saturating_add(as_hoolay_fervor_bp)
            .saturating_add(self.units[actor].scholar_fire_damage_bp)
            .saturating_add(self.units[actor].enemy_state.total_damage_bonus_bp());
        let mechanics = self.mechanics(actor);
        let follow_up_max_hp_bp = if kind == DamageKind::FollowUp {
            mechanics
                .as_ref()
                .map_or(0, |rules| rules.follow_up_max_hp_multiplier_bp())
        } else {
            0
        };
        let scale = if follow_up_max_hp_bp > 0 && matches!(scale, DamageScale::Attack) {
            DamageScale::AttackAndMaxHp {
                max_hp_bp: follow_up_max_hp_bp,
                flat_base_bp: 0,
            }
        } else if matches!(kind, DamageKind::Direct | DamageKind::FollowUp)
            && matches!(scale, DamageScale::Attack)
            && mechanics
                .as_ref()
                .is_some_and(|rules| rules.scales_with_defense())
        {
            DamageScale::Defense
        } else {
            scale
        };
        if self.units[target].enemy_state.yanqing_sword_secret_weakness == Some(element) {
            self.units[target].enemy_state.dynamic_weaknesses[element.index()] = true;
        }
        let mut hit_weakness = self.has_weakness(target, element)
            || self
                .memosprite_owner(actor)
                .and_then(|owner| self.mechanics(owner))
                .is_some_and(|rules| rules.memosprite_ignores_weakness());
        let mut personal_toughness_bp: u32 = 0;
        if toughness > 0
            && self.is_party_unit(actor)
            && let Kit::OfficialEnemy(tkit) = &self.plan.units[target].kit
            && let EnemyPassiveKind::AsDoomsdayPart {
                is_quantum_mark,
                is_imaginary_mark,
                ..
            } = tkit.passive
        {
            if is_quantum_mark && self.units[actor].as_doomsday_quantum_enchant {
                hit_weakness = true;
                personal_toughness_bp = personal_toughness_bp.saturating_add(5_000);
                self.units[actor].as_doomsday_quantum_enchant = false;
            } else if is_imaginary_mark && self.units[actor].as_doomsday_imaginary_enchant {
                hit_weakness = true;
                personal_toughness_bp = personal_toughness_bp.saturating_add(5_000);
                self.units[actor].as_doomsday_imaginary_enchant = false;
            }
        }
        if let Some(mechanics) = &mechanics {
            if toughness > 0 {
                hit_weakness |= mechanics.ignores_weakness(origin, kind)
                    || mechanics
                        .alternate_weakness(self, actor)
                        .is_some_and(|weakness| self.has_weakness(target, weakness));
                personal_toughness_bp = mechanics.toughness_bonus_bp(self, actor, origin, kind);
            }
            source.element_damage_bp[element_index] = source.element_damage_bp[element_index]
                .saturating_add(mechanics.damage_bonus_bp(self, actor, target, origin, kind));
            source.crit_rate_bp = source
                .crit_rate_bp
                .saturating_add(mechanics.crit_rate_bonus_bp(self, actor, target, origin, kind));
            source.crit_damage_bp = source
                .crit_damage_bp
                .saturating_add(mechanics.crit_damage_bonus_bp(self, actor, target, origin, kind));
            source.break_effect_bp = source
                .break_effect_bp
                .saturating_add(mechanics.break_effect_bonus_bp(self, actor));
            multiplier_bp =
                mechanics.damage_multiplier_bp(self, actor, target, origin, kind, multiplier_bp);
        }
        if let Some(owner) = self.memosprite_owner(actor)
            && let Some(rules) = self.mechanics(owner)
        {
            source.element_damage_bp[element_index] = source.element_damage_bp[element_index]
                .saturating_add(rules.memosprite_damage_bonus_bp(self, actor, origin, kind));
        }
        let flat_damage_bp = mechanics.as_ref().map_or(0, |mechanics| {
            mechanics.flat_damage_base_bp(self, actor, origin, kind)
        });
        let action_factor_bp = mechanics.as_ref().map_or(10_000, |mechanics| {
            mechanics.action_damage_factor_bp(self, actor, origin, kind)
        });
        let crit_rate = source
            .crit_rate_bp
            .saturating_add(self.units[actor].crit_rate_bonus_bp);
        let hp_source = self.max_hp_damage_source(actor);
        let base_hp = self.units[hp_source]
            .memosprite_max_hp
            .unwrap_or(self.plan.units[hp_source].stats.hp);
        let max_hp_multiplier_bp = self.max_hp_multiplier_bp(hp_source);
        let uses_elation = matches!(
            scale,
            DamageScale::Elation { .. } | DamageScale::AttackWithElation(_)
        );
        let intrinsic_elation = if uses_elation {
            self.base_elation_bp(actor)
        } else {
            0
        };
        let fallback_elation = assisted_by
            .filter(|_| {
                uses_elation
                    && !matches!(
                        scale,
                        DamageScale::Elation {
                            allow_provider_elation: false,
                            ..
                        }
                    )
            })
            .map_or(0, |owner| self.intrinsic_elation_bp(owner));
        self.units[target].enemy_state.revived_in_current_hit = false;
        let crit = self.resolve_damage(
            actor,
            target,
            element,
            DamageEvent {
                kind,
                critical: if kind == DamageKind::DamageOverTime {
                    DamageCritical::Never
                } else if kind == DamageKind::Direct
                    && let Some(rules) = self
                        .memosprite_owner(actor)
                        .and_then(|owner| self.mechanics(owner))
                    && rules.memosprite_guarantees_critical(origin)
                {
                    DamageCritical::Guaranteed
                } else {
                    DamageCritical::Chance(crit_rate)
                },
                origin,
                assisted_by,
                from_break: false,
                defense_ignore_bp: match scale {
                    DamageScale::StackedAttack {
                        defense_ignore_bp, ..
                    } => defense_ignore_bp,
                    _ => self.units[actor].enemy_state.attack_def_ignore_bp,
                },
            },
            |view| {
                let mut adjusted = source;
                let converted_damage = mechanics.as_ref().map_or(0, |mechanics| {
                    mechanics.damage_bonus_from_break_effect_bp(
                        source
                            .break_effect_bp
                            .saturating_add(view.bonus.break_effect_bp),
                    )
                });
                adjusted.element_damage_bp[element_index] = adjusted.element_damage_bp
                    [element_index]
                    .saturating_add(view.bonus.damage_bp)
                    .saturating_add(converted_damage);
                adjusted.crit_damage_bp = adjusted
                    .crit_damage_bp
                    .saturating_add(view.bonus.crit_damage_bp);
                let elation_bp = if uses_elation {
                    let converted = mechanics.as_ref().map_or(0, |rules| {
                        rules.elation_from_attack_bp(view.attack).saturating_add(
                            rules.elation_from_crit_damage_bp(adjusted.crit_damage_bp),
                        )
                    });
                    intrinsic_elation
                        .saturating_add(converted)
                        .max(fallback_elation)
                        .saturating_add(view.bonus.elation_bp)
                } else {
                    0
                };
                if let DamageScale::FixedDirectDamage(amount) = scale {
                    return percentage_of(amount, u32::from(ratio_bp));
                }
                if let DamageScale::Elation {
                    punchline,
                    factor_bp,
                    ..
                } = scale
                {
                    return damage::elation(
                        adjusted,
                        view.target,
                        element,
                        damage::ElationDamage {
                            multiplier_bp,
                            elation_bp,
                            merrymake_bp: view.bonus.merrymake_bp,
                            punchline,
                            factor_bp,
                        },
                        view.critical,
                    );
                }
                let multiplier_bp = match scale {
                    DamageScale::AttackWithElation(factor_bp) => multiplier_bp
                        .saturating_add(percentage_of(elation_bp, u32::from(factor_bp))),
                    DamageScale::BreakScaledAttack {
                        break_ratio_bp,
                        break_cap_bp,
                    } => multiplier_bp.saturating_add(percentage_of(
                        source
                            .break_effect_bp
                            .saturating_add(view.bonus.break_effect_bp)
                            .min(u32::from(break_cap_bp)),
                        u32::from(break_ratio_bp),
                    )),
                    _ => multiplier_bp,
                };
                let base_bp = scale
                    .base_bp(
                        view.attack,
                        view.defense,
                        percentage_of(
                            base_hp.saturating_add(view.bonus.max_hp_flat),
                            max_hp_multiplier_bp,
                        ),
                        view.target.stats.hp,
                        multiplier_bp,
                    )
                    .saturating_add(flat_damage_bp);
                let base_bp = base_bp * u64::from(ratio_bp) / 10_000;
                let base_bp = if action_factor_bp == 10_000 {
                    base_bp
                } else {
                    u64::try_from(u128::from(base_bp) * u128::from(action_factor_bp) / 10_000)
                        .unwrap_or(u64::MAX)
                };
                damage::direct(adjusted, view.target, element, base_bp, view.critical)
            },
        );

        let revived_on_hit =
            std::mem::take(&mut self.units[target].enemy_state.revived_in_current_hit);
        if trigger_wave_berth_advance
            && self.units[target].hp > 0
            && !self.units[target].enemy_state.action_suspended
        {
            self.shift_gauge(target, target, 0, true);
        }
        if kind == DamageKind::Direct
            && self.enemies().contains(&actor)
            && self.is_party_unit(target)
            && self.units[actor].hp > 0
            && self.units[actor].enemy_state.enhanced_state
            && let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
            && let EnemyPassiveKind::DrainingHit {
                heal_per_hit_max_hp_bp,
            } = kit.passive
        {
            let heal = percentage_of(self.effective_max_hp(actor), heal_per_hit_max_hp_bp);
            self.heal_unit(actor, actor, heal);
        }
        if toughness > 0 && !revived_on_hit {
            let per_hit = if kind == DamageKind::FollowUp {
                mechanics
                    .as_ref()
                    .map_or(0, |rules| rules.follow_up_hit_super_break_bp())
            } else {
                0
            };
            let segment = SuperBreakSegment {
                base: toughness,
                personal_efficiency_bp: personal_toughness_bp,
                full_toughness: hit_weakness,
                unbroken: false,
                fixed_provider: None,
                precise_conversion: per_hit > 0,
            };
            self.apply_attack_toughness(
                actor,
                target,
                (element, segment),
                origin,
                source,
                match (is_attack, per_hit) {
                    (false, _) => SuperBreakConversion::None,
                    (true, 0) => SuperBreakConversion::Attack,
                    (true, bp) => SuperBreakConversion::FollowUp(bp),
                },
            );
        }
        if crit
            && kind != DamageKind::Direct
            && let Some(action) = origin
            && let Some(mechanics) = self.mechanics(actor)
        {
            mechanics.after_non_primary_critical_hit(self, actor, target, action, kind);
        }
        if origin.is_some()
            && (self.action.is_some() || kind == DamageKind::FollowUp)
            && kind != DamageKind::DamageOverTime
        {
            self.record_half_hp_crossing(target, hp_before);
        }
        crit
    }

    fn toughness_support(&self, actor: usize) -> (u64, u16) {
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

    fn apply_attack_toughness(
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
    pub(super) fn fixed_attack_toughness(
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

    fn notify_toughness_reduced(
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

    fn resolve_weakness_break(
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
    }

    fn record_half_hp_crossing(&mut self, target: usize, hp_before: u32) {
        let (hp, max_hp) = self.hp(target);
        if self.enemies().contains(&target)
            && hp_before > max_hp / 2
            && hp <= max_hp / 2
            && !self.crossed_half.contains(&target)
        {
            self.crossed_half.push(target);
        }
    }

    fn record_super_break_segment(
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

    fn resolve_super_breaks(&mut self, actor: usize, origin: Action, targets: &[SuperBreakTarget]) {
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

    fn resolve_super_break_segments(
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

    pub(super) fn skip_frozen_turn(&mut self, actor: usize, target: usize, thawed: bool) {
        self.shift_gauge(
            actor,
            target,
            if thawed { GAUGE_FULL / 2 } else { GAUGE_FULL },
            false,
        );
    }

    pub(super) fn break_shock_hit(&mut self, actor: usize, target: usize, origin: Action) {
        self.break_status_hit(
            actor,
            target,
            Element::Thunder,
            origin,
            DamageKind::DamageOverTime,
        );
    }

    pub(super) fn break_status_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        origin: Action,
        kind: DamageKind,
    ) {
        self.break_status_hit_scaled(actor, target, element, origin, kind, 10_000);
    }

    pub(super) fn break_dot_hit(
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
    pub(super) fn break_status_hit_scaled(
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

    pub(super) fn break_hit_capped(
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
    pub(super) fn attack_break_hit(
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

    fn break_damage_event(origin: Action, kind: DamageKind) -> DamageEvent {
        DamageEvent {
            kind,
            critical: DamageCritical::Never,
            origin: Some(origin),
            assisted_by: None,
            from_break: true,
            defense_ignore_bp: 0,
        }
    }

    fn resolve_break_status_hit(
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

    #[expect(clippy::too_many_lines)]
    fn resolve_damage(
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
        let offense = OffenseContext {
            actor,
            max_hp_source: self.max_hp_damage_source(actor),
            enemy: self.enemies().contains(&target).then_some(target),
            element,
            kind,
            break_damage: from_break || kind.is_break(),
            follow_up: self.is_follow_up_damage(actor, origin, kind),
            ultimate: self.is_ultimate_damage(actor, &event),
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
        };
        let distribution = self.damage_distribution(actor, target);
        let recipient = |unit, share_bp| DamageRecipient {
            unit,
            share_bp,
            reduction_bp: self.incoming_reduction_bp(actor, unit, kind),
        };
        let main_recipient = recipient(target, distribution.map_or(10_000, |(_, bp)| 10_000 - bp));
        let distributed_recipient = distribution.map(|(unit, bp)| recipient(unit, bp));
        let applied_buffs = self.offense_buffs(offense, |_| true);
        let actor_mechanics = self.mechanics(actor);
        let derived_critical = crit_rate_bp.and(actor_mechanics.as_ref());
        let crit_rate_from_defense = |defense| {
            derived_critical
                .as_ref()
                .map_or(0, |rules| rules.crit_rate_from_defense_bp(defense))
        };
        let break_effect = self.plan.units[actor].stats.break_effect_bp.saturating_add(
            derived_critical
                .as_ref()
                .map_or(0, |rules| rules.break_effect_bonus_bp(self, actor)),
        );
        let crit_from_break = |bonus: OffenseBuffs| {
            derived_critical.as_ref().map_or((0, 0), |rules| {
                rules.crit_from_break_effect_bp(break_effect.saturating_add(bonus.break_effect_bp))
            })
        };
        // Compare the same roll with each counterfactual crit rate during attribution.
        let crit_roll = crit_rate_bp
            .filter(|rate| {
                rate.saturating_add(applied_buffs.crit_rate_bp)
                    .saturating_add(crit_from_break(applied_buffs).0)
                    .saturating_add(crit_rate_from_defense(
                        self.defense_with_buff(actor, applied_buffs.defense_bp),
                    ))
                    > 0
            })
            .map(|_| self.rng.below(10_000));
        let damage_with = |recipient: DamageRecipient,
                           mut bonus: OffenseBuffs,
                           allow: &dyn Fn(usize) -> bool| {
            let mut defender = self.damage_target(actor, recipient.unit, element, &event, allow);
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
            let (break_crit_rate, break_crit_damage) = crit_from_break(bonus);
            let total_crit_rate = crit_rate_bp
                .unwrap_or_default()
                .saturating_add(bonus.crit_rate_bp)
                .saturating_add(break_crit_rate)
                .saturating_add(crit_rate_from_defense(defense));
            let crit_blocked_by_rapid_evolution = self.enemies().contains(&recipient.unit)
                && self.units[recipient.unit].enemy_state.rapid_evolution
                && self.is_party_unit(actor)
                && self.units[actor].sam_predator_break_bp == 0;
            let rolled_critical = !crit_blocked_by_rapid_evolution
                && crit_roll.is_some_and(|roll| roll < u64::from(total_crit_rate));
            let critical = !crit_blocked_by_rapid_evolution
                && (matches!(critical, DamageCritical::Guaranteed) || rolled_critical);
            bonus.crit_damage_bp = bonus.crit_damage_bp.saturating_add(break_crit_damage);
            if rolled_critical && let Some(rules) = &actor_mechanics {
                bonus.crit_damage_bp =
                    bonus
                        .crit_damage_bp
                        .saturating_add(rules.crit_rate_overflow_damage_bp(
                            self,
                            actor,
                            total_crit_rate,
                        ));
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
                            && self.is_ultimate_damage(actor, &event))
                        || (status.kind == DebuffKind::DotVulnerability
                            && kind == DamageKind::DamageOverTime)
                        || (status.kind.is_break_vulnerability() && kind.is_break())
                })
                .map(|status| status.source)
                .chain(
                    state.statuses[StatusKind::Vulnerability.index()].map(|status| status.source),
                )
                .chain(self.allies().filter(|&owner| {
                    self.offense_buffs_from(owner, offense) != OffenseBuffs::default()
                        || self.ally_damage_factor_from(owner, actor, &event) != 10_000
                        || self.target_auras_from(owner, actor, target, element, &event)
                            != DamageTargetAura::default()
                }))
                .filter(|&source| {
                    source != self.memosprite_owner(actor).unwrap_or(actor)
                        && source < self.plan.ally_count
                })
                .collect();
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
            if let Some(rules) = ultimate {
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
        } else {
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
            if let Some(rules) = ultimate {
                rules.capture_ultimate_damage(self, actor, target, amount, &[]);
            }
            self.deal_damage(actor, target, kind, amount, critical);
            if let Some((recipient, amount)) = distributed_damage {
                self.deal_damage(actor, recipient, kind, amount, critical);
            }
        }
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
        critical
    }

    pub(super) fn true_damage(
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

    pub(super) fn notify_ally_damage(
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

    fn incoming_reduction_bp(&self, actor: usize, target: usize, kind: DamageKind) -> u32 {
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

    fn damage_distribution(&self, actor: usize, target: usize) -> Option<(usize, u16)> {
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

    #[expect(clippy::too_many_lines)]
    fn deal_damage(
        &mut self,
        actor: usize,
        mut target: usize,
        kind: DamageKind,
        amount: u32,
        critical: bool,
    ) {
        if matches!(
            &self.plan.units[target].kit,
            Kit::OfficialEnemy(kit)
                if matches!(
                    kit.passive,
                    EnemyPassiveKind::SundayEchoSharedHp { .. }
                        | EnemyPassiveKind::PolluxArmSharedHp { .. }
                        | EnemyPassiveKind::AsFeixiaoPart { .. }
                )
        ) && let Some(owner) = self.units[target].enemy_state.summon_owner
            && owner != target
            && self.units[owner].hp > 0
        {
            target = owner;
        }
        if !matches!(kind, DamageKind::DamageOverTime)
            && let Some((guardian, _)) = self.units[target].enemy_state.guarded_by
            && guardian != target
            && self.units[guardian].hp > 0
        {
            self.units[target].enemy_state.guard_triggered_in_attack = true;
            target = guardian;
        }
        if self.units[target].enemy_state.barrier_active
            && !matches!(kind, DamageKind::DamageOverTime)
        {
            self.units[target].enemy_state.barrier_active = false;
            self.emit(
                EventKind::Damage {
                    kind,
                    amount: 0,
                    hp_loss: 0,
                    absorbed: amount,
                    critical,
                },
                Some(actor),
                Some(target),
            );
            self.emit(
                EventKind::StatusExpired(StatusKind::Barrier),
                Some(actor),
                Some(target),
            );
            return;
        }
        let team_shield_absorbed = if self.is_party_unit(target) && self.sunday_team_shield > 0 {
            let blocked = self.sunday_team_shield.min(amount);
            self.sunday_team_shield -= blocked;
            if self.sunday_team_shield == 0 {
                self.emit(EventKind::ShieldDepleted, Some(actor), Some(target));
            }
            blocked
        } else {
            0
        };
        let remaining_after_team = amount - team_shield_absorbed;
        let shield_absorbed = {
            let state = &self.units[target];
            let fixture = state.magnitude(StatusKind::Shield);
            let unit_shield = state
                .shields
                .iter()
                .map(|shield| shield.amount)
                .fold(fixture, u32::max);
            unit_shield.min(remaining_after_team)
        };
        let mut absorbed = team_shield_absorbed + shield_absorbed;
        let mut incoming = amount - absorbed;
        if incoming > 0 && self.is_party_unit(target) {
            for owner in self.allies() {
                if self.is_targetable(owner)
                    && let Some(rules) = self.mechanics(owner)
                {
                    let blocked = rules
                        .absorb_ally_damage(self, owner, incoming)
                        .min(incoming);
                    incoming -= blocked;
                    absorbed += blocked;
                }
            }
        }
        let preserved_hp = u32::from(self.protect_from_fatal_hp_overflow(target, incoming));
        let tomb_max_pips = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::DeathTomb { max_pips, .. } => Some(max_pips),
                _ => None,
            },
            _ => None,
        };
        let hp_loss = if let Some(max_pips) = tomb_max_pips {
            // 3012030 永眠墓碣 (301203003 化入永恒的延续): fixed 5 HP pips; loses 1 pip per attack,
            // Weakness Break, or DoT tick regardless of raw damage numbers.
            let should_deduct = match kind {
                DamageKind::DamageOverTime | DamageKind::WeaknessBreak => amount > 0,
                _ => {
                    if amount > 0
                        && self.units[target].enemy_state.death_tomb_attack_index_hit
                            != self.attack_index
                    {
                        self.units[target].enemy_state.death_tomb_attack_index_hit =
                            self.attack_index;
                        true
                    } else {
                        false
                    }
                }
            };
            if should_deduct && self.units[target].enemy_state.death_tomb_pips > 0 {
                self.units[target].enemy_state.death_tomb_pips -= 1;
            }
            let remaining_pips = self.units[target].enemy_state.death_tomb_pips;
            let max_hp = self.effective_max_hp(target).max(1);
            let target_hp = if remaining_pips == 0 {
                0
            } else {
                let scaled = u64::from(max_hp).saturating_mul(u64::from(remaining_pips))
                    / u64::from(max_pips.max(1));
                u32::try_from(scaled).unwrap_or(max_hp).max(1)
            };
            let before = self.units[target].hp;
            let loss = before.saturating_sub(target_hp);
            self.units[target].hp = target_hp;
            loss
        } else {
            let state = &mut self.units[target];
            let loss = state.hp.saturating_sub(preserved_hp).min(incoming);
            state.hp -= loss;
            loss
        };
        if matches!(
            self.plan.units[target].kit,
            Kit::Enemy(_) | Kit::OfficialEnemy(_)
        ) {
            self.enemy_hp_lost += hp_loss;
        }
        if hp_loss > 0
            && matches!(
                &self.plan.units[target].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(
                        kit.passive,
                        EnemyPassiveKind::AquilaPart { .. }
                            | EnemyPassiveKind::AquilaSunThunderCrow { .. }
                            | EnemyPassiveKind::AsDoomsdayPart { .. }
                    )
            )
            && let Some(owner) = self.units[target].enemy_state.summon_owner
            && owner != target
            && self.units[owner].hp > 0
        {
            let mirrored = hp_loss.min(self.units[owner].hp);
            self.units[owner].hp -= mirrored;
            self.enemy_hp_lost += mirrored;
            if self.units[owner].hp == 0 && !self.try_boss_phase_transition(owner) {
                self.confirm_defeat(actor, owner);
            }
        }
        if hp_loss > 0
            && self.is_party_unit(actor)
            && let Some(owner) = self.units[target].enemy_state.summon_owner
            && owner != target
            && self.units[owner].hp > 0
            && self.is_official_enemy_id(owner, "2004014")
        {
            let mirrored = hp_loss.min(self.units[owner].hp);
            self.units[owner].hp -= mirrored;
            self.enemy_hp_lost += mirrored;
            if self.units[owner].hp == 0 && !self.try_boss_phase_transition(owner) {
                self.confirm_defeat(actor, owner);
            }
        }
        if amount > 0
            && self.is_party_unit(actor)
            && self.enemies().contains(&target)
            && self.units[target].enemy_state.aquila_last_hit_attack_index != self.attack_index
        {
            self.units[target].enemy_state.aquila_last_hit_attack_index = self.attack_index;
            self.aquila_on_enemy_hit_by_ally(actor);
            self.sparkle_con_on_enemy_hit_by_ally(target);
            self.as_immortal_on_enemy_hit_by_ally(target);
            self.as_hoolay_on_enemy_hit_by_ally(actor, target);
        }
        self.emit(
            EventKind::Damage {
                kind,
                amount,
                hp_loss,
                absorbed,
                critical,
            },
            Some(actor),
            Some(target),
        );
        self.record_aha_damage(actor, target, kind, amount);
        self.notify_ally_damage(actor, target, kind, hp_loss);
        if self.is_party_unit(target) && hp_loss > 0 {
            self.on_pollux_ally_hp_loss(hp_loss);
        }
        self.accrue_elation_debt(actor, target, hp_loss);
        if shield_absorbed > 0 {
            self.deplete_shields(target, remaining_after_team);
            if self.enemies().contains(&target)
                && self.shield_amount(target) == 0
                && self.units[target].enemy_state.enhanced_state
                && self.units[target].enemy_state.toughness_locked
                && matches!(
                    &self.plan.units[target].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, EnemyPassiveKind::SundayChoir { .. })
                )
            {
                let state = &mut self.units[target].enemy_state;
                state.enhanced_state = false;
                state.toughness_locked = false;
                state.enhanced_damage_bonus_bp = 0;
                state.damage_reduction_bp = 0;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(target),
                );
            }
        }
        let attack_index = (self.enemy_action == Some(actor)
            && matches!(kind, DamageKind::Direct | DamageKind::FollowUp))
        .then_some(self.attack_index);
        self.record_team_hp_loss(target, hp_loss, attack_index);
        // 302402006 SGE-熔火垓心: ally attacks that spent burning SP deal +30% extra fixed Fire damage.
        if amount > 0
            && matches!(kind, DamageKind::Direct)
            && self.attack_sp_spent > 0
            && self.is_party_unit(actor)
            && self.enemies().contains(&target)
            && self.units[target].hp > 0
        {
            let bonus_bp = self.active_sam_burning_sp_bonus_fire_bp();
            if bonus_bp > 0 {
                let extra = percentage_of(amount, bonus_bp);
                if extra > 0 {
                    self.deal_damage(actor, target, DamageKind::Additional, extra, false);
                }
            }
        }
        if amount > 0 {
            self.notify_ally_health_event(target, attack_index);
            if self.enemy_action == Some(actor)
                && self.enemies().contains(&actor)
                && self.units[actor].enemy_state.gold_blood_dot_ratio_bp > 0
                && self.is_party_unit(target)
            {
                self.units[target].gold_blood_attack_damage = self.units[target]
                    .gold_blood_attack_damage
                    .saturating_add(amount);
            }
            if self.enemies().contains(&target)
                && matches!(
                    &self.plan.units[target].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, EnemyPassiveKind::LimaoReporterPhoto { .. })
                )
            {
                let killer_candidate = if kind != DamageKind::TrueDamage {
                    let candidate = self.memosprite_owner(actor).unwrap_or(actor);
                    (self.allies().contains(&candidate) && self.units[candidate].hp > 0)
                        .then_some(candidate)
                } else {
                    None
                };
                let state = &mut self.units[target].enemy_state;
                state.limao_attack_damage = state.limao_attack_damage.saturating_add(amount);
                if let Some(candidate) = killer_candidate {
                    state.limao_killer = Some(candidate);
                }
            }
            if self.enemies().contains(&target)
                && let Some(duelist) = self.units[target].enemy_state.deadlock_target
            {
                let actual_actor = self.memosprite_owner(actor).unwrap_or(actor);
                if actual_actor == duelist {
                    let rem = self.units[target]
                        .enemy_state
                        .deadlock_hp_remaining
                        .saturating_sub(amount);
                    self.units[target].enemy_state.deadlock_hp_remaining = rem;
                    if rem == 0 && self.units[target].hp > 0 {
                        self.finish_claymore_deadlock(target, true);
                    }
                }
            }
        }
        if kind == DamageKind::Elation
            && self.enemies().contains(&target)
            && matches!(
                &self.plan.units[target].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, EnemyPassiveKind::MagicalTroupeWeather { .. })
            )
        {
            // OnBeforeMortallyWonded (hp == 0): switches Rain -> Sun (+2 Punchline) before Deathrattle;
            // OnAfterBeingHitAll (hp > 0): switches Rain -> Sun (+2 Punchline, 25% self delay).
            self.switch_magical_troupe_to_sun(target, self.units[target].hp > 0);
        }
        if self.enemies().contains(&actor)
            && self.is_party_unit(target)
            && matches!(kind, DamageKind::Direct | DamageKind::FollowUp)
        {
            self.enemy_attacked_party_in_action = true;
        }
        if hp_loss > 0
            && let Some(mechanics) = self.mechanics(target)
        {
            mechanics.after_hp_loss(self, target, actor, hp_loss);
        }
        if hp_loss > 0 {
            if self.enemies().contains(&target)
                && matches!(
                    &self.plan.units[target].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(
                            kit.passive,
                            EnemyPassiveKind::AntiCreatorPartMythos { .. }
                                | EnemyPassiveKind::AntiCreatorPartLogos { .. }
                        )
                )
                && let Some(owner) = self.units[target].enemy_state.summon_owner
                && owner != target
                && self.units[owner].hp > 0
            {
                self.anti_creator_transfer_part_damage(actor, owner, kind, amount, critical);
            }
            if self.enemies().contains(&target)
                && !matches!(kind, DamageKind::DamageOverTime)
                && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
                && let EnemyPassiveKind::SamSwarmBoss {
                    erosion_ratio_bp, ..
                } = kit.passive
            {
                let max_hp = self.effective_max_hp(target);
                let missing_hp = max_hp.saturating_sub(self.units[target].hp);
                let add = percentage_of(hp_loss, erosion_ratio_bp);
                let state = &mut self.units[target].enemy_state;
                state.sam_erosion_pool = state.sam_erosion_pool.saturating_add(add).min(missing_hp);
            }
            if self.units[target].enemy_state.vanity_crown.is_some()
                && !matches!(
                    kind,
                    DamageKind::DamageOverTime | DamageKind::WeaknessBreak | DamageKind::SuperBreak
                )
            {
                self.units[target].enemy_state.vanity_attack_damage = self.units[target]
                    .enemy_state
                    .vanity_attack_damage
                    .saturating_add(hp_loss);
            }
            self.notify_ally_hp_loss(target);
            if self.units[target].hp > 0
                && !self.units[target].enemy_state.aux_flag
                && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
                && let EnemyPassiveKind::GuardianShadowEdicts {
                    hp_threshold_bp, ..
                } = kit.passive
            {
                let max_hp = self.effective_max_hp(target).max(1);
                if u64::from(self.units[target].hp) * 10_000
                    <= u64::from(max_hp) * u64::from(hp_threshold_bp)
                {
                    self.units[target].enemy_state.aux_flag = true;
                }
            }
            if kind == DamageKind::Elation
                && self.units[target].hp > 0
                && self.units[target].enemy_state.enhanced_state
                && matches!(
                    &self.plan.units[target].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, EnemyPassiveKind::CurseOfKnowledge { .. })
                )
            {
                let state = &mut self.units[target].enemy_state;
                state.enhanced_state = false;
                state.enhanced_damage_bonus_bp = 0;
                state.damage_reduction_bp = 0;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(target),
                );
            }
            if self.units[target].hp > 0
                && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
                && let EnemyPassiveKind::ApoliFallenBlood {
                    phase1_hit_advance_bp,
                    barrier_hp_threshold_bp,
                    barrier_dr_bp,
                    barrier_speed_bp,
                    barrier_break_dmg_bp,
                    ..
                } = kit.passive
            {
                self.apoli_on_damaged(
                    actor,
                    target,
                    kind,
                    hp_loss,
                    phase1_hit_advance_bp,
                    barrier_hp_threshold_bp,
                    barrier_dr_bp,
                    barrier_speed_bp,
                    barrier_break_dmg_bp,
                );
            }
        }
        if self.units[target].hp == 0 {
            if let Some(mechanics) = self.mechanics(target)
                && mechanics.prevent_defeat(self, target)
                && self.units[target].hp > 0
            {
                return;
            }
            if self.enemies().contains(&actor)
                && self.allies().contains(&target)
                && (self.try_team_rescue(actor, target)
                    || (matches!(kind, DamageKind::Direct | DamageKind::FollowUp)
                        && self.try_ally_rescue(target)))
            {
                return;
            }
            if self.allies().contains(&target) && self.aquila_try_black_erosion(target) {
                return;
            }
            if self.enemies().contains(&target)
                && (self.aquila_try_disable_part(actor, target)
                    || self.try_anti_creator_part_break(actor, target)
                    || self.try_official_enemy_revive(target)
                    || self.try_boss_phase_transition(target))
            {
                return;
            }
            self.confirm_defeat(actor, target);
        }
    }

    fn try_official_enemy_revive(&mut self, target: usize) -> bool {
        let (heal_max_hp_bp, speed_bonus_bp, max_toughness) = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::MaraRebirth {
                    heal_max_hp_bp,
                    speed_bonus_bp,
                } => (heal_max_hp_bp, speed_bonus_bp, kit.max_toughness),
                _ => return false,
            },
            _ => return false,
        };
        if self.units[target].enemy_state.aux_flag || !self.units[target].enemy_state.has_rebirth()
        {
            return false;
        }
        let state = &mut self.units[target];
        state.enemy_state.aux_flag = true;
        state.enemy_state.revived_in_current_hit = true;
        state
            .enemy_state
            .dispellable_buffs
            .retain(|buff| !matches!(buff, EnemyBuffKind::Rebirth));
        // Silent DispelStatus on self upon Rebirth (clears debuffs, DoTs, freeze, shocks, entanglement).
        state.debuffs.clear();
        state.skill_dots.clear();
        state.break_dots.clear();
        state.shocks.clear();
        state.frozen = None;
        state.entanglement = None;
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(target),
            Some(target),
        );
        self.refresh_shape_shifter_draining_hit();
        self.set_toughness(target, target, max_toughness);
        let heal_amount = percentage_of(self.effective_max_hp(target), heal_max_hp_bp).max(1);
        self.restore_hp_unmodified(target, target, heal_amount);
        if speed_bonus_bp > 0 {
            self.units[target].enemy_state.dispellable_buffs.push(
                EnemyBuffKind::RebirthAccelerate {
                    speed_ratio_bp: speed_bonus_bp,
                },
            );
            self.emit(
                EventKind::StatusApplied(StatusKind::SpeedUp),
                Some(target),
                Some(target),
            );
        }
        true
    }

    fn try_boss_phase_transition(&mut self, target: usize) -> bool {
        let (max_phases, max_toughness, actions_per_turn) = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => (
                kit.max_boss_phases(),
                kit.max_toughness,
                kit.actions_per_turn,
            ),
            _ => return false,
        };
        if self.units[target].enemy_state.boss_phase >= max_phases {
            return false;
        }
        let new_phase = self.units[target].enemy_state.boss_phase.saturating_add(1);
        let state = &mut self.units[target];
        state.enemy_state.boss_phase = new_phase;
        state.enemy_state.ai_flag = 1;
        state.enemy_state.enhanced_state = false;
        state.enemy_state.toughness_locked = false;
        state.enemy_state.extra_action_enabled = actions_per_turn > 1;
        state.enemy_state.revived_in_current_hit = true;
        // Official HSR boss phase transition cleanses debuffs, DoTs, and control states.
        state.statuses.fill(None);
        state.debuffs.clear();
        state.skill_dots.clear();
        state.break_dots.clear();
        state.shocks.clear();
        state.frozen = None;
        state.entanglement = None;
        self.set_toughness(target, target, max_toughness);
        let full_hp = self.effective_max_hp(target).max(1);
        self.restore_hp_unmodified(target, target, full_hp);
        self.on_boss_phase_changed(target, new_phase);
        true
    }

    pub(super) fn refresh_bronya_weakness_lock(&mut self) {
        let bronyas: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit)
                            if kit.passive == EnemyPassiveKind::BronyaWeaknessLock
                    )
            })
            .collect();
        for bronya in bronyas {
            let has_teammate = self
                .enemies()
                .any(|unit| unit != bronya && self.units[unit].hp > 0);
            let was_locked = self.units[bronya].enemy_state.toughness_locked;
            self.units[bronya].enemy_state.toughness_locked = has_teammate;
            if was_locked && !has_teammate {
                // MMonster_W1_Bronya_00_WeakPointProtected OnDestroy: Bronya_AICounter_Act2 = 1.
                self.units[bronya].enemy_state.ai_flag = 1;
            }
        }
    }

    pub(super) fn release_svarog_capture(&mut self, arm: usize, reset_can_capture: bool) {
        if let Some(victim) = self.units[arm].enemy_state.svarog_captured_ally.take() {
            if self.units[victim].hp > 0 {
                self.units[victim].departed = false;
            }
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(arm),
                Some(arm),
            );
        }
        if reset_can_capture {
            self.units[arm].enemy_state.aux_flag = true;
        }
    }

    #[expect(clippy::too_many_lines)]
    fn on_boss_phase_changed(&mut self, target: usize, new_phase: u8) {
        if self.dispatch_boss_phase_changed(target, new_phase) {
            return;
        }
        let elite_kind = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.selector {
                EnemyActionSelector::Elite(kind) => Some(kind),
                _ => None,
            },
            _ => None,
        };
        match elite_kind {
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Boss(
                super::enemy::jarilo::bosses::Ai::Cocolia,
            ))) => {
                self.units[target].enemy_state.enhanced_damage_bonus_bp = 0;
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Boss(
                super::enemy::jarilo::bosses::Ai::Gepard,
            ))) => {
                self.units[target].enemy_state.aux_counter = 1;
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Boss(
                super::enemy::jarilo::bosses::Ai::Bronya,
            ))) => {
                self.units[target].enemy_state.ai_flag = 2;
                self.refresh_bronya_weakness_lock();
            }
            Some(EliteAiKind::Jarilo(super::enemy::jarilo::Ai::Boss(
                super::enemy::jarilo::bosses::Ai::Svarog,
            ))) => {
                self.units[target].enemy_state.svarog_arm_summon_cd = 0;
            }
            Some(EliteAiKind::Erxiang(super::enemy::erxiang::Ai::BossesA(
                super::enemy::erxiang::bosses_a::Ai::MurataPainter,
            ))) => {
                self.units[target].enemy_state.ai_flag = 1;
            }
            Some(EliteAiKind::Erxiang(super::enemy::erxiang::Ai::BossesB(
                super::enemy::erxiang::bosses_b::Ai::EvilLotus,
            ))) => {
                self.units[target].enemy_state.ai_flag = 1;
                self.units[target].enemy_state.toughness_locked = false;
                if new_phase >= 2 {
                    self.summon_specific_enemy(target, "5022010", None);
                    self.summon_specific_enemy(target, "5022010", None);
                }
            }
            _ => {}
        }

        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => return,
        };
        match passive {
            EnemyPassiveKind::KafkaPursuit {
                max_triggers_per_turn,
                ..
            } => {
                self.units[target].enemy_state.kafka_pursuit_charges = max_triggers_per_turn;
            }
            EnemyPassiveKind::YanqingSwordFormation { .. } => {
                let state = &mut self.units[target].enemy_state;
                state.yanqing_sword_formation_active = false;
                state.speed_bonus_micros = 0;
                let swords: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(target)
                            && matches!(
                                &self.plan.units[unit].kit,
                                Kit::OfficialEnemy(other)
                                    if other.passive == EnemyPassiveKind::YanqingFlyingSword
                            )
                    })
                    .collect();
                for sword in swords {
                    self.units[sword].enemy_state.summon_owner = None;
                    self.confirm_defeat(target, sword);
                }
            }
            EnemyPassiveKind::Xuanlu => {
                let state = &mut self.units[target].enemy_state;
                state.xuanlu_turn_flag = 1;
                state.xuanlu_can_use_ultra = false;
                state.temp_defense_bonus_bp = 0;
                state.temp_defense_expires_after_turn = 0;
            }
            EnemyPassiveKind::HoolayWarhead {
                phase2_speed_bp,
                wolf_delay_bp,
                ..
            } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                state.hoolay_summon_cd = 0;
                if state.moon_rage {
                    state.speed_ratio_bonus_bp = phase2_speed_bp;
                    state.ai_flag = 5;
                }
                let living_enemies = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                if living_enemies < 5 {
                    self.summon_hoolay_wolves(target, wolf_delay_bp);
                }
            }
            EnemyPassiveKind::AsDoomsdayCore { .. } => {
                self.as_doomsday_revive_parts(target);
            }
            EnemyPassiveKind::AsStarcrusherBoss {
                phase2_max_hp_ratio_bp,
                stance_layers,
                unbroken_dr_bp,
                broken_vuln_bp,
                ..
            } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                if state.as_starcrusher_broken_vuln_active {
                    state.as_starcrusher_broken_vuln_active = false;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_sub(broken_vuln_bp);
                }
                state.damage_reduction_bp = unbroken_dr_bp;
                state.toughness_layers_remaining = stance_layers;
                state.as_starcrusher_charged = false;
                state.toughness_locked = false;
                state.ai_flag = 1;
                state.aux_counter = 0;
                state.max_hp_scale_bp = phase2_max_hp_ratio_bp;
                let scaled_full_hp = self.effective_max_hp(target).max(1);
                self.units[target].hp = scaled_full_hp;
            }
            EnemyPassiveKind::AsCocoliaBoss {
                unbroken_dr_bp,
                broken_vuln_bp,
                ..
            } if new_phase >= 2 => {
                self.as_cocolia_on_phase2_transition(target, unbroken_dr_bp, broken_vuln_bp);
            }
            EnemyPassiveKind::StarcrusherCarapace {
                phase2_max_hp_ratio_bp,
                ..
            } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                state.damage_reduction_bp = 0;
                state.aux_flag = false;
                state.aux_counter = 0;
                state.max_hp_scale_bp = phase2_max_hp_ratio_bp;
                let scaled_full_hp = self.effective_max_hp(target).max(1);
                self.units[target].hp = scaled_full_hp;
            }
            EnemyPassiveKind::SundayChoir {
                p12_layers,
                p3_layers,
                p3_hp_ratio_bp,
                p3_stance_ratio_bp,
                ..
            } => {
                self.units[target].shields.clear();
                self.units[target].enemy_state.damage_reduction_bp = 0;
                self.units[target].enemy_state.enhanced_damage_bonus_bp = 0;
                self.units[target].enemy_state.toughness_locked = false;
                if new_phase == 2 {
                    self.units[target].enemy_state.toughness_layers_remaining = p12_layers;
                } else if new_phase >= 3 {
                    // Phase 3 (造物的工): dismiss 3022010 echoes, 50% Max HP, 9-layer 60% toughness, all 7 weaknesses, 太初有力.
                    let echoes: Vec<_> = self
                        .enemies()
                        .filter(|&unit| {
                            self.units[unit].hp > 0
                                && self.is_official_enemy_id(unit, "3022010")
                                && self.units[unit].enemy_state.summon_owner == Some(target)
                        })
                        .collect();
                    for echo in echoes {
                        self.units[echo].enemy_state.summon_owner = None;
                        self.units[echo].hp = 0;
                        self.units[echo].departed = true;
                        self.units[echo].enemy_state.dormant_summon = true;
                    }
                    let base_toughness = self.plan.units[target].kit.max_toughness();
                    let p3_layer_toughness =
                        u16::try_from(percentage_of(u32::from(base_toughness), p3_stance_ratio_bp))
                            .unwrap_or(base_toughness)
                            .max(1);
                    {
                        let state = &mut self.units[target].enemy_state;
                        state.max_hp_scale_bp = p3_hp_ratio_bp;
                        state.layer_max_toughness = p3_layer_toughness;
                        state.toughness_layers_remaining = p3_layers;
                        state.dynamic_weaknesses = [true; Element::COUNT];
                        state.extra_action_enabled = false;
                        state.sunday_time_pause_active = true;
                        state.sunday_time_pause_counter = 7;
                    }
                    let scaled_full_hp = self.effective_max_hp(target).max(1);
                    self.units[target].hp = scaled_full_hp;
                    self.set_toughness(target, target, p3_layer_toughness);
                }
            }
            EnemyPassiveKind::JudgeOfOblivionPassive {
                stance_layers,
                unbroken_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                let base_toughness = self.plan.units[target].kit.max_toughness();
                let state = &mut self.units[target].enemy_state;
                state.toughness_layers_remaining = stance_layers;
                state.layer_max_toughness = base_toughness;
                state.damage_reduction_bp = unbroken_dr_bp;
                if state.judge_of_oblivion_broken_vuln_active {
                    state.judge_of_oblivion_broken_vuln_active = false;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_sub(broken_vuln_bp);
                }
                state.judge_of_oblivion_charge01_turns = 0;
                state.judge_of_oblivion_charge01_target = None;
                state.judge_of_oblivion_attack_flag = 0;
                state.judge_of_oblivion_next_attack_flag = 1;
                state.judge_of_oblivion_charge02_active = false;
                state.judge_of_oblivion_charge02_target = None;
                state.speed_ratio_bonus_bp = 0;
            }
            EnemyPassiveKind::SparkleConBoss { .. } => {
                if self.units[target].enemy_state.sparkle_con_pk_active {
                    self.sparkle_con_dismiss_pk(target);
                }
                let state = &mut self.units[target].enemy_state;
                state.sparkle_con_pk_opened_in_phase = false;
                state.sparkle_con_retained_dr_bp = 0;
                state.damage_reduction_bp = 0;
                state.control_immune = false;
                state.ai_flag = 1;
            }
            EnemyPassiveKind::PomPomKingBoss { .. } => {
                let state = &mut self.units[target].enemy_state;
                state.pom_pom_king_steam_active = false;
                state.pom_pom_king_antibacterial_stacks = 0;
                state.pom_pom_king_charged = false;
                state.enhanced_state = false;
                state.enhanced_damage_bonus_bp = 0;
                state.damage_reduction_bp = 0;
                state.toughness_locked = false;
                state.ai_flag = 1;
            }
            EnemyPassiveKind::ApoliFallenBlood {
                phase2_mitosis_speed,
                ..
            } => {
                let state = &mut self.units[target].enemy_state;
                state.apoli_barrier_hp = 0;
                state.apoli_barrier_max = 0;
                state.apoli_gluttonous_eyes = 0;
                state.apoli_instability_charges = 0;
                state.damage_reduction_bp = 0;
                state.speed_ratio_bonus_bp = 0;
                state.toughness_locked = false;
                state.extra_action_enabled = true;
                self.enemy_apoli_instability_countdown = None;
                self.enemy_apoli_mitosis_countdown = Some(SummonTurn {
                    name: "apoli_mitosis",
                    speed_micros: u64::from(phase2_mitosis_speed) * 1_000_000,
                    gauge_quanta: GAUGE_FULL,
                    can_advance: false,
                    advanced_to_front: false,
                });
            }
            EnemyPassiveKind::GuijiAsatPramad { .. } => {
                self.units[target].enemy_state.guiji_charged = false;
                if new_phase >= 2 && self.enemy_guiji_showtime_countdown.is_none() {
                    self.enemy_guiji_showtime_countdown = Some(SummonTurn {
                        name: "guiji_showtime",
                        speed_micros: 100 * 1_000_000,
                        gauge_quanta: GAUGE_FULL,
                        can_advance: false,
                        advanced_to_front: false,
                    });
                }
            }
            EnemyPassiveKind::AsKafkaDominator { .. } => {
                self.as_kafka_on_phase_changed(target, new_phase);
            }
            EnemyPassiveKind::AsImmortalDeer { .. } => {
                self.as_immortal_on_phase_changed(target, new_phase);
            }
            EnemyPassiveKind::AsHoolayAlpha { .. } => {
                self.as_hoolay_on_phase_changed(target, new_phase);
            }
            EnemyPassiveKind::AsFeixiaoShadowGeneral {
                unbroken_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                {
                    let state = &mut self.units[target].enemy_state;
                    state.ai_flag = 1;
                    state.as_feixiao_skill09_prepare = true;
                    state.as_feixiao_charging = false;
                    state.extra_action_enabled = false;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_feixiao_broken_vuln_active {
                        state.as_feixiao_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                    }
                }
                let parts: Vec<_> = self
                    .enemies()
                    .filter(|&u| {
                        u != target
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.summon_owner == Some(target)
                    })
                    .collect();
                for part in parts {
                    self.units[part].enemy_state.as_feixiao_part_resonant = false;
                    let max_t = self.plan.units[part].kit.max_toughness();
                    self.set_toughness(target, part, max_t);
                }
            }
            EnemyPassiveKind::AsInstigatorPhantylia {
                unbroken_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                // Dismiss Phase 1 lotuses on Phase 2 transition.
                let lotuses: Vec<_> = self
                    .enemies()
                    .filter(|&u| {
                        u != target
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.summon_owner == Some(target)
                    })
                    .collect();
                for lotus in lotuses {
                    self.units[lotus].enemy_state.summon_owner = None;
                    self.units[lotus].hp = 0;
                    self.units[lotus].departed = true;
                    self.units[lotus].enemy_state.dormant_summon = true;
                }
                let state = &mut self.units[target].enemy_state;
                state.ai_flag = 0;
                state.as_instigator_summon_times = 0;
                state.as_instigator_lotus_charge = false;
                state.as_instigator_lotus_dr_bp = 0;
                state.multi_locked_targets.clear();
                state.toughness_locked = false;
                state.damage_reduction_bp = unbroken_dr_bp;
                if state.as_instigator_broken_vuln_active {
                    state.as_instigator_broken_vuln_active = false;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_sub(broken_vuln_bp);
                }
            }
            EnemyPassiveKind::ArgentiBoss => {
                let statues: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != target
                            && self.units[unit].hp > 0
                            && matches!(
                                &self.plan.units[unit].kit,
                                Kit::OfficialEnemy(other)
                                    if matches!(
                                        other.enemy_id.as_str(),
                                        "3021020" | "3021030" | "3021040"
                                    )
                            )
                    })
                    .collect();
                for statue in statues {
                    self.units[statue].enemy_state.deathrattle_triggered = true;
                    self.confirm_defeat(target, statue);
                }
            }
            EnemyPassiveKind::AntiCreatorCore {
                phase2_hp_ratio_bp,
                phase3_hp_ratio_bp,
                ..
            } => {
                let hp_ratio = if new_phase == 2 {
                    phase2_hp_ratio_bp
                } else {
                    phase3_hp_ratio_bp
                };
                {
                    let state = &mut self.units[target].enemy_state;
                    state.max_hp_scale_bp = hp_ratio;
                    state.anti_creator_part00_charge = false;
                    state.anti_creator_part01_charge = false;
                    state.anti_creator_skill07_charging = false;
                    state.anti_creator_part_locked_targets.clear();
                }
                let scaled_full_hp = self.effective_max_hp(target).max(1);
                self.units[target].hp = scaled_full_hp;
                self.anti_creator_on_phase_transition(target, new_phase);
            }
            EnemyPassiveKind::AventurineBoss { .. } => {
                self.cleanup_aventurine_gamble_artifacts(target);
            }
            EnemyPassiveKind::DeathMemeBoss { .. } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                state.death_sunset_active = false;
                state.death_sunset_stacks = 0;
                state.death_nightfall_active = false;
                state.death_nightfall_locked = [None, None];
                state.death_used_eulogy_in_cycle = false;
                state.death_end_turn_after_action = false;
                state.temp_damage_stacks = 0;
                state.temp_damage_per_stack_bp = 0;
                state.temp_damage_expires_after_turn = 0;
            }
            EnemyPassiveKind::AquilaBoss { .. } => {
                if new_phase == 2 {
                    let state = &mut self.units[target].enemy_state;
                    state.aquila_temperature = 0;
                    state.aquila_helium_flash = 0;
                    state.aquila_thunder_dark = 20;
                    state.aquila_thunder_light = 0;
                    state.aquila_ionized = false;
                    self.aquila_repair_part(target, false);
                    self.aquila_repair_part(target, true);
                } else if new_phase >= 3 {
                    let state = &mut self.units[target].enemy_state;
                    state.aquila_temperature = 0;
                    state.aquila_helium_flash = 0;
                    state.aquila_thunder_dark = 0;
                    state.aquila_thunder_light = 0;
                    state.aquila_ionized = false;
                    state.aquila_black_tide_sync = 20;
                    let crows: Vec<_> = self
                        .enemies()
                        .filter(|&unit| {
                            self.units[unit].hp > 0
                                && self.is_official_enemy_id(unit, "4012080")
                                && self.units[unit].enemy_state.summon_owner == Some(target)
                        })
                        .collect();
                    for crow in crows {
                        self.units[crow].enemy_state.summon_owner = None;
                        self.units[crow].hp = 0;
                        self.units[crow].departed = true;
                        self.units[crow].enemy_state.dormant_summon = true;
                    }
                    self.aquila_repair_part(target, false);
                    self.aquila_repair_part(target, true);
                }
            }
            EnemyPassiveKind::FlameReaverBoss {
                dr_per_stack_bp,
                initial_dr_stacks,
                ..
            } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                state.flame_reaver_dr_stacks = initial_dr_stacks;
                state.damage_reduction_bp =
                    dr_per_stack_bp.saturating_mul(u32::from(initial_dr_stacks));
            }
            EnemyPassiveKind::NikadorBoss { dr_bp, .. } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                let max_layers = state.effective_war_armor_max();
                state.war_armor_layers = max_layers;
                state.damage_reduction_bp = dr_bp;
                state.war_armor_broken_this_attack = false;
                state.nikador_titan_body_layers = 0;
                state.nikador_glory_clear_pending = false;
                state.nikador_titan_imprison_this_action = false;
                state.enhanced_damage_bonus_bp = 0;
                self.clear_all_nikador_glory();
            }
            EnemyPassiveKind::PolluxBoss { init_dr_bp, .. } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                state.ai_flag = 0;
                state.pollux_blood_pool_bp = 0;
                state.pollux_fragrance_active = false;
                state.pollux_delay_immune = false;
                state.toughness_locked = false;
                state.speed_ratio_bonus_bp = 0;
                state.damage_reduction_bp = init_dr_bp;
                state.pollux_part_strong_turns = 0;
                let arms: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(target)
                    })
                    .collect();
                for arm in arms {
                    self.units[arm].enemy_state.damage_reduction_bp = init_dr_bp;
                    self.units[arm].enemy_state.pollux_arm_empowered_turns = 0;
                }
            }
            _ => {}
        }
    }

    fn cleanup_aventurine_gamble_artifacts(&mut self, aventurine: usize) {
        let dice: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(aventurine)
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(other) if other.passive == EnemyPassiveKind::AventurineDice
                    )
            })
            .collect();
        for die in dice {
            self.units[die].hp = 0;
            self.units[die].departed = true;
        }
        let no_gamblers = std::mem::take(
            &mut self.units[aventurine]
                .enemy_state
                .aventurine_no_gambling_allies,
        );
        for ally in no_gamblers {
            self.remove_debuff(aventurine, ally, DebuffKind::StrongReverberation);
        }
        let state = &mut self.units[aventurine].enemy_state;
        let was_active = state.aventurine_gamble_active;
        state.aventurine_gamble_active = false;
        state.aventurine_gamble_phase2 = false;
        state.action_suspended = false;
        state.aventurine_boss_score = 0;
        state.aventurine_gamble_scores.clear();
        state.aventurine_gamble_losers.clear();
        if was_active && self.units[aventurine].hp > 0 {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(aventurine),
                Some(aventurine),
            );
        }
    }

    fn resolve_aventurine_gamble(&mut self, aventurine: usize) {
        let spec = match &self.plan.units[aventurine].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AventurineBoss {
                    win_dmg_up_bp,
                    win_turns,
                    lose_vuln_bp,
                    lose_turns,
                    skill06_multiplier_bp,
                    skill06_sp_milli,
                    skill06_imprison_chance_bp,
                    skill06_imprison_delay_bp,
                } => Some((
                    win_dmg_up_bp,
                    win_turns,
                    lose_vuln_bp,
                    lose_turns,
                    skill06_multiplier_bp,
                    skill06_sp_milli,
                    skill06_imprison_chance_bp,
                    skill06_imprison_delay_bp,
                )),
                _ => None,
            },
            _ => None,
        };
        let Some((
            win_dmg_up_bp,
            win_turns,
            lose_vuln_bp,
            lose_turns,
            skill06_multiplier_bp,
            skill06_sp_milli,
            skill06_imprison_chance_bp,
            skill06_imprison_delay_bp,
        )) = spec
        else {
            return;
        };
        let is_phase2 = self.units[aventurine].enemy_state.aventurine_gamble_phase2;
        let boss_score = self.units[aventurine].enemy_state.aventurine_boss_score;
        let scores =
            std::mem::take(&mut self.units[aventurine].enemy_state.aventurine_gamble_scores);
        self.cleanup_aventurine_gamble_artifacts(aventurine);

        let mut losers = Vec::new();
        for (ally, score) in scores {
            if self.units[ally].hp == 0 {
                continue;
            }
            if score > boss_score {
                // Win: activate Ultimate (fill Energy to 100%) + 【鸿运当头】 (+50% DMG dealt, 2t).
                let cap = self.plan.units[ally].kit.max_energy_milli();
                if cap > 0 {
                    self.set_energy(aventurine, ally, cap);
                }
                let expires = self.units[ally].normal_turns.saturating_add(win_turns);
                let ally_state = &mut self.units[ally].enemy_state;
                ally_state.temp_damage_stacks = 1;
                ally_state.temp_damage_per_stack_bp = win_dmg_up_bp;
                ally_state.temp_damage_expires_after_turn = expires;
            } else if score < boss_score {
                // Lose: 【时运不济】 (+20% DMG taken, 2t) + punishment attack.
                self.apply_debuff(
                    aventurine,
                    ally,
                    DebuffKind::Vulnerability,
                    lose_vuln_bp,
                    lose_turns,
                );
                losers.push(ally);
            }
        }
        if is_phase2 {
            self.units[aventurine].enemy_state.aventurine_gamble_losers = losers;
        } else {
            // Phase 1: immediate insert Skill06 败者退席 against the losing ally.
            for loser in losers {
                if self.can_enemy_target(loser) && self.units[aventurine].hp > 0 {
                    self.resolve_official_enemy_single_hit(
                        aventurine,
                        loser,
                        Element::Imaginary,
                        skill06_multiplier_bp,
                        skill06_sp_milli,
                        Some(EnemyOnHit::Imprisonment {
                            base_chance_bp: skill06_imprison_chance_bp,
                            delay_bp: skill06_imprison_delay_bp,
                            slow_bp: 1_000,
                        }),
                    );
                }
            }
        }
    }

    pub(super) fn is_ally_in_morbid_dream(&self, ally: usize) -> bool {
        self.units[ally].departed
            && self.enemies().any(|enemy| {
                self.units[enemy].hp > 0
                    && self.units[enemy].enemy_state.death_tomb_captive == Some(ally)
            })
    }

    pub(super) fn on_death_meme_ally_action(&mut self, ally: usize, action: Action) {
        if !matches!(
            action,
            Action::Basic
                | Action::Skill
                | Action::EnhancedSkill
                | Action::Ultimate
                | Action::EnhancedUltimate
        ) {
            return;
        }
        let bosses: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit)
                            if matches!(kit.passive, EnemyPassiveKind::DeathMemeBoss { .. })
                    )
            })
            .collect();
        for boss in bosses {
            let threshold = match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::DeathMemeBoss {
                        sunset_threshold, ..
                    } => sunset_threshold,
                    _ => continue,
                },
                _ => continue,
            };
            if self.units[boss].enemy_state.death_sunset_active {
                self.units[boss].enemy_state.death_sunset_stacks = self.units[boss]
                    .enemy_state
                    .death_sunset_stacks
                    .saturating_add(1);
                if self.units[boss].enemy_state.death_sunset_stacks >= threshold {
                    self.units[boss].enemy_state.death_sunset_active = false;
                    self.units[boss].enemy_state.death_sunset_stacks = 0;
                    self.inflict_morbid_dream(boss, ally);
                }
            } else if self.units[boss].enemy_state.death_nightfall_active
                && self.can_enemy_target(ally)
            {
                let locked = &mut self.units[boss].enemy_state.death_nightfall_locked;
                if !locked.contains(&Some(ally)) {
                    if locked[0].is_none() {
                        locked[0] = Some(ally);
                    } else if locked[1].is_none() {
                        locked[1] = Some(ally);
                    }
                }
            }
        }
    }

    pub(super) fn inflict_morbid_dream(&mut self, boss: usize, victim: usize) {
        if victim >= self.plan.ally_count || !self.can_enemy_target(victim) {
            return;
        }
        let max_pips = 5_u8;
        self.units[victim].departed = true;
        self.emit(
            EventKind::StatusApplied(StatusKind::TargetLock),
            Some(boss),
            Some(victim),
        );
        let owner_root = self.units[boss].enemy_state.summon_owner.unwrap_or(boss);
        let owner_prefix = format!("{}:summon:", self.plan.units[owner_root].id);
        let tomb_slot = self.enemies().find(|&unit| {
            unit != boss
                && self.units[unit].enemy_state.dormant_summon
                && self.units[unit].hp == 0
                && self.plan.units[unit].id.starts_with(&owner_prefix)
                && self.is_official_enemy_id(unit, "3012030")
        });
        if let Some(tomb) = tomb_slot {
            self.activate_dormant_summon(boss, tomb, false, None);
            let state = &mut self.units[tomb].enemy_state;
            state.death_tomb_captive = Some(victim);
            state.death_tomb_pips = max_pips;
            state.death_tomb_attack_index_hit = 0;
        }
    }

    fn release_death_tomb_captive(&mut self, tomb: usize) {
        let Some(victim) = self.units[tomb].enemy_state.death_tomb_captive.take() else {
            return;
        };
        if victim >= self.plan.ally_count || self.units[victim].hp == 0 {
            return;
        }
        let (hp_ratio_bp, energy_milli) = match &self.plan.units[tomb].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::DeathTomb {
                    rescue_hp_ratio_bp,
                    rescue_energy_milli,
                    ..
                } => (rescue_hp_ratio_bp, rescue_energy_milli),
                _ => (5_000, 300_000),
            },
            _ => (5_000, 300_000),
        };
        self.units[victim].departed = false;
        self.emit(
            EventKind::StatusExpired(StatusKind::TargetLock),
            Some(tomb),
            Some(victim),
        );
        let heal = percentage_of(self.effective_max_hp(victim), hp_ratio_bp);
        if heal > 0 {
            self.restore_hp_unmodified(tomb, victim, heal);
        }
        if energy_milli > 0 {
            self.gain_energy(tomb, victim, energy_milli);
        }
    }

    fn active_sam_heal_reduction_bp(&self) -> u32 {
        self.enemies()
            .filter_map(|unit| {
                if self.units[unit].hp == 0 || !self.units[unit].enemy_state.enhanced_state {
                    return None;
                }
                match &self.plan.units[unit].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::SamSecondaryCombustion {
                            heal_reduction_bp, ..
                        } => Some(heal_reduction_bp),
                        _ => None,
                    },
                    _ => None,
                }
            })
            .max()
            .unwrap_or(0)
    }

    fn active_sam_burning_sp_bonus_fire_bp(&self) -> u32 {
        self.enemies()
            .filter_map(|unit| {
                if self.units[unit].hp == 0 || !self.units[unit].enemy_state.enhanced_state {
                    return None;
                }
                match &self.plan.units[unit].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::SamSecondaryCombustion {
                            burning_sp_bonus_fire_bp,
                            ..
                        } => Some(burning_sp_bonus_fire_bp),
                        _ => None,
                    },
                    _ => None,
                }
            })
            .max()
            .unwrap_or(0)
    }

    pub(super) fn apply_sam_burning_sp_hp_cost(&mut self, ally: usize, spent_sp: u8) {
        if spent_sp == 0 || self.units[ally].hp == 0 {
            return;
        }
        let sam_entry = self.enemies().find_map(|unit| {
            if self.units[unit].hp == 0 || !self.units[unit].enemy_state.enhanced_state {
                return None;
            }
            match &self.plan.units[unit].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::SamSecondaryCombustion {
                        burning_sp_hp_floor_bp,
                        burning_sp_hp_cost_atk_bp,
                        ..
                    } => Some((unit, burning_sp_hp_floor_bp, burning_sp_hp_cost_atk_bp)),
                    _ => None,
                },
                _ => None,
            }
        });
        let Some((sam, floor_bp, cost_atk_bp)) = sam_entry else {
            return;
        };
        let sam_atk = self.effective_attack(sam);
        let cost = percentage_of(sam_atk, cost_atk_bp).saturating_mul(u32::from(spent_sp));
        if cost == 0 {
            return;
        }
        let max_hp = self.effective_max_hp(ally).max(1);
        let floor_hp = percentage_of(max_hp, floor_bp).max(1);
        self.spend_ally_hp(sam, ally, cost, floor_hp);
    }

    pub(super) fn apply_sam_self_hp_cost(&mut self, sam: usize, self_hp_cost_bp: u32) {
        if self.units[sam].hp <= 1 || self_hp_cost_bp == 0 {
            return;
        }
        let cost = percentage_of(self.effective_max_hp(sam), self_hp_cost_bp);
        let before = self.units[sam].hp;
        let loss = cost.min(before - 1);
        if loss > 0 {
            self.units[sam].hp = before - loss;
            self.emit(EventKind::HpSpent { amount: loss }, Some(sam), Some(sam));
        }
    }

    fn exit_sam_secondary_combustion(
        &mut self,
        sam: usize,
        trigger: usize,
        apply_exit_toughness: bool,
    ) {
        let (exit_toughness_damage, exit_vuln_bp) = match &self.plan.units[sam].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SamSecondaryCombustion {
                    exit_toughness_damage,
                    exit_vuln_bp,
                    ..
                } => (exit_toughness_damage, exit_vuln_bp),
                _ => return,
            },
            _ => return,
        };
        {
            let state = &mut self.units[sam].enemy_state;
            state.enhanced_state = false;
            state.extra_action_enabled = false;
            state.speed_ratio_bonus_bp = 0;
            state.enhanced_damage_bonus_bp = 0;
            state.sam_molten_energy = 0;
            state.sam_exit_vuln_bp = exit_vuln_bp;
            state.ai_flag = 1;
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(trigger),
            Some(sam),
        );
        if exit_vuln_bp > 0 {
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(sam),
                Some(sam),
            );
        }
        let sp_cap = self.skill_point_cap();
        self.restore_skill_points(sam, sp_cap);
        if apply_exit_toughness && self.units[sam].toughness > 0 && exit_toughness_damage > 0 {
            self.fixed_attack_toughness(
                (trigger, trigger),
                sam,
                Element::Fire,
                Action::Skill,
                exit_toughness_damage.saturating_mul(100),
            );
        }
        self.units[sam].enemy_state.toughness_locked = true;
    }

    pub(super) fn unit_has_shock(&self, target: usize) -> bool {
        self.has_elemental_dot(target, Element::Thunder)
    }

    pub(super) fn process_ally_dominated_turn_start(&mut self, actor: usize) -> bool {
        let Some((_source, damage_ratio_bp)) = self.dominated_info(actor) else {
            return false;
        };
        let teammates: Vec<_> = self
            .party_units()
            .filter(|&unit| unit != actor && self.units[unit].hp > 0)
            .collect();
        if !teammates.is_empty() {
            let idx = self.rng.below(teammates.len() as u64) as usize;
            let victim = teammates[idx];
            self.resolve_official_enemy_single_hit(
                actor,
                victim,
                Element::Physical,
                damage_ratio_bp,
                0,
                None,
            );
            if self.units[victim].hp > 0 && self.unit_has_shock(victim) {
                self.trigger_kafka_pursuit_on_target(victim, None);
            }
        }
        true
    }

    fn trigger_kafka_pursuit_on_target(&mut self, target: usize, exclude_enemy: Option<usize>) {
        if self.units[target].hp == 0 || !self.unit_has_shock(target) {
            return;
        }
        let kafkas: Vec<(usize, u32, u32)> = self
            .enemies()
            .filter_map(|enemy| {
                if Some(enemy) == exclude_enemy
                    || self.units[enemy].hp == 0
                    || self.units[enemy].toughness == 0
                    || self.is_crowd_controlled(enemy)
                    || self.units[enemy].enemy_state.kafka_pursuit_charges == 0
                {
                    return None;
                }
                let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit else {
                    return None;
                };
                match kit.passive {
                    EnemyPassiveKind::KafkaPursuit {
                        multiplier_bp,
                        sp_hit_milli,
                        ..
                    } => Some((enemy, multiplier_bp, sp_hit_milli)),
                    EnemyPassiveKind::AsKafkaDominator {
                        pursuit_multiplier_bp,
                        pursuit_sp_hit_milli,
                        ..
                    } => Some((enemy, pursuit_multiplier_bp, pursuit_sp_hit_milli)),
                    _ => None,
                }
            })
            .collect();
        for (kafka, multiplier_bp, sp_hit_milli) in kafkas {
            if self.units[target].hp == 0 || self.units[kafka].hp == 0 {
                break;
            }
            self.units[kafka].enemy_state.kafka_pursuit_charges = self.units[kafka]
                .enemy_state
                .kafka_pursuit_charges
                .saturating_sub(1);
            self.resolve_official_enemy_ratio_split_single(
                kafka,
                target,
                Element::Thunder,
                &[1_500, 1_500, 1_500, 1_500, 1_500, 2_500],
                multiplier_bp,
                sp_hit_milli,
                None,
            );
            if self.units[target].hp > 0 && self.unit_has_shock(target) {
                self.detonate_dots(kafka, target, Element::Thunder, 10_000, Action::Skill);
            }
        }
    }

    pub(super) fn summon_specific_enemy(
        &mut self,
        actor: usize,
        enemy_id: &str,
        delay_ratio_bp: Option<u32>,
    ) {
        let living_enemies = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .count();
        if living_enemies >= 5 {
            return;
        }
        let owner_root = self.units[actor].enemy_state.summon_owner.unwrap_or(actor);
        let owner_prefix = format!("{}:summon:", self.plan.units[owner_root].id);
        let slot = self.enemies().find(|&unit| {
            unit != actor
                && self.units[unit].hp == 0
                && self.units[unit].enemy_state.dormant_summon
                && self.plan.units[unit].id.starts_with(&owner_prefix)
                && matches!(
                    &self.plan.units[unit].kit,
                    Kit::OfficialEnemy(other) if other.enemy_id == enemy_id
                )
        });
        if let Some(slot) = slot {
            self.activate_dormant_summon(actor, slot, false, delay_ratio_bp);
        }
    }

    fn trigger_true_sting_pheromone(&mut self) {
        // 8024011 PassiveSkill01 传衍信息素: at most 1 Pheromone aura active across the field.
        let bonus_bp = self.enemies().find_map(|enemy| {
            if self.units[enemy].hp == 0 {
                return None;
            }
            match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::TrueStingSwarm {
                        pheromone_dmg_per_stack_bp,
                        ..
                    } => Some(pheromone_dmg_per_stack_bp),
                    _ => None,
                },
                _ => None,
            }
        });
        let Some(bonus_bp) = bonus_bp else {
            return;
        };
        let swarm_units: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(other)
                            if matches!(
                                other.enemy_id.as_str(),
                                "8024011" | "8022010" | "8022020" | "8022030"
                            )
                    )
            })
            .collect();
        for unit in swarm_units {
            self.units[unit].enemy_state.enhanced_damage_bonus_bp = self.units[unit]
                .enemy_state
                .enhanced_damage_bonus_bp
                .saturating_add(bonus_bp);
        }
    }

    pub(super) fn init_sunday_choir_wave(&mut self, boss: usize) {
        for _ in 0..4 {
            self.summon_specific_enemy(boss, "3022010", None);
        }
    }

    pub(super) fn init_anti_creator_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "4035020", None);
        if let Some(phantom) = self.enemies().find(|&unit| {
            self.units[unit].hp > 0
                && self.units[unit].enemy_state.summon_owner == Some(boss)
                && self.is_official_enemy_id(unit, "4035020")
        }) {
            let state = &mut self.units[phantom].enemy_state;
            state.irontomb_linked_to_core = true;
            state.action_suspended = true;
        }
        self.summon_specific_enemy(boss, "4032060", None);
        self.summon_specific_enemy(boss, "4032070", None);
        self.anti_creator_refresh_damage_reduction(boss);
    }

    pub(super) fn init_irontomb_standalone_wave(&mut self, boss: usize) {
        self.units[boss].enemy_state.irontomb_linked_to_core = false;
        self.units[boss].enemy_state.irontomb_chaos_tier = 1;
        self.irontomb_apply_black_blood_tier(boss, 1);
    }

    pub(super) fn anti_creator_is_part_active(&self, boss: usize, part_id: &str) -> bool {
        self.enemies().any(|unit| {
            self.units[unit].hp > 0
                && self.units[unit].enemy_state.summon_owner == Some(boss)
                && self.is_official_enemy_id(unit, part_id)
                && !self.units[unit].enemy_state.anti_creator_part_broken
        })
    }

    fn anti_creator_refresh_damage_reduction(&mut self, boss: usize) {
        let (dr_none, dr_one) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AntiCreatorCore {
                    dr_none_broken_bp,
                    dr_one_broken_bp,
                    ..
                } => (dr_none_broken_bp, dr_one_broken_bp),
                _ => return,
            },
            _ => return,
        };
        let parts: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && (self.is_official_enemy_id(unit, "4032060")
                        || self.is_official_enemy_id(unit, "4032070"))
            })
            .collect();
        let broken_count = parts
            .iter()
            .filter(|&&unit| self.units[unit].enemy_state.anti_creator_part_broken)
            .count();
        let dr_bp = match broken_count {
            0 => dr_none,
            1 => dr_one,
            _ => 0,
        };
        self.units[boss].enemy_state.damage_reduction_bp = dr_bp;
        for part in parts {
            self.units[part].enemy_state.damage_reduction_bp = dr_bp;
        }
    }

    pub(super) fn anti_creator_restore_all_parts(&mut self, boss: usize) {
        let parts: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && (self.is_official_enemy_id(unit, "4032060")
                        || self.is_official_enemy_id(unit, "4032070"))
            })
            .collect();
        for part in parts {
            self.units[part].enemy_state.anti_creator_part_broken = false;
            self.units[part].enemy_state.action_suspended = false;
            let full_hp = self.effective_max_hp(part).max(1);
            self.restore_hp_unmodified(boss, part, full_hp);
        }
        self.anti_creator_refresh_damage_reduction(boss);
    }

    fn anti_creator_on_phase_transition(&mut self, boss: usize, new_phase: u8) {
        let parts: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && (self.is_official_enemy_id(unit, "4032060")
                        || self.is_official_enemy_id(unit, "4032070"))
            })
            .collect();
        for part in parts {
            let state = &mut self.units[part].enemy_state;
            state.boss_phase = new_phase;
            state.ai_flag = 1;
            state.anti_creator_part_broken = false;
            state.anti_creator_part00_charge = false;
            state.anti_creator_part01_charge = false;
            state.action_suspended = false;
            let full_hp = self.effective_max_hp(part).max(1);
            self.restore_hp_unmodified(boss, part, full_hp);
        }
        self.anti_creator_refresh_damage_reduction(boss);
    }

    fn anti_creator_transfer_part_damage(
        &mut self,
        actor: usize,
        boss: usize,
        kind: DamageKind,
        amount: u32,
        critical: bool,
    ) {
        if amount == 0 || self.units[boss].hp == 0 {
            return;
        }
        let loss = self.units[boss].hp.min(amount);
        self.units[boss].hp -= loss;
        self.enemy_hp_lost += loss;
        self.emit(
            EventKind::Damage {
                kind,
                amount,
                hp_loss: loss,
                absorbed: 0,
                critical,
            },
            Some(actor),
            Some(boss),
        );
        if self.units[boss].hp == 0 && !self.try_boss_phase_transition(boss) {
            self.confirm_defeat(actor, boss);
        }
    }

    fn try_anti_creator_part_break(&mut self, actor: usize, target: usize) -> bool {
        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => return false,
        };
        let (is_logos, ally_advance_bp, ally_energy_ratio_bp) = match passive {
            EnemyPassiveKind::AntiCreatorPartMythos { ally_advance_bp } => {
                (false, ally_advance_bp, 0)
            }
            EnemyPassiveKind::AntiCreatorPartLogos {
                ally_energy_ratio_bp,
            } => (true, 0, ally_energy_ratio_bp),
            _ => return false,
        };
        // 无生不灭: part cannot be defeated; clamp HP to 1 and enter 重创.
        self.units[target].hp = 1;
        if self.units[target].enemy_state.anti_creator_part_broken {
            return true;
        }
        let owner = self.units[target].enemy_state.summon_owner;
        let phase = owner
            .map(|boss| self.units[boss].enemy_state.boss_phase)
            .unwrap_or(self.units[target].enemy_state.boss_phase);
        {
            let state = &mut self.units[target].enemy_state;
            state.anti_creator_part_broken = true;
            state.anti_creator_part00_charge = false;
            state.anti_creator_part01_charge = false;
            if phase <= 1 {
                state.action_suspended = true;
            }
        }
        if let Some(boss) = owner
            && self.units[boss].hp > 0
        {
            if is_logos {
                self.units[boss].enemy_state.anti_creator_part01_charge = false;
            } else {
                self.units[boss].enemy_state.anti_creator_part00_charge = false;
            }
            self.anti_creator_refresh_damage_reduction(boss);
            // If both parts are now in 重创 while Anti-Creator is charging Skill07, interrupt it.
            if self.units[boss].enemy_state.anti_creator_skill07_charging
                && !self.anti_creator_is_part_active(boss, "4032060")
                && !self.anti_creator_is_part_active(boss, "4032070")
            {
                self.units[boss].enemy_state.anti_creator_skill07_charging = false;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(boss),
                );
            }
        }
        // Clear 行动锁定 from all living allies and grant Mythos advance / Logos energy.
        let allies: Vec<usize> = self
            .party_units()
            .filter(|&u| self.units[u].hp > 0)
            .collect();
        for ally in allies {
            if self.units[ally].anti_creator_time_lock_value > 0 {
                self.units[ally].anti_creator_time_lock_value = 0;
                self.units[ally].anti_creator_time_lock_advance_step = 0;
            }
            if ally_advance_bp > 0 {
                self.advance(ally, ally_advance_bp);
            }
            if ally_energy_ratio_bp > 0 {
                let cap = self.plan.units[ally].kit.max_energy_milli();
                if cap > 0 {
                    let gain = percentage_of(cap, ally_energy_ratio_bp);
                    self.restore_energy_flat(target, ally, gain);
                }
            }
        }
        true
    }

    pub(super) fn anti_creator_apply_time_lock(
        &mut self,
        source: usize,
        target: usize,
        unlock_value: u8,
        advance_step: u8,
    ) {
        if !self.is_party_unit(target) || self.units[target].hp == 0 || unlock_value == 0 {
            return;
        }
        self.units[target].anti_creator_time_lock_value = unlock_value;
        self.units[target].anti_creator_time_lock_advance_step = advance_step.max(1);
        self.emit(
            EventKind::StatusApplied(StatusKind::Slow),
            Some(source),
            Some(target),
        );
    }

    fn anti_creator_reduce_time_lock(&mut self, source: usize, target: usize, amount: u8) {
        let current = self.units[target].anti_creator_time_lock_value;
        if current == 0 || amount == 0 {
            return;
        }
        let next = current.saturating_sub(amount);
        self.units[target].anti_creator_time_lock_value = next;
        if next == 0 {
            self.units[target].anti_creator_time_lock_advance_step = 0;
            self.emit(
                EventKind::StatusExpired(StatusKind::Slow),
                Some(source),
                Some(target),
            );
        }
    }

    pub(super) fn anti_creator_drain_ally_energy(
        &mut self,
        source: usize,
        target: usize,
        ratio_bp: u32,
    ) {
        let cap = self.plan.units[target].kit.max_energy_milli();
        if cap == 0 || ratio_bp == 0 {
            return;
        }
        let drain = percentage_of(cap, ratio_bp);
        let after = self.units[target].energy_milli.saturating_sub(drain);
        self.set_energy(source, target, after);
    }

    pub(super) fn anti_creator_add_hate(&mut self, boss: usize, raw_delta_bp: u32) {
        if self.units[boss].hp == 0 || raw_delta_bp == 0 {
            return;
        }
        let living_allies = self
            .party_units()
            .filter(|&unit| self.units[unit].hp > 0)
            .count()
            .min(4) as u32;
        if living_allies == 0 {
            return;
        }
        let scaled_delta = raw_delta_bp.saturating_mul(living_allies) / 4;
        if scaled_delta == 0 {
            return;
        }
        let next = self.units[boss]
            .enemy_state
            .anti_creator_hate_bp
            .saturating_add(scaled_delta)
            .min(10_000);
        self.units[boss].enemy_state.anti_creator_hate_bp = next;
        self.anti_creator_sync_black_blood_from_hate(boss);
        if next >= 10_000 && self.outcome == crate::Outcome::Ongoing {
            // 403501011 Skill09 万有成灰，陪葬新生: immediate Defeat when Hate reaches 100%.
            self.end(crate::Outcome::Defeat);
        }
    }

    fn anti_creator_reduce_hate(&mut self, boss: usize, reduce_bp: u32) {
        let before = self.units[boss].enemy_state.anti_creator_hate_bp;
        let next = before.saturating_sub(reduce_bp);
        self.units[boss].enemy_state.anti_creator_hate_bp = next;
        if next != before {
            self.anti_creator_sync_black_blood_from_hate(boss);
        }
    }

    fn anti_creator_sync_black_blood_from_hate(&mut self, boss: usize) {
        let thresholds = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AntiCreatorCore {
                    hate_tier_thresholds_bp,
                    ..
                } => hate_tier_thresholds_bp,
                _ => return,
            },
            _ => return,
        };
        let hate = self.units[boss].enemy_state.anti_creator_hate_bp;
        let (hp_cap_reduction_bp, sp_cap_reduction) = if hate == 0 {
            (0, 0)
        } else if hate < thresholds[1] {
            (thresholds[0], 1)
        } else if hate < thresholds[2] {
            (thresholds[1], 2)
        } else if hate < thresholds[3] {
            (thresholds[2], 3)
        } else {
            (thresholds[3], 4)
        };
        let source = self
            .enemies()
            .find(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && self.is_official_enemy_id(unit, "4035020")
            })
            .unwrap_or(boss);
        self.irontomb_apply_black_blood_values(source, hp_cap_reduction_bp, sp_cap_reduction);
    }

    pub(super) fn irontomb_apply_black_blood_tier(&mut self, source: usize, tier: u8) {
        let (hp_cap_reduction_bp, sp_cap_reduction) = match tier {
            0 => (0, 0),
            1 => (1_000, 1),
            2 => (3_500, 2),
            3 => (6_000, 3),
            _ => (8_500, 4),
        };
        self.irontomb_apply_black_blood_values(source, hp_cap_reduction_bp, sp_cap_reduction);
    }

    fn irontomb_apply_black_blood_values(
        &mut self,
        source: usize,
        hp_cap_reduction_bp: u32,
        sp_cap_reduction: u8,
    ) {
        self.anti_creator_black_blood_sp_cap_reduction = sp_cap_reduction;
        let cap = self.skill_point_cap();
        if self.skill_points > cap {
            self.set_skill_points(source, cap);
        }
        let allies: Vec<usize> = self
            .party_units()
            .filter(|&u| self.units[u].hp > 0)
            .collect();
        for ally in allies {
            self.units[ally].anti_creator_black_blood_hp_cap_reduction_bp = hp_cap_reduction_bp;
        }
    }

    fn anti_creator_clear_all_party_effects(&mut self, source: usize) {
        self.anti_creator_black_blood_sp_cap_reduction = 0;
        let allies: Vec<usize> = self.party_units().collect();
        for ally in allies {
            self.units[ally].anti_creator_black_blood_hp_cap_reduction_bp = 0;
            if self.units[ally].anti_creator_time_lock_value > 0 {
                self.units[ally].anti_creator_time_lock_value = 0;
                self.units[ally].anti_creator_time_lock_advance_step = 0;
                self.emit(
                    EventKind::StatusExpired(StatusKind::Slow),
                    Some(source),
                    Some(ally),
                );
            }
        }
    }

    pub(super) fn on_nikador_ally_action(&mut self, actor: usize, action: Action) {
        if !matches!(action, Action::Skill | Action::Ultimate) {
            return;
        }
        let owner = self.memosprite_owner(actor).unwrap_or(actor);
        if self.units[owner].nikador_glory_stacks == 0 {
            return;
        }
        let max_stacks = self
            .enemies()
            .filter_map(|unit| {
                if self.units[unit].hp == 0 {
                    return None;
                }
                match &self.plan.units[unit].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::NikadorBoss {
                            glory_max_stacks, ..
                        } => Some(glory_max_stacks),
                        _ => None,
                    },
                    _ => None,
                }
            })
            .max()
            .unwrap_or(0);
        if max_stacks > 0 && self.units[owner].nikador_glory_stacks < max_stacks {
            self.units[owner].nikador_glory_stacks += 1;
        }
    }

    fn clear_all_nikador_glory(&mut self) {
        for ally in self.party_units().collect::<Vec<_>>() {
            self.units[ally].nikador_glory_stacks = 0;
        }
    }

    pub(super) fn init_pollux_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "4012070", None);
        self.summon_specific_enemy(boss, "4012071", None);
    }

    fn on_pollux_ally_hp_loss(&mut self, hp_loss: u32) {
        if hp_loss == 0 {
            return;
        }
        let team_max_hp: u64 = self
            .party_units()
            .map(|unit| u64::from(self.effective_max_hp(unit)))
            .sum();
        if team_max_hp == 0 {
            return;
        }
        let polluxes: Vec<(usize, u32)> = self
            .enemies()
            .filter_map(|unit| {
                if self.units[unit].hp == 0 || self.units[unit].enemy_state.pollux_fragrance_active
                {
                    return None;
                }
                match &self.plan.units[unit].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::PolluxBoss {
                            pool_fill_team_hp_bp,
                            ..
                        } => Some((unit, pool_fill_team_hp_bp)),
                        _ => None,
                    },
                    _ => None,
                }
            })
            .collect();
        for (boss, fill_bp) in polluxes {
            let threshold_hp = (team_max_hp.saturating_mul(u64::from(fill_bp)) / 10_000).max(1);
            let gain_bp = u32::try_from(
                u64::from(hp_loss)
                    .saturating_mul(10_000)
                    .div_ceil(threshold_hp),
            )
            .unwrap_or(10_000);
            let prev = self.units[boss].enemy_state.pollux_blood_pool_bp;
            let next = prev.saturating_add(gain_bp).min(10_000);
            self.units[boss].enemy_state.pollux_blood_pool_bp = next;
            if prev < 10_000 && next >= 10_000 {
                self.units[boss].enemy_state.ai_flag = 100;
                self.advance(boss, 10_000);
            }
        }
    }

    fn on_pollux_fragrance_hit(&mut self, boss: usize, attacker: usize) {
        if self.units[boss].hp == 0 || !self.units[boss].enemy_state.pollux_fragrance_active {
            return;
        }
        let hits_to_end = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::PolluxBoss {
                    fragrance_hits_to_end,
                    ..
                } => u32::from(fragrance_hits_to_end.max(1)),
                _ => return,
            },
            _ => return,
        };
        let step_bp = (10_000 / hits_to_end).max(1);
        let remaining = self.units[boss]
            .enemy_state
            .pollux_blood_pool_bp
            .saturating_sub(step_bp);
        self.units[boss].enemy_state.pollux_blood_pool_bp = remaining;
        // Each attack during 【死亡的芬芳】 restores 10% Max HP to all living allies.
        let allies: Vec<_> = self
            .party_units()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for ally in allies {
            let heal = percentage_of(self.effective_max_hp(ally), 1_000);
            if heal > 0 {
                self.heal_unit(boss, ally, heal);
            }
        }
        if remaining == 0 {
            self.exit_pollux_fragrance(boss, attacker);
        }
    }

    fn exit_pollux_fragrance(&mut self, boss: usize, source: usize) {
        let (init_dr_bp, exit_heal_bp, exit_self_dmg_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::PolluxBoss {
                    init_dr_bp,
                    exit_heal_bp,
                    exit_self_dmg_bp,
                    ..
                } => (init_dr_bp, exit_heal_bp, exit_self_dmg_bp),
                _ => return,
            },
            _ => return,
        };
        {
            let state = &mut self.units[boss].enemy_state;
            state.pollux_fragrance_active = false;
            state.pollux_blood_pool_bp = 0;
            state.damage_reduction_bp = init_dr_bp;
            state.speed_ratio_bonus_bp = 0;
            state.toughness_locked = false;
            state.pollux_delay_immune = false;
            state.ai_flag = 0;
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(source),
            Some(boss),
        );
        let arms: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0 && self.units[unit].enemy_state.summon_owner == Some(boss)
            })
            .collect();
        for arm in arms {
            self.units[arm].enemy_state.damage_reduction_bp = init_dr_bp;
        }
        let allies: Vec<_> = self
            .party_units()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for ally in allies {
            let heal = percentage_of(self.effective_max_hp(ally), exit_heal_bp);
            if heal > 0 {
                self.heal_unit(boss, ally, heal);
            }
        }
        if exit_self_dmg_bp > 0 && self.units[boss].hp > 0 {
            let dmg = percentage_of(self.effective_max_hp(boss), exit_self_dmg_bp);
            if dmg > 0 {
                self.true_damage(source, boss, Action::Basic, dmg, Vec::new());
            }
        }
    }

    pub(super) fn tick_pollux_thirst_blood(&mut self, actor: usize) {
        if !self.is_party_unit(actor)
            || !self.units[actor].pollux_thirst_blood
            || self.units[actor].hp <= 1
        {
            return;
        }
        let pollux = self.enemies().find_map(|unit| {
            if self.units[unit].hp == 0 {
                return None;
            }
            match &self.plan.units[unit].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::PolluxBoss { thirst_dot_bp, .. } => {
                        Some((unit, thirst_dot_bp))
                    }
                    _ => None,
                },
                _ => None,
            }
        });
        let Some((boss, thirst_dot_bp)) = pollux else {
            return;
        };
        let cur_hp = self.units[actor].hp;
        let max_hp = self.effective_max_hp(actor).max(1);
        // Non-lethal DoT scaling with current HP%: max_hp * thirst_dot_bp * (cur_hp / max_hp) = cur_hp * thirst_dot_bp.
        let raw = percentage_of(cur_hp, thirst_dot_bp).max(1);
        let loss = raw.min(cur_hp.saturating_sub(1));
        if loss > 0 {
            let _ = max_hp;
            self.units[actor].hp = cur_hp - loss;
            self.emit(
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    amount: loss,
                    hp_loss: loss,
                    absorbed: 0,
                    critical: false,
                },
                Some(boss),
                Some(actor),
            );
            self.notify_ally_damage(boss, actor, DamageKind::DamageOverTime, loss);
            self.on_pollux_ally_hp_loss(loss);
        }
    }

    pub(super) fn deal_pollux_decay_damage(
        &mut self,
        actor: usize,
        target: usize,
        max_hp_ratio_bp: u32,
        non_lethal: bool,
    ) {
        if self.units[target].hp == 0 {
            return;
        }
        let raw = percentage_of(self.effective_max_hp(target), max_hp_ratio_bp).max(1);
        let cur_hp = self.units[target].hp;
        let min_hp = if non_lethal { 1 } else { 0 };
        let loss = raw.min(cur_hp.saturating_sub(min_hp));
        self.units[target].hp = cur_hp - loss;
        self.emit(
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount: raw,
                hp_loss: loss,
                absorbed: 0,
                critical: false,
            },
            Some(actor),
            Some(target),
        );
        self.notify_ally_damage(actor, target, DamageKind::Direct, loss);
        if self.is_party_unit(target) && loss > 0 {
            self.on_pollux_ally_hp_loss(loss);
        }
        if self.units[target].hp == 0 {
            self.confirm_defeat(actor, target);
        }
    }

    pub(super) fn count_living_sam_stings(&self, boss: usize) -> u8 {
        let count = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "8022012")
            })
            .count();
        u8::try_from(count).unwrap_or(u8::MAX)
    }

    fn grant_sam_death_instinct_from_sting(&mut self, sting: usize) {
        let Some(owner) = self.units[sting].enemy_state.summon_owner else {
            return;
        };
        if self.units[owner].hp == 0 || !self.units[owner].enemy_state.enhanced_state {
            return;
        }
        let (per_hit, threshold) = match &self.plan.units[owner].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SamSwarmBoss {
                    instinct_per_hit,
                    instinct_threshold,
                    ..
                } => (instinct_per_hit, instinct_threshold),
                _ => return,
            },
            _ => return,
        };
        let stacks = self.units[owner]
            .enemy_state
            .aux_counter
            .saturating_add(per_hit);
        self.units[owner].enemy_state.aux_counter = stacks;
        if stacks >= threshold {
            self.units[owner].enemy_state.ai_flag = 7;
            self.advance(owner, 10_000);
        }
    }

    fn check_sam_gene_replication_end(&mut self, boss: usize) {
        if self.units[boss].hp == 0 || !self.units[boss].enemy_state.enhanced_state {
            return;
        }
        if self.count_living_sam_stings(boss) > 0 {
            return;
        }
        let exit_vuln_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SamSwarmBoss { exit_vuln_bp, .. } => exit_vuln_bp,
                _ => return,
            },
            _ => return,
        };
        {
            let state = &mut self.units[boss].enemy_state;
            state.enhanced_state = false;
            state.speed_ratio_bonus_bp = 0;
            state.sam_erosion_pool = 0;
            state.aux_counter = 0;
            state.ai_flag = 1;
            state.sam_break_vuln_active = true;
            state.incoming_vulnerability_bp =
                state.incoming_vulnerability_bp.saturating_add(exit_vuln_bp);
        }
        for ally in self.allies() {
            self.units[ally].sam_predator_break_bp = 0;
            self.units[ally].sam_predator_expires_after_turn = 0;
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(boss),
            Some(boss),
        );
        self.emit(
            EventKind::StatusApplied(StatusKind::Vulnerability),
            Some(boss),
            Some(boss),
        );
    }

    pub(super) fn restore_sunday_echo_toughness(&mut self, boss: usize) {
        let echoes: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "3022010")
            })
            .collect();
        for echo in echoes {
            let max_t = self.plan.units[echo].kit.max_toughness();
            if self.units[echo].toughness < max_t {
                self.set_toughness(boss, echo, max_t);
            }
        }
    }

    fn grant_sunday_team_shield(&mut self, boss: usize, shield_ratio_bp: u32) {
        let living_allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0 && !self.units[unit].departed)
            .collect();
        if living_allies.is_empty() {
            return;
        }
        let total_max_hp: u64 = living_allies
            .iter()
            .map(|&unit| u64::from(self.effective_max_hp(unit)))
            .sum();
        let avg_max_hp =
            u32::try_from(total_max_hp / living_allies.len() as u64).unwrap_or(u32::MAX);
        let shield_add = percentage_of(avg_max_hp, shield_ratio_bp).max(700);
        self.sunday_team_shield = self.sunday_team_shield.saturating_add(shield_add);
        for ally in living_allies {
            self.emit(
                EventKind::StatusApplied(StatusKind::Shield),
                Some(boss),
                Some(ally),
            );
        }
    }

    pub(super) fn trigger_sunday_time_pause_advance(&mut self) {
        let sundays: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].toughness > 0
                    && !self.is_crowd_controlled(unit)
                    && self.units[unit].enemy_state.sunday_time_pause_active
            })
            .collect();
        for sunday in sundays {
            self.advance(sunday, 10_000);
        }
    }

    fn summon_hoolay_wolves(&mut self, actor: usize, wolf_delay_bp: [u32; 2]) {
        for (idx, enemy_id) in ["2032010", "2032020"].into_iter().enumerate() {
            let living_enemies = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .count();
            if living_enemies >= 5 {
                break;
            }
            let slot = self.enemies().find(|&unit| {
                self.units[unit].hp == 0
                    && self.units[unit].enemy_state.dormant_summon
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(other) if other.enemy_id == enemy_id
                    )
            });
            if let Some(slot) = slot {
                self.activate_dormant_summon(actor, slot, false, Some(wolf_delay_bp[idx]));
                if self.enemy_moon_rage_active {
                    let st = &mut self.units[slot].enemy_state;
                    st.moon_rage = true;
                    st.speed_ratio_bonus_bp = 4_000;
                }
            }
        }
    }

    fn on_hoolay_enemy_attack_in_moon_rage(&mut self) {
        let hoolays: Vec<(usize, u8, u32, u32)> = self
            .enemies()
            .filter_map(|enemy| {
                if self.units[enemy].hp == 0 || !self.units[enemy].enemy_state.moon_rage {
                    return None;
                }
                let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit else {
                    return None;
                };
                match kit.passive {
                    EnemyPassiveKind::HoolayWarhead {
                        max_bloodlust,
                        lupine_chase_multiplier_bp,
                        lupine_chase_sp_hit_milli,
                        ..
                    } => Some((
                        enemy,
                        max_bloodlust,
                        lupine_chase_multiplier_bp,
                        lupine_chase_sp_hit_milli,
                    )),
                    _ => None,
                }
            })
            .collect();
        for (hoolay, max_bloodlust, chase_mult_bp, chase_sp_milli) in hoolays {
            if self.units[hoolay].hp == 0 {
                continue;
            }
            let count = self.units[hoolay]
                .enemy_state
                .hoolay_bloodlust
                .saturating_add(1)
                .min(max_bloodlust);
            self.units[hoolay].enemy_state.hoolay_bloodlust = count;
            if count >= max_bloodlust
                && self.units[hoolay].toughness > 0
                && !self.is_crowd_controlled(hoolay)
            {
                self.units[hoolay].enemy_state.hoolay_bloodlust = 0;
                if let Some(target) = self.select_official_enemy_target(hoolay) {
                    self.resolve_official_enemy_single_hit(
                        hoolay,
                        target,
                        Element::Thunder,
                        chase_mult_bp,
                        chase_sp_milli,
                        None,
                    );
                }
            }
        }
    }

    fn on_hoolay_ally_attack_in_moon_rage(&mut self, attacker: usize) {
        if !self.enemy_moon_rage_active {
            return;
        }
        let hoolays: Vec<(usize, u8, u16, u32)> = self
            .enemies()
            .filter_map(|enemy| {
                if self.units[enemy].hp == 0
                    || !self.units[enemy].enemy_state.moon_rage
                    || self.units[enemy].enemy_state.hoolay_bloodlust == 0
                {
                    return None;
                }
                let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit else {
                    return None;
                };
                match kit.passive {
                    EnemyPassiveKind::HoolayWarhead {
                        reset_bloodlust,
                        zero_bloodlust_toughness_damage,
                        zero_bloodlust_delay_bp,
                        ..
                    } => Some((
                        enemy,
                        reset_bloodlust,
                        zero_bloodlust_toughness_damage,
                        zero_bloodlust_delay_bp,
                    )),
                    _ => None,
                }
            })
            .collect();
        for (hoolay, reset_bloodlust, toughness_dmg, delay_bp) in hoolays {
            if self.units[hoolay].hp == 0 {
                continue;
            }
            let next = self.units[hoolay]
                .enemy_state
                .hoolay_bloodlust
                .saturating_sub(1);
            self.units[hoolay].enemy_state.hoolay_bloodlust = next;
            if next == 0 {
                self.units[hoolay].enemy_state.hoolay_bloodlust = reset_bloodlust;
                self.delay_action(attacker, hoolay, delay_bp as u16);
                let current_toughness = self.units[hoolay].toughness;
                if current_toughness > 0 && !self.units[hoolay].enemy_state.toughness_locked {
                    let next_toughness = current_toughness.saturating_sub(toughness_dmg);
                    self.set_toughness(attacker, hoolay, next_toughness);
                    if next_toughness == 0 {
                        self.on_enemy_weakness_broken(attacker, hoolay);
                    }
                }
            }
        }
    }

    #[expect(clippy::too_many_lines)]
    pub(super) fn confirm_defeat(&mut self, actor: usize, target: usize) {
        self.units[target].hp = 0;
        self.emit(EventKind::UnitDefeated, Some(actor), Some(target));
        if let Some(mechanics) = self.mechanics(target) {
            mechanics.on_defeated(self, target);
        }
        let attack_owner = self.memosprite_owner(actor).unwrap_or(actor);
        if self.allies().contains(&attack_owner) {
            self.gain_energy(actor, attack_owner, KILL_ENERGY_MILLI);
            if let Some(mechanics) = self.mechanics(attack_owner) {
                mechanics.after_defeat(self, attack_owner, target);
            }
        }
        if self.allies().contains(&target) {
            self.as_hoolay_on_ally_defeated(target);
        }
        if self.enemies().contains(&target) {
            let pp_transfer = if self.units[target].enemy_state.performance_points > 0
                && !self.units[target].enemy_state.performance_point_transferred
            {
                let stacks = self.units[target].enemy_state.performance_points;
                let per_stack_bp = self.units[target].enemy_state.performance_point_damage_bp;
                self.units[target].enemy_state.performance_points = 0;
                self.units[target].enemy_state.performance_point_damage_bp = 0;
                self.units[target].enemy_state.performance_point_transferred = true;
                Some((stacks, per_stack_bp))
            } else {
                None
            };
            if let Some((stacks, per_stack_bp)) = pp_transfer {
                self.grant_ally_performance_points(target, attack_owner, stacks, per_stack_bp);
            }
            self.clear_edicts_from(target);
            self.clear_terrified_from(target);
            self.clear_elation_control_from(target);
            self.clear_beast_venom_from(target, false);
            self.release_eater_devour(
                target,
                self.allies()
                    .contains(&attack_owner)
                    .then_some(attack_owner),
            );
            self.clear_beacon_effects_if_source(target);
            self.release_svarog_capture(target, false);
            self.release_death_tomb_captive(target);
            if self.is_official_enemy_id(target, "5034010") {
                self.enemy_apoli_mitosis_countdown = None;
                self.enemy_apoli_instability_countdown = None;
                let allies: Vec<_> = self.allies().collect();
                for ally in allies {
                    if self.units[ally].apoli_phantom_turns > 0 {
                        self.units[ally].apoli_phantom_turns = 0;
                        self.units[ally].departed = false;
                    }
                    self.units[ally].apoli_decay_stacks = 0;
                }
            }
            if self.is_official_enemy_id(target, "5032010") {
                self.apoli_on_sprout_defeated(actor, target);
            }
            if self.is_official_enemy_id(target, "8015030") {
                self.enemy_guiji_guest_countdown = None;
                self.enemy_guiji_showtime_countdown = None;
                let allies: Vec<_> = self.allies().collect();
                for ally in allies {
                    self.units[ally].guiji_punchline_bomb_stacks = 0;
                }
            }
            if self.is_official_enemy_id(target, "2004014") {
                self.enemy_as_kafka_reveal_countdown = None;
                let allies: Vec<_> = self.allies().collect();
                for ally in allies {
                    self.units[ally].as_kafka_suggestion = false;
                }
            }
            if self.is_official_enemy_id(target, "2034014") {
                self.as_hoolay_end_solo_duel(target);
            }
            self.as_kafka_on_summon_defeated(actor, target);
            self.as_immortal_on_summon_defeated(actor, target);
            self.as_hoolay_on_non_boss_enemy_defeated(actor, target);
            if self.is_official_enemy_id(target, "8012040")
                && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
                && let EnemyPassiveKind::GuijiComedian {
                    tragedy_vuln_bp,
                    tragedy_turns,
                } = kit.passive
            {
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for ally in allies {
                    self.apply_debuff(
                        target,
                        ally,
                        DebuffKind::Vulnerability,
                        tragedy_vuln_bp,
                        u32::from(tragedy_turns),
                    );
                    self.units[ally].guiji_tragedy_core_turns =
                        self.units[ally].guiji_tragedy_core_turns.max(tragedy_turns);
                }
            }
            if self.is_official_enemy_id(target, "2035012") {
                let parts: Vec<_> = self
                    .enemies()
                    .filter(|&u| {
                        u != target
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.summon_owner == Some(target)
                    })
                    .collect();
                for part in parts {
                    self.units[part].enemy_state.summon_owner = None;
                    self.units[part].hp = 0;
                    self.units[part].departed = true;
                    self.units[part].enemy_state.dormant_summon = true;
                }
                let allies: Vec<_> = self.allies().collect();
                for ally in allies {
                    self.units[ally].as_feixiao_cursed_turns = 0;
                    self.units[ally].as_feixiao_wolf_bloodlust = 0;
                }
            }
            if self.is_official_enemy_id(target, "8015022") {
                let lotuses: Vec<_> = self
                    .enemies()
                    .filter(|&u| {
                        u != target
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.summon_owner == Some(target)
                    })
                    .collect();
                for lotus in lotuses {
                    self.units[lotus].enemy_state.summon_owner = None;
                    self.units[lotus].hp = 0;
                    self.units[lotus].departed = true;
                    self.units[lotus].enemy_state.dormant_summon = true;
                }
            }
            if self.is_official_enemy_id(target, "8012204")
                || self.is_official_enemy_id(target, "8012205")
                || self.is_official_enemy_id(target, "8012214")
            {
                self.as_instigator_on_lotus_defeated(actor, target);
            }
            if self.is_official_enemy_id(target, "3014020") {
                let tombs: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(target)
                            && self.is_official_enemy_id(unit, "3012030")
                    })
                    .collect();
                for tomb in tombs {
                    self.units[tomb].enemy_state.summon_owner = None;
                    self.confirm_defeat(actor, tomb);
                }
            }
            if self.is_official_enemy_id(target, "4035010") {
                let linked: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != target
                            && self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(target)
                            && (self.is_official_enemy_id(unit, "4035020")
                                || self.is_official_enemy_id(unit, "4032060")
                                || self.is_official_enemy_id(unit, "4032070"))
                    })
                    .collect();
                for summon in linked {
                    self.units[summon].enemy_state.summon_owner = None;
                    self.units[summon].enemy_state.irontomb_linked_to_core = false;
                    self.confirm_defeat(actor, summon);
                }
                self.anti_creator_clear_all_party_effects(target);
            }
            if self.is_official_enemy_id(target, "4035020")
                && !self.enemies().any(|u| {
                    u != target
                        && self.units[u].hp > 0
                        && (self.is_official_enemy_id(u, "4035010")
                            || self.is_official_enemy_id(u, "4035020"))
                })
            {
                self.anti_creator_clear_all_party_effects(target);
            }
            if self.is_official_enemy_id(target, "4014010") {
                self.clear_all_nikador_glory();
            }
            if self.is_official_enemy_id(target, "4014030") {
                let arms: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(target)
                            && (self.is_official_enemy_id(unit, "4012070")
                                || self.is_official_enemy_id(unit, "4012071"))
                    })
                    .collect();
                for arm in arms {
                    self.units[arm].enemy_state.summon_owner = None;
                    self.confirm_defeat(actor, arm);
                }
                for ally in self.party_units().collect::<Vec<_>>() {
                    self.units[ally].pollux_thirst_blood = false;
                    self.units[ally].pollux_slumber_active = false;
                }
            }
            if self.is_official_enemy_id(target, "1012040")
                && let Some(owner) = self.units[target].enemy_state.summon_owner
                && self.units[owner].hp > 0
            {
                // Monster_W1_SvarogPart_00_Die: 1-turn summon CD on Svarog.
                self.units[owner].enemy_state.svarog_arm_summon_cd = 1;
            }
            if self.is_official_enemy_id(target, "1014010") {
                let arms: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(target)
                            && self.units[unit].enemy_state.svarog_captured_ally.is_some()
                    })
                    .collect();
                for arm in arms {
                    self.release_svarog_capture(arm, false);
                }
            }
            if self.is_official_enemy_id(target, "8022012")
                && let Some(owner) = self.units[target].enemy_state.summon_owner
            {
                self.check_sam_gene_replication_end(owner);
            }
            if self.is_official_enemy_id(target, "3025010") {
                let echoes: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.is_official_enemy_id(unit, "3022010")
                            && self.units[unit].enemy_state.summon_owner == Some(target)
                    })
                    .collect();
                for echo in echoes {
                    self.units[echo].enemy_state.summon_owner = None;
                    self.units[echo].hp = 0;
                    self.units[echo].departed = true;
                }
            }
            if self.is_official_enemy_id(target, "4015011") {
                let parts: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].enemy_state.summon_owner == Some(target)
                            && matches!(
                                &self.plan.units[unit].kit,
                                Kit::OfficialEnemy(other)
                                    if matches!(
                                        other.enemy_id.as_str(),
                                        "4012090" | "4012091" | "4012080"
                                    )
                            )
                    })
                    .collect();
                for part in parts {
                    self.units[part].enemy_state.summon_owner = None;
                    self.units[part].hp = 0;
                    self.units[part].departed = true;
                }
                for ally in self.allies() {
                    self.units[ally].aquila_corruption = 0;
                    if self.units[ally].aquila_black_erosion {
                        self.units[ally].aquila_black_erosion = false;
                        self.units[ally].departed = false;
                    }
                }
            }
            if self.is_official_enemy_id(target, "4012080")
                && let Some(owner) = self.units[target].enemy_state.summon_owner
                && self.units[owner].hp > 0
            {
                self.aquila_on_part_or_crow_fatal(actor, owner);
            }
            if self.is_official_enemy_id(target, "4034010") {
                let vessels: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.is_official_enemy_id(unit, "4032020")
                            && self.units[unit].enemy_state.summon_owner == Some(target)
                    })
                    .collect();
                for vessel in vessels {
                    self.units[vessel].enemy_state.summon_owner = None;
                    self.units[vessel].hp = 0;
                    self.units[vessel].departed = true;
                }
            }
            if self.is_official_enemy_id(target, "4032020")
                && let Some(owner) = self.units[target].enemy_state.summon_owner
                && self.units[owner].hp > 0
            {
                self.flame_reaver_on_vessel_defeated(actor, target, owner);
            }
            if self.is_official_enemy_id(target, "4044010") {
                self.zandar_clear_law_buffs_from(target);
                let other_zandar_alive = self.enemies().any(|unit| {
                    unit != target
                        && self.units[unit].hp > 0
                        && self.is_official_enemy_id(unit, "4044010")
                });
                if !other_zandar_alive {
                    self.enemy_zandar_countdown = None;
                }
            }
            if let Some(judge_owner) = self.units[target]
                .enemy_state
                .judge_of_oblivion_execution_owner
                .take()
                && self.units[judge_owner].hp > 0
            {
                self.judge_of_oblivion_reduce_toughness_on_summon_death(actor, judge_owner);
            }
            if self.is_official_enemy_id(target, "502302001") {
                self.murata_painter_on_summon_defeated(actor, target);
            }
            if self.is_official_enemy_id(target, "5014030") {
                let summons: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.is_official_enemy_id(unit, "502302001")
                            && self.units[unit].enemy_state.summon_owner == Some(target)
                    })
                    .collect();
                for summon in summons {
                    self.units[summon].enemy_state.summon_owner = None;
                    self.units[summon].hp = 0;
                    self.units[summon].departed = true;
                }
            }
            if self.is_official_enemy_id(target, "5022010") {
                self.evil_lotus_on_bud_defeated(target);
            }
            if self.is_party_unit(actor) && self.units[actor].evil_lotus_happiness_stacks > 0 {
                self.evil_lotus_on_ally_attack(actor);
            }
            self.evil_lotus_on_enemy_defeated();
            self.notify_zandar_phase2_defeat(1);
            self.refresh_bronya_weakness_lock();
            self.refresh_moon_rage_countdown();
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.on_enemy_defeat(self, owner, actor, target);
                }
            }
        } else if target < self.plan.ally_count {
            self.notify_zandar_phase2_defeat(1);
            let eaters: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].hp > 0
                        && self.units[unit]
                            .enemy_state
                            .eater_devour
                            .is_some_and(|devour| devour.victim == target)
                })
                .collect();
            for eater in eaters {
                self.release_eater_devour(eater, None);
            }
            // Svarog_ListenPlayerAllDie_Modifier: release captured ally if remaining active allies <= 1.
            let active_allies = self
                .allies()
                .filter(|&unit| self.units[unit].hp > 0 && !self.units[unit].departed)
                .count();
            if active_allies <= 1 {
                let arms: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.svarog_captured_ally.is_some()
                    })
                    .collect();
                for arm in arms {
                    self.release_svarog_capture(arm, false);
                }
            }
            let ally_pp = self.units[target].ipc_performance_points;
            if ally_pp > 0
                && self.enemies().contains(&actor)
                && self.units[actor].hp > 0
                && let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                && let EnemyPassiveKind::PerformancePoint {
                    damage_per_stack_bp,
                    max_stacks,
                } = kit.passive
            {
                let state = &mut self.units[actor].enemy_state;
                state.performance_points = state
                    .performance_points
                    .saturating_add(ally_pp)
                    .min(max_stacks);
                state.performance_point_damage_bp = damage_per_stack_bp;
                state.performance_point_transferred = false;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(target),
                    Some(actor),
                );
            }
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.on_ally_defeat(self, owner);
                }
            }
        }
        self.clear_defeated_effects(target);
        if self.enemies().contains(&target) {
            self.on_official_enemy_defeated(target, actor);
        } else {
            self.check_clear_mirage_command_for_dead_target(target);
            self.sparkle_con_on_ally_defeated(target);
        }
        self.remove_memosprite_of(target);
        self.notify_memosprite_departed(target);
    }

    pub(super) fn clear_defeated_effects(&mut self, target: usize) {
        let state = &mut self.units[target];
        state.statuses.fill(None);
        state.summon_turn = None;
        state.countdown = None;
        state.shields.clear();
        state.shocks.clear();
        state.frozen = None;
        state.debuffs.clear();
        state.break_dots.clear();
        state.entanglement = None;
        state.lynx_response = None;
        state.skill_dots.clear();
        state.heals_over_time.clear();
        state.ipc_performance_points = 0;
        state.ipc_performance_point_bp = 0;
        state.ipc_performance_points_gained_in_attack = 0;
        state.corrosion_rally_bp = 0;
        state.corrosion_heal_per_target_bp = 0;
        state.corrosion_strongth_bonus_bp = 0;
        state.corrosion_strongth_active = false;
        state.corrosion_strongth_triggered_in_attack = false;
        state.corrosion_attack_hit_targets.clear();
        state.outrage_target = None;
        state.scholar_fire_damage_bp = 0;
        state.scholar_fire_expires_after_turn = 0;
        let deadlock_owner = state.deadlock_owner.take();
        state.deadlock_speed_bp = 0;
        state.deadlock_powerup_stacks = 0;
        state.deadlock_powerup_bp = 0;
        state.deadlock_win_bonus_bp = 0;
        state.deadlock_win_expires_after_turn = 0;
        state.invigoration = None;
        state.ally_buffs.clear();
        if let Some(claymore) = deadlock_owner {
            self.finish_claymore_deadlock(claymore, false);
        }
    }

    fn try_team_rescue(&mut self, attacker: usize, target: usize) -> bool {
        self.allies().any(|owner| {
            (owner == target || self.is_targetable(owner))
                && self.mechanics(owner).is_some_and(|mechanics| {
                    mechanics.prevent_team_defeat(self, owner, attacker, target)
                })
        })
    }

    fn try_ally_rescue(&mut self, target: usize) -> bool {
        for owner in self.allies() {
            if owner != target
                && self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
                && mechanics.prevent_ally_defeat(self, owner, target)
                && self.units[target].hp > 0
            {
                return true;
            }
        }
        false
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

    fn apply_imprisonment(&mut self, actor: usize, target: usize, break_effect_bp: u32) {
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

    fn live_extra_toughness(&self, target: usize) -> Option<ExtraToughness> {
        self.units[target]
            .extra_toughness
            .filter(|extra| self.is_targetable(extra.source))
    }

    fn set_extra_toughness(&mut self, actor: usize, target: usize, after: u16) {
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

    // -------------------------------------------------------------------------
    // Batch 26: Aquila (4015011) & Flame Reaver (4034010) helpers
    // -------------------------------------------------------------------------

    pub(super) fn aquila_init_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "4012090", None);
        self.summon_specific_enemy(boss, "4012091", None);
    }

    fn aquila_find_living_boss(&self) -> Option<usize> {
        self.enemies().find(|&unit| {
            self.units[unit].hp > 0
                && matches!(
                    &self.plan.units[unit].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, EnemyPassiveKind::AquilaBoss { .. })
                )
        })
    }

    pub(super) fn aquila_temperature_damage_bonus_bp(&self) -> u32 {
        let Some(boss) = self.aquila_find_living_boss() else {
            return 0;
        };
        if self.units[boss].enemy_state.boss_phase > 1 {
            return 0;
        }
        let per_deg = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AquilaBoss {
                    temp_dmg_bonus_per_deg_bp,
                    ..
                } => temp_dmg_bonus_per_deg_bp,
                _ => 0,
            },
            _ => 0,
        };
        self.units[boss]
            .enemy_state
            .aquila_temperature
            .saturating_mul(per_deg)
    }

    pub(super) fn aquila_on_any_turn_started(&mut self, actor: usize) {
        let Some(boss) = self.aquila_find_living_boss() else {
            return;
        };
        if self.units[boss].enemy_state.boss_phase > 1 {
            return;
        }
        self.aquila_add_temperature(boss, 1);
        if self.is_party_unit(actor) && self.units[actor].hp > 1 {
            let temp = self.units[boss].enemy_state.aquila_temperature;
            let dot_bp = match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AquilaBoss {
                        temp_dot_atk_bp, ..
                    } => temp_dot_atk_bp,
                    _ => 0,
                },
                _ => 0,
            };
            if temp > 0 && dot_bp > 0 {
                // 401501114 酷阳 / 太阳风暴: non-lethal Fire DoT based on Temperature (preserves >= 1 HP).
                let raw =
                    percentage_of(self.effective_attack(boss), dot_bp.saturating_mul(temp)).max(1);
                let max_loss = self.units[actor].hp.saturating_sub(1);
                let dmg = raw.min(max_loss);
                if dmg > 0 {
                    self.deal_damage(boss, actor, DamageKind::DamageOverTime, dmg, false);
                }
            }
        }
    }

    pub(super) fn aquila_add_temperature(&mut self, boss: usize, delta: u32) {
        let temp = &mut self.units[boss].enemy_state.aquila_temperature;
        *temp = temp.saturating_add(delta).min(100);
    }

    pub(super) fn aquila_add_thunder(&mut self, boss: usize, delta: u8) {
        let dark = &mut self.units[boss].enemy_state.aquila_thunder_dark;
        *dark = dark.saturating_add(delta).min(60);
    }

    pub(super) fn aquila_add_black_tide_sync(&mut self, boss: usize, delta: u32) {
        let sync = &mut self.units[boss].enemy_state.aquila_black_tide_sync;
        *sync = sync.saturating_add(delta).min(100);
    }

    pub(super) fn aquila_apply_corruption(&mut self, target: usize, amount: u32) {
        if !self.is_party_unit(target) || self.units[target].hp == 0 || amount == 0 {
            return;
        }
        let max_hp = self.effective_max_hp(target);
        let cap = max_hp.saturating_sub(1);
        let corr = &mut self.units[target].aquila_corruption;
        *corr = corr.saturating_add(amount).min(cap);
    }

    pub(super) fn aquila_repair_part(&mut self, boss: usize, is_right: bool) {
        let target_id = if is_right { "4012090" } else { "4012091" };
        let part = self.enemies().find(|&unit| {
            self.units[unit].enemy_state.summon_owner == Some(boss)
                && self.is_official_enemy_id(unit, target_id)
        });
        if let Some(part) = part {
            let max_hp = self.effective_max_hp(part).max(1);
            let max_toughness = self.plan.units[part].kit.max_toughness();
            self.units[part].departed = false;
            self.units[part].hp = max_hp;
            self.units[part].enemy_state.aquila_part_disabled = false;
            self.units[part].enemy_state.dormant_summon = false;
            self.set_toughness(boss, part, max_toughness);
        }
    }

    fn aquila_on_enemy_hit_by_ally(&mut self, actor: usize) {
        let Some(boss) = self.aquila_find_living_boss() else {
            return;
        };
        let phase = self.units[boss].enemy_state.boss_phase;
        if phase <= 1 && self.units[boss].enemy_state.aquila_helium_flash > 0 {
            self.units[boss].enemy_state.aquila_helium_flash = self.units[boss]
                .enemy_state
                .aquila_helium_flash
                .saturating_sub(1);
        } else if phase == 2 && self.units[boss].enemy_state.aquila_ionized {
            self.aquila_contest_thunder(actor, boss, 1);
        }
    }

    pub(super) fn aquila_on_ally_action_finished(&mut self, actor: usize) {
        let Some(boss) = self.aquila_find_living_boss() else {
            return;
        };
        if self.units[boss].enemy_state.boss_phase < 3 {
            return;
        }
        let sync = self.units[boss].enemy_state.aquila_black_tide_sync;
        if sync == 0 || !self.is_party_unit(actor) || self.units[actor].hp <= 1 {
            return;
        }
        let hit_any = self.enemies().any(|unit| {
            self.units[unit].enemy_state.aquila_last_hit_attack_index == self.attack_index
        });
        if !hit_any {
            return;
        }
        // 401501122 至暗潮汐: non-lethal True DMG backlash based on Black Tide Sync Rate (preserves >= 1 HP).
        let raw = percentage_of(self.effective_max_hp(actor), sync.saturating_mul(20)).max(1);
        let dmg = raw.min(self.units[actor].hp.saturating_sub(1));
        if dmg > 0 {
            self.deal_damage(boss, actor, DamageKind::Additional, dmg, false);
        }
    }

    fn aquila_contest_thunder(&mut self, actor: usize, boss: usize, amount: u8) {
        let shifted = {
            let state = &mut self.units[boss].enemy_state;
            let take = state.aquila_thunder_dark.min(amount);
            state.aquila_thunder_dark = state.aquila_thunder_dark.saturating_sub(take);
            state.aquila_thunder_light = state.aquila_thunder_light.saturating_add(take);
            take
        };
        if shifted > 0 && self.units[boss].enemy_state.aquila_thunder_dark == 0 {
            // 401501109: when all Thundercloud stacks are contested, Aquila immediately suffers Weakness Break.
            let current_toughness = self.units[boss].toughness;
            if current_toughness > 0 {
                self.set_toughness(actor, boss, 0);
                self.on_enemy_weakness_broken(actor, boss);
            } else {
                let total = std::mem::take(&mut self.units[boss].enemy_state.aquila_thunder_light);
                self.units[boss].enemy_state.aquila_ionized = false;
                self.units[boss].enemy_state.enhanced_state = false;
                self.units[boss].enemy_state.ai_flag = 1;
                if total > 0 && self.units[boss].hp > 0 {
                    self.aquila_deal_thunder_self_damage(actor, boss, total);
                }
            }
        }
    }

    pub(super) fn aquila_deal_thunder_self_damage(
        &mut self,
        actor: usize,
        boss: usize,
        stacks: u8,
    ) {
        let self_dmg_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AquilaBoss {
                    thunder_self_dmg_bp,
                    ..
                } => thunder_self_dmg_bp,
                _ => 50,
            },
            _ => 50,
        };
        let dmg = percentage_of(
            self.effective_max_hp(boss),
            self_dmg_bp.saturating_mul(u32::from(stacks)),
        )
        .max(1);
        self.deal_damage(actor, boss, DamageKind::Additional, dmg, false);
    }

    fn aquila_try_disable_part(&mut self, actor: usize, target: usize) -> bool {
        if !matches!(
            &self.plan.units[target].kit,
            Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::AquilaPart { .. })
        ) {
            return false;
        }
        let max_hp = self.effective_max_hp(target).max(1);
        self.units[target].hp = max_hp;
        self.units[target].departed = true;
        self.units[target].enemy_state.aquila_part_disabled = true;
        if let Some(owner) = self.units[target].enemy_state.summon_owner
            && self.units[owner].hp > 0
        {
            self.aquila_on_part_or_crow_fatal(actor, owner);
        }
        true
    }

    fn aquila_on_part_or_crow_fatal(&mut self, actor: usize, boss: usize) {
        let (part_break_toughness, thunder_kill_shift) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AquilaBoss {
                    part_break_toughness,
                    thunder_kill_shift,
                    ..
                } => (part_break_toughness, thunder_kill_shift),
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].toughness > 0 && !self.units[boss].enemy_state.toughness_locked {
            let next = self.units[boss]
                .toughness
                .saturating_sub(part_break_toughness);
            self.set_toughness(actor, boss, next);
            if next == 0 {
                self.on_enemy_weakness_broken(actor, boss);
            }
        }
        if self.units[boss].hp == 0 {
            return;
        }
        let phase = self.units[boss].enemy_state.boss_phase;
        if phase <= 1 {
            self.units[boss].enemy_state.aquila_temperature = self.units[boss]
                .enemy_state
                .aquila_temperature
                .saturating_sub(10);
        } else if phase == 2 {
            if self.units[boss].enemy_state.aquila_ionized {
                self.aquila_contest_thunder(actor, boss, thunder_kill_shift);
            } else {
                let removed = self.units[boss]
                    .enemy_state
                    .aquila_thunder_dark
                    .min(thunder_kill_shift);
                self.units[boss].enemy_state.aquila_thunder_dark = self.units[boss]
                    .enemy_state
                    .aquila_thunder_dark
                    .saturating_sub(removed);
                if removed > 0 {
                    self.aquila_deal_thunder_self_damage(actor, boss, removed);
                }
            }
        } else {
            self.units[boss].enemy_state.aquila_black_tide_sync = self.units[boss]
                .enemy_state
                .aquila_black_tide_sync
                .saturating_sub(10);
        }
    }

    fn aquila_try_black_erosion(&mut self, target: usize) -> bool {
        let Some(boss) = self.aquila_find_living_boss() else {
            return false;
        };
        if self.units[boss].enemy_state.boss_phase < 3 || self.units[target].aquila_black_erosion {
            return false;
        }
        let has_other_active_ally = self.allies().any(|unit| {
            unit != target && self.units[unit].hp > 0 && !self.units[unit].aquila_black_erosion
        });
        if has_other_active_ally {
            // 401501121 黑潮: lethal hit puts ally into 黑蚀 (1 HP, untargetable, cannot act) while others remain.
            self.units[target].hp = 1;
            self.units[target].aquila_black_erosion = true;
            self.units[target].departed = true;
            true
        } else {
            // All allies are now in 黑蚀 or defeated -> defeat.
            false
        }
    }

    pub(super) fn flame_reaver_summon_vessels(
        &mut self,
        boss: usize,
        count: u8,
        skill_tag: u8,
        hp_cost_bp: u32,
    ) {
        let max_hp = self.effective_max_hp(boss);
        let cost_per_vessel = percentage_of(max_hp, hp_cost_bp);
        for _ in 0..count {
            let living_enemies = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .count();
            if living_enemies >= 5 {
                break;
            }
            let owner_prefix = format!("{}:summon:", self.plan.units[boss].id);
            let slot = self.enemies().find(|&unit| {
                unit != boss
                    && self.units[unit].hp == 0
                    && self.units[unit].enemy_state.dormant_summon
                    && self.plan.units[unit].id.starts_with(&owner_prefix)
                    && self.is_official_enemy_id(unit, "4032020")
            });
            let Some(slot) = slot else {
                break;
            };
            self.activate_dormant_summon(boss, slot, false, None);
            let actual_cost = cost_per_vessel.min(self.units[boss].hp.saturating_sub(1));
            self.units[boss].hp -= actual_cost;
            self.units[boss].enemy_state.flame_reaver_agony_pool = self.units[boss]
                .enemy_state
                .flame_reaver_agony_pool
                .saturating_add(actual_cost);
            let v_state = &mut self.units[slot].enemy_state;
            v_state.flame_reaver_vessel_skill = skill_tag;
            v_state.flame_reaver_vessel_hp_cost = actual_cost;
            v_state.flame_reaver_co_sacrifice = false;
            v_state.action_suspended = true;
        }
    }

    pub(super) fn flame_reaver_absorb_vessels(&mut self, boss: usize, grant_calamity: bool) {
        let max_calamity = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::FlameReaverBoss { max_calamity, .. } => max_calamity,
                _ => 16,
            },
            _ => 16,
        };
        let vessels: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "4032020")
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            })
            .collect();
        let mut total_heal = 0_u32;
        let mut absorbed = 0_u8;
        for vessel in vessels {
            let cost =
                std::mem::take(&mut self.units[vessel].enemy_state.flame_reaver_vessel_hp_cost);
            total_heal = total_heal.saturating_add(cost);
            absorbed = absorbed.saturating_add(1);
            self.units[vessel].enemy_state.summon_owner = None;
            self.units[vessel].enemy_state.flame_reaver_co_sacrifice = false;
            self.units[vessel].hp = 0;
            self.units[vessel].departed = true;
            self.units[vessel].enemy_state.dormant_summon = true;
        }
        let heal = total_heal.min(self.units[boss].enemy_state.flame_reaver_agony_pool);
        self.units[boss].enemy_state.flame_reaver_agony_pool = self.units[boss]
            .enemy_state
            .flame_reaver_agony_pool
            .saturating_sub(heal);
        if heal > 0 && self.units[boss].hp > 0 {
            self.restore_hp_unmodified(boss, boss, heal);
        }
        if grant_calamity && absorbed > 0 {
            let stacks = &mut self.units[boss].enemy_state.flame_reaver_calamity_stacks;
            *stacks = stacks.saturating_add(absorbed).min(max_calamity);
        }
    }

    fn flame_reaver_on_vessel_defeated(&mut self, actor: usize, vessel: usize, boss: usize) {
        let lost_cost =
            std::mem::take(&mut self.units[vessel].enemy_state.flame_reaver_vessel_hp_cost);
        self.units[vessel].enemy_state.dormant_summon = true;
        self.units[vessel].enemy_state.summon_owner = None;
        self.units[boss].enemy_state.flame_reaver_agony_pool = self.units[boss]
            .enemy_state
            .flame_reaver_agony_pool
            .saturating_sub(lost_cost);

        let (dr_per_stack_bp, hp_cost_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::FlameReaverBoss {
                    dr_per_stack_bp,
                    hp_cost_bp,
                    ..
                } => (dr_per_stack_bp, hp_cost_bp),
                _ => (1_000, 500),
            },
            _ => (1_000, 500),
        };
        let (p1_dmg_bp, p2_dmg_bp) = match &self.plan.units[vessel].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::FlameReaverVessel {
                    p1_death_dmg_bp,
                    p2_death_dmg_bp,
                } => (p1_death_dmg_bp, p2_death_dmg_bp),
                _ => (600, 200),
            },
            _ => (600, 200),
        };
        // 403401010 永别的决绝: lose 1 stack of DR per defeated vessel.
        {
            let state = &mut self.units[boss].enemy_state;
            state.flame_reaver_dr_stacks = state.flame_reaver_dr_stacks.saturating_sub(1);
            state.damage_reduction_bp =
                dr_per_stack_bp.saturating_mul(u32::from(state.flame_reaver_dr_stacks));
        }
        // 403401008 / 403202003 / 403202004: Physical HP backlash to Flame Reaver.
        let phase = self.units[boss].enemy_state.boss_phase;
        let backlash_bp = if phase >= 2 { p2_dmg_bp } else { p1_dmg_bp };
        let backlash = percentage_of(self.effective_max_hp(boss), backlash_bp).max(1);
        if self.units[boss].hp > 0 {
            self.deal_damage(actor, boss, DamageKind::Additional, backlash, false);
        }
        // 403401009 迷失的共祭 (Phase 2): if 灾难之力 > 0, consume 1 stack & HP% to immediately re-summon vessel.
        if self.units[boss].hp > 0
            && self.units[boss].enemy_state.boss_phase >= 2
            && self.units[boss].enemy_state.flame_reaver_calamity_stacks > 0
        {
            self.units[boss].enemy_state.flame_reaver_calamity_stacks -= 1;
            self.flame_reaver_summon_vessels(boss, 1, 2, hp_cost_bp);
        }
    }

    pub(super) fn init_zandar_wave(&mut self, zandar: usize) {
        let gen_sum: u32 = self.units.iter().map(|u| u.memosprite_generation).sum();
        self.units[zandar]
            .enemy_state
            .zandar_observed_memosprite_gen = gen_sum;
        self.units[zandar].enemy_state.zandar_phase2 = false;
        self.units[zandar].enemy_state.zandar_phase1_spawn_count = 0;
        self.units[zandar].enemy_state.zandar_phase2_defeat_count = 0;
        self.units[zandar].enemy_state.zandar_skill16_count = 1;
        self.enemy_zandar_countdown = Some(super::SummonTurn::new(
            "神话生命演化系统",
            MOON_RAGE_COUNTDOWN_SPEED_MICROS,
        ));
    }

    pub(super) fn resolve_zandar_event_turn(&mut self) {
        let Some(zandar) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "4044010"))
        else {
            self.enemy_zandar_countdown = None;
            return;
        };
        if !self.units[zandar].enemy_state.zandar_phase2 {
            // Form 1 (演化形态): 【神话生命演化系统】 summons up to 2x 4012010 (泰坦眷属).
            self.enemy_zandar_countdown = Some(super::SummonTurn::new(
                "神话生命演化系统",
                MOON_RAGE_COUNTDOWN_SPEED_MICROS,
            ));
            let mut spawned = 0_u8;
            for _ in 0..2 {
                let before = self.enemies().filter(|&u| self.units[u].hp > 0).count();
                self.summon_specific_enemy(zandar, "4012010", None);
                let after = self.enemies().filter(|&u| self.units[u].hp > 0).count();
                if after > before {
                    spawned = spawned.saturating_add(1);
                }
            }
            if spawned > 0 {
                self.notify_zandar_phase1_spawn(spawned);
            }
        } else {
            // Form 2 (论证形态): 【CALL _毁灭论证法】 empowers next Skill16.
            self.units[zandar].enemy_state.zandar_skill16_count = self.units[zandar]
                .enemy_state
                .zandar_skill16_count
                .saturating_add(1);
            self.enemy_zandar_countdown = Some(super::SummonTurn::new(
                "CALL _毁灭论证法",
                MOON_RAGE_COUNTDOWN_SPEED_MICROS,
            ));
        }
    }

    pub(super) fn sync_zandar_memosprite_summons(&mut self) {
        let gen_sum: u32 = self.units.iter().map(|u| u.memosprite_generation).sum();
        let zandars: Vec<_> = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "4044010"))
            .collect();
        for zandar in zandars {
            let observed = self.units[zandar]
                .enemy_state
                .zandar_observed_memosprite_gen;
            if gen_sum > observed {
                let delta = u8::try_from(gen_sum - observed).unwrap_or(u8::MAX);
                self.units[zandar]
                    .enemy_state
                    .zandar_observed_memosprite_gen = gen_sum;
                if !self.units[zandar].enemy_state.zandar_phase2 {
                    self.notify_zandar_phase1_spawn(delta);
                }
            }
        }
    }

    fn notify_zandar_phase1_spawn(&mut self, count: u8) {
        if count == 0 {
            return;
        }
        let zandars: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "4044010")
                    && !self.units[unit].enemy_state.zandar_phase2
            })
            .collect();
        for zandar in zandars {
            let threshold = match &self.plan.units[zandar].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::ZandarEntelechy {
                        phase1_spawn_threshold,
                        ..
                    } => phase1_spawn_threshold,
                    _ => continue,
                },
                _ => continue,
            };
            let next = self.units[zandar]
                .enemy_state
                .zandar_phase1_spawn_count
                .saturating_add(count);
            self.units[zandar].enemy_state.zandar_phase1_spawn_count = next;
            if next >= threshold {
                self.zandar_switch_to_phase2(zandar);
            }
        }
    }

    pub(super) fn notify_zandar_phase2_defeat(&mut self, count: u8) {
        if count == 0 {
            return;
        }
        let zandars: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "4044010")
                    && self.units[unit].enemy_state.zandar_phase2
            })
            .collect();
        for zandar in zandars {
            let (threshold, skill16_action) = match &self.plan.units[zandar].kit {
                Kit::OfficialEnemy(kit) => {
                    let threshold = match kit.passive {
                        EnemyPassiveKind::ZandarEntelechy {
                            phase2_defeat_threshold,
                            ..
                        } => phase2_defeat_threshold,
                        _ => continue,
                    };
                    let action = kit.skills.get(9).map(|s| s.action);
                    (threshold, action)
                }
                _ => continue,
            };
            let next = self.units[zandar]
                .enemy_state
                .zandar_phase2_defeat_count
                .saturating_add(count);
            self.units[zandar].enemy_state.zandar_phase2_defeat_count = next;
            if next >= threshold {
                if let Some(EnemySkillAction::Amphoreus(
                    super::enemy::amphoreus::Skill::BlackTideBosses(
                        super::enemy::amphoreus::black_tide_bosses::Skill::ZandarFirstCause {
                            element,
                            base_total_multiplier_bp,
                            per_stack_bonus_bp,
                            sp_hit_milli,
                            entangle_chance_bp,
                            entangle_delay_bp,
                            entangle_dmg_bp,
                            entangle_turns,
                        },
                    ),
                )) = skill16_action
                {
                    self.zandar_cast_first_cause(
                        zandar,
                        element,
                        base_total_multiplier_bp,
                        per_stack_bonus_bp,
                        sp_hit_milli,
                        entangle_chance_bp,
                        entangle_delay_bp,
                        entangle_dmg_bp,
                        entangle_turns,
                    );
                }
            } else {
                // Refill Black Tide creature while in Form 2 and below threshold.
                let (primary_id, fallback_id) = if next % 2 == 1 {
                    ("4032010", "4032030")
                } else {
                    ("4032030", "4032010")
                };
                let before = self.enemies().filter(|&u| self.units[u].hp > 0).count();
                self.summon_specific_enemy(zandar, primary_id, None);
                let after = self.enemies().filter(|&u| self.units[u].hp > 0).count();
                if after == before {
                    self.summon_specific_enemy(zandar, fallback_id, None);
                }
            }
        }
    }

    fn zandar_apply_form_switch_vuln(&mut self, zandar: usize) {
        let (vuln_bp, max_stacks) = match &self.plan.units[zandar].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::ZandarEntelechy {
                    form_switch_vuln_bp,
                    form_switch_max_stacks,
                    ..
                } => (form_switch_vuln_bp, form_switch_max_stacks),
                _ => return,
            },
            _ => return,
        };
        let state = &mut self.units[zandar].enemy_state;
        if state.zandar_form_switch_stacks < max_stacks {
            state.zandar_form_switch_stacks += 1;
            state.incoming_vulnerability_bp =
                state.incoming_vulnerability_bp.saturating_add(vuln_bp);
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(zandar),
                Some(zandar),
            );
        }
    }

    fn zandar_clear_law_buffs_from(&mut self, zandar: usize) {
        let affected: Vec<_> = self
            .enemies()
            .filter(|&unit| self.units[unit].enemy_state.zandar_law_source == Some(zandar))
            .collect();
        for unit in affected {
            let state = &mut self.units[unit].enemy_state;
            state
                .dispellable_buffs
                .retain(|b| !matches!(b, EnemyBuffKind::ZandarPermanentFastAction));
            state.zandar_in_fast_action_turn = false;
            state.zandar_law_punishment_bp = 0;
            state.zandar_law_source = None;
        }
    }

    pub(super) fn zandar_switch_to_phase2(&mut self, zandar: usize) {
        if self.units[zandar].hp == 0 || self.units[zandar].enemy_state.zandar_phase2 {
            return;
        }
        {
            let state = &mut self.units[zandar].enemy_state;
            state.zandar_phase2 = true;
            state.ai_flag = 1;
            state.zandar_phase1_spawn_count = 0;
            state.zandar_phase2_defeat_count = 0;
            state.zandar_skill16_count = 1;
        }
        self.zandar_apply_form_switch_vuln(zandar);
        for summon_id in ["4032010", "4032030", "4032010", "4032030"] {
            self.summon_specific_enemy(zandar, summon_id, None);
        }
        self.enemy_zandar_countdown = Some(super::SummonTurn::new(
            "CALL _毁灭论证法",
            MOON_RAGE_COUNTDOWN_SPEED_MICROS,
        ));
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn zandar_cast_first_cause(
        &mut self,
        zandar: usize,
        element: Element,
        base_total_multiplier_bp: u32,
        per_stack_bonus_bp: u32,
        sp_hit_milli: u32,
        entangle_chance_bp: u32,
        entangle_delay_bp: u16,
        entangle_dmg_bp: u32,
        _entangle_turns: u32,
    ) {
        if self.units[zandar].hp == 0 {
            return;
        }
        let stacks = self.units[zandar].enemy_state.zandar_skill16_count.max(1);
        let extra_stacks = u32::from(stacks.saturating_sub(1));
        let bonus_bp = percentage_of(base_total_multiplier_bp, per_stack_bonus_bp)
            .saturating_mul(extra_stacks);
        let total_mult_bp = base_total_multiplier_bp.saturating_add(bonus_bp);
        let living_party: Vec<_> = self
            .party_units()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        if !living_party.is_empty() {
            let split_mult_bp = total_mult_bp / living_party.len() as u32;
            let targets: Vec<_> = living_party
                .iter()
                .map(|&unit| (unit, split_mult_bp, sp_hit_milli))
                .collect();
            let primary = living_party[0];
            self.resolve_official_enemy_multi_hit(zandar, primary, &targets, element, None);
            let mut pool: Vec<_> = living_party
                .into_iter()
                .filter(|&unit| self.units[unit].hp > 0)
                .collect();
            let entangle_dmg_u16 = u16::try_from(entangle_dmg_bp).unwrap_or(u16::MAX);
            for _ in 0..usize::from(stacks) {
                if pool.is_empty() {
                    break;
                }
                let idx = self.rng.below(pool.len() as u64) as usize;
                let victim = pool.swap_remove(idx);
                if self.roll_effect(zandar, victim, entangle_chance_bp) {
                    self.apply_enemy_entanglement(
                        zandar,
                        victim,
                        entangle_delay_bp,
                        entangle_dmg_u16,
                    );
                }
            }
        }
        // Switch back to Form 1 (演化形态).
        self.zandar_clear_law_buffs_from(zandar);
        let gen_sum: u32 = self.units.iter().map(|u| u.memosprite_generation).sum();
        {
            let state = &mut self.units[zandar].enemy_state;
            state.zandar_phase2 = false;
            state.ai_flag = 1;
            state.zandar_phase1_spawn_count = 0;
            state.zandar_phase2_defeat_count = 0;
            state.zandar_skill16_count = 1;
            state.zandar_observed_memosprite_gen = gen_sum;
        }
        self.zandar_apply_form_switch_vuln(zandar);
        self.enemy_zandar_countdown = Some(super::SummonTurn::new(
            "神话生命演化系统",
            MOON_RAGE_COUNTDOWN_SPEED_MICROS,
        ));
    }

    pub(super) fn zandar_cleanse_ally_control(&mut self, actor: usize, target: usize) {
        let had_frozen = self.units[target].frozen.take().is_some();
        let had_entangle = self.units[target].entanglement.take().is_some();
        let before_debuffs = self.units[target].debuffs.len();
        self.units[target]
            .debuffs
            .retain(|status| !status.kind.is_control());
        let had_ctrl_debuff = self.units[target].debuffs.len() < before_debuffs;
        self.units[target].outrage_target = None;
        if had_frozen {
            self.emit(
                EventKind::StatusExpired(StatusKind::Frozen),
                Some(actor),
                Some(target),
            );
        }
        if had_entangle {
            self.emit(
                EventKind::StatusExpired(StatusKind::Entangled),
                Some(actor),
                Some(target),
            );
        }
        if had_frozen || had_entangle || had_ctrl_debuff {
            self.emit(EventKind::StatusCleared, Some(actor), Some(target));
        }
    }

    pub(super) fn trigger_zandar_antinomy_on_ultimate(&mut self, actor: usize) {
        if self.units[actor].zandar_antinomy_turns == 0 {
            return;
        }
        let hp_loss_bp = self.units[actor].zandar_antinomy_hp_loss_bp;
        self.units[actor].zandar_antinomy_turns = 0;
        self.units[actor].zandar_antinomy_hp_loss_bp = 0;
        self.units[actor].zandar_antinomy_saved_energy_milli = 0;
        if hp_loss_bp == 0 || self.units[actor].hp == 0 {
            return;
        }
        let total_loss = percentage_of(self.effective_max_hp(actor), hp_loss_bp);
        if total_loss == 0 {
            return;
        }
        let shield = self.shield_amount(actor);
        let shield_absorbed = total_loss.min(shield);
        if shield_absorbed > 0 {
            self.deplete_shields(actor, shield_absorbed);
        }
        let remaining = total_loss.saturating_sub(shield_absorbed);
        let before = self.units[actor].hp;
        if remaining > 0 && before > 1 {
            let actual = remaining.min(before - 1);
            self.units[actor].hp = before - actual;
            self.emit(
                EventKind::HpSpent { amount: actual },
                Some(actor),
                Some(actor),
            );
        }
    }

    fn expire_zandar_antinomy_at_turn_end(&mut self, actor: usize) {
        if self.units[actor].zandar_antinomy_turns == 0 {
            return;
        }
        self.units[actor].zandar_antinomy_turns -= 1;
        if self.units[actor].zandar_antinomy_turns == 0 {
            let saved = self.units[actor].zandar_antinomy_saved_energy_milli;
            self.units[actor].zandar_antinomy_saved_energy_milli = 0;
            self.units[actor].zandar_antinomy_hp_loss_bp = 0;
            let cap = self.plan.units[actor].kit.max_energy_milli();
            if cap > 0 {
                self.set_energy(actor, actor, saved.min(cap));
            }
        }
    }

    pub(super) fn judge_of_oblivion_reduce_toughness_floor_one(
        &mut self,
        boss: usize,
        reduction: u16,
    ) {
        if self.units[boss].hp == 0
            || self.units[boss].enemy_state.toughness_locked
            || reduction == 0
        {
            return;
        }
        let cur = self.units[boss].toughness;
        if cur <= 1 {
            return;
        }
        let after = cur.saturating_sub(reduction).max(1);
        self.set_toughness(boss, boss, after);
    }

    fn judge_of_oblivion_reduce_toughness_on_summon_death(&mut self, attacker: usize, boss: usize) {
        let reduction = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::JudgeOfOblivionPassive {
                    execution_death_toughness,
                    ..
                } => execution_death_toughness,
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].hp == 0
            || self.units[boss].enemy_state.toughness_locked
            || self.units[boss].toughness == 0
            || reduction == 0
        {
            return;
        }
        let mut remaining = reduction;
        while remaining > 0
            && self.units[boss].hp > 0
            && !self.units[boss].enemy_state.toughness_locked
            && self.units[boss].toughness > 0
        {
            let cur = self.units[boss].toughness;
            let used = remaining.min(cur);
            let after = cur - used;
            remaining -= used;
            self.set_toughness(attacker, boss, after);
            if after == 0 {
                let source_stats = self.plan.units[attacker].stats;
                self.resolve_weakness_break(
                    attacker,
                    boss,
                    Element::Imaginary,
                    Some(Action::Basic),
                    source_stats,
                );
                let layers = self.units[boss]
                    .enemy_state
                    .toughness_layers_remaining
                    .saturating_sub(1);
                self.units[boss].enemy_state.toughness_layers_remaining = layers;
                if layers > 0 && self.units[boss].hp > 0 {
                    let layer_max = self.units[boss].enemy_state.layer_max_toughness;
                    if layer_max > 0 {
                        self.set_toughness(attacker, boss, layer_max);
                    }
                } else {
                    break;
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Batch 29: 5014010 火花大会@Official (SparkleCon) & 5014020 合金机铠•帕姆王 (PomPomKing)
    // -------------------------------------------------------------------------

    pub(super) fn sparkle_con_open_pk(&mut self, boss: usize, main_dr_bp: u32) {
        if self.units[boss].enemy_state.sparkle_con_pk_active {
            return;
        }
        let duelist = self.select_official_enemy_target(boss);
        {
            let state = &mut self.units[boss].enemy_state;
            state.sparkle_con_pk_active = true;
            state.sparkle_con_pk_opened_in_phase = true;
            state.sparkle_con_duelist = duelist;
            state.sparkle_con_ally_popularity = 0;
            state.sparkle_con_enemy_popularity_drop = 0;
            state.sparkle_con_retained_dr_bp = 0;
            state.damage_reduction_bp = main_dr_bp;
            state.control_immune = true;
        }
        self.emit(
            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
            Some(boss),
            Some(boss),
        );
        // Summon main-stage output nodes (5012070, 5012080) and sub-battlefield assistant (5014011).
        self.summon_specific_enemy(boss, "5012070", None);
        self.summon_specific_enemy(boss, "5012080", None);
        self.summon_specific_enemy(boss, "5014011", None);
        // Add 连麦PK倒计时 to action bar (speed 70).
        self.enemy_sparkle_con_countdown = Some(SummonTurn {
            name: "sparkle_con_pk",
            speed_micros: 70_000_000,
            gauge_quanta: GAUGE_FULL,
            can_advance: false,
            advanced_to_front: false,
        });
    }

    pub(super) fn sparkle_con_push_stream(
        &mut self,
        boss: usize,
        advance_bp: u16,
        dmg_boost_bp: u32,
        turns: u32,
    ) {
        let assistants: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && self.is_official_enemy_id(unit, "5014011")
            })
            .collect();
        for unit in assistants {
            self.advance(unit, advance_bp);
            let expires = self.units[unit].normal_turns.saturating_add(turns);
            self.units[unit]
                .enemy_state
                .add_temp_damage_stack(dmg_boost_bp, 4, expires);
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(boss),
                Some(unit),
            );
        }
    }

    fn sparkle_con_output_node_act(&mut self, node: usize, is_ally_node: bool) {
        let Some(boss) = self.units[node].enemy_state.summon_owner else {
            return;
        };
        if self.units[boss].hp == 0 || !self.units[boss].enemy_state.sparkle_con_pk_active {
            return;
        }
        if is_ally_node {
            let pop = std::mem::take(&mut self.units[boss].enemy_state.sparkle_con_ally_popularity);
            if pop > 0
                && let Some(duelist) = self.units[boss].enemy_state.sparkle_con_duelist
                && self.units[duelist].hp > 0
            {
                self.units[duelist].sparkle_con_reward_stacks = self.units[duelist]
                    .sparkle_con_reward_stacks
                    .saturating_add(pop)
                    .min(8);
            }
        } else {
            let drop = std::mem::take(
                &mut self.units[boss]
                    .enemy_state
                    .sparkle_con_enemy_popularity_drop,
            );
            if drop > 0 {
                let vuln_bp = u32::from(drop).saturating_mul(1_000);
                let assistants: Vec<usize> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(boss)
                            && self.is_official_enemy_id(unit, "5014011")
                    })
                    .collect();
                for unit in assistants {
                    self.apply_debuff(node, unit, DebuffKind::Vulnerability, vuln_bp, 2);
                }
            }
        }
    }

    fn sparkle_con_on_enemy_hit_by_ally(&mut self, target: usize) {
        if self.units[target].hp == 0 {
            return;
        }
        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => return,
        };
        match passive {
            EnemyPassiveKind::SparkleConOutputNode { is_ally_node } => {
                let Some(boss) = self.units[target].enemy_state.summon_owner else {
                    return;
                };
                if self.units[boss].hp == 0 || !self.units[boss].enemy_state.sparkle_con_pk_active {
                    return;
                }
                let (max_pop, adv_bp) = match &self.plan.units[boss].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::SparkleConBoss {
                            max_popularity,
                            popularity_advance_bp,
                            ..
                        } => (max_popularity, popularity_advance_bp),
                        _ => return,
                    },
                    _ => return,
                };
                if is_ally_node {
                    let cur = self.units[boss].enemy_state.sparkle_con_ally_popularity;
                    self.units[boss].enemy_state.sparkle_con_ally_popularity =
                        cur.saturating_add(1).min(max_pop);
                } else {
                    let cur = self.units[boss]
                        .enemy_state
                        .sparkle_con_enemy_popularity_drop;
                    self.units[boss]
                        .enemy_state
                        .sparkle_con_enemy_popularity_drop = cur.saturating_add(1).min(max_pop);
                }
                self.advance(target, adv_bp);
            }
            EnemyPassiveKind::SparkleConBoss {
                hp_advance_threshold_bp,
                ..
            } if !self.units[target]
                .enemy_state
                .sparkle_con_pk_opened_in_phase =>
            {
                let max_hp = self.effective_max_hp(target).max(1);
                let threshold_hp = percentage_of(max_hp, hp_advance_threshold_bp);
                if self.units[target].hp <= threshold_hp {
                    self.units[target]
                        .enemy_state
                        .sparkle_con_pk_opened_in_phase = true;
                    self.advance(target, 10_000);
                }
            }
            _ => {}
        }
    }

    pub(super) fn resolve_sparkle_con_countdown_turn(&mut self) {
        self.enemy_sparkle_con_countdown = None;
        let boss = self.enemies().find(|&unit| {
            self.units[unit].hp > 0 && self.units[unit].enemy_state.sparkle_con_pk_active
        });
        if let Some(boss) = boss {
            self.sparkle_con_finish_pk(boss, false);
        }
    }

    fn sparkle_con_on_ally_defeated(&mut self, dead_ally: usize) {
        let boss = self.enemies().find(|&unit| {
            self.units[unit].hp > 0
                && self.units[unit].enemy_state.sparkle_con_pk_active
                && self.units[unit].enemy_state.sparkle_con_duelist == Some(dead_ally)
        });
        if let Some(boss) = boss {
            self.sparkle_con_finish_pk(boss, false);
        }
    }

    fn sparkle_con_on_enemy_defeated(&mut self, dead_enemy: usize) {
        if self.is_official_enemy_id(dead_enemy, "5014010") {
            self.sparkle_con_dismiss_pk(dead_enemy);
            return;
        }
        if self.is_official_enemy_id(dead_enemy, "5014011")
            && let Some(boss) = self.units[dead_enemy].enemy_state.summon_owner
            && self.units[boss].hp > 0
            && self.units[boss].enemy_state.sparkle_con_pk_active
        {
            let any_assistant_alive = self.enemies().any(|unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && self.is_official_enemy_id(unit, "5014011")
            });
            if !any_assistant_alive {
                self.sparkle_con_finish_pk(boss, true);
            }
        }
    }

    fn sparkle_con_dismiss_pk(&mut self, boss: usize) {
        self.enemy_sparkle_con_countdown = None;
        let state = &mut self.units[boss].enemy_state;
        state.sparkle_con_pk_active = false;
        state.sparkle_con_duelist = None;
        state.sparkle_con_ally_popularity = 0;
        state.sparkle_con_enemy_popularity_drop = 0;
        state.control_immune = false;
        for ally in self.party_units() {
            self.units[ally].sparkle_con_reward_stacks = 0;
        }
        let pk_summons: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && (self.is_official_enemy_id(unit, "5012070")
                        || self.is_official_enemy_id(unit, "5012080")
                        || self.is_official_enemy_id(unit, "5014011"))
            })
            .collect();
        for unit in pk_summons {
            self.units[unit].hp = 0;
            self.units[unit].enemy_state.dormant_summon = true;
            self.units[unit].enemy_state.summon_owner = None;
        }
    }

    #[expect(clippy::too_many_lines)]
    fn sparkle_con_finish_pk(&mut self, boss: usize, victory: bool) {
        if !self.units[boss].enemy_state.sparkle_con_pk_active {
            return;
        }
        let (
            main_dr_bp,
            pk_win_vuln_bp,
            pk_win_delay_bp,
            pk_win_sp,
            pk_win_aha_punchline,
            pk_p1_fail_mult_bp,
            pk_p1_fail_entangle_delay_bp,
            pk_p2_fail_base_mult_bp,
            pk_p2_fail_bonus_mult_bp,
        ) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SparkleConBoss {
                    main_dr_bp,
                    pk_win_vuln_bp,
                    pk_win_delay_bp,
                    pk_win_sp,
                    pk_win_aha_punchline,
                    pk_p1_fail_mult_bp,
                    pk_p1_fail_entangle_delay_bp,
                    pk_p2_fail_base_mult_bp,
                    pk_p2_fail_bonus_mult_bp,
                    ..
                } => (
                    main_dr_bp,
                    pk_win_vuln_bp,
                    pk_win_delay_bp,
                    pk_win_sp,
                    pk_win_aha_punchline,
                    pk_p1_fail_mult_bp,
                    pk_p1_fail_entangle_delay_bp,
                    pk_p2_fail_base_mult_bp,
                    pk_p2_fail_bonus_mult_bp,
                ),
                _ => return,
            },
            _ => return,
        };
        let phase = self.units[boss].enemy_state.boss_phase;
        let duelist = self.units[boss].enemy_state.sparkle_con_duelist;
        // Measure remaining HP ratio of sub-battlefield assistant before dismissing.
        let remaining_hp_ratio_bp = self
            .enemies()
            .find(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && self.is_official_enemy_id(unit, "5014011")
            })
            .map_or(0_u32, |unit| {
                let max_hp = self.effective_max_hp(unit).max(1);
                ((u64::from(self.units[unit].hp) * 10_000) / u64::from(max_hp)).min(10_000) as u32
            });

        self.sparkle_con_dismiss_pk(boss);
        self.units[boss].enemy_state.ai_flag = 0;

        if victory {
            let state = &mut self.units[boss].enemy_state;
            state.damage_reduction_bp = 0;
            state.sparkle_con_retained_dr_bp = 0;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(boss),
                Some(boss),
            );
            let living_enemies: Vec<usize> = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .collect();
            for enemy in living_enemies {
                self.apply_debuff(boss, enemy, DebuffKind::Vulnerability, pk_win_vuln_bp, 2);
                self.delay_action(boss, enemy, pk_win_delay_bp);
            }
            if let Some(ally) = self.allies().find(|&u| self.units[u].hp > 0) {
                self.restore_skill_points(ally, pk_win_sp.min(u32::from(u8::MAX)) as u8);
                if self.aha.is_some() {
                    self.queue_aha_extra_turn(ally, pk_win_aha_punchline);
                }
            }
        } else {
            let retained_dr = percentage_of(main_dr_bp, remaining_hp_ratio_bp);
            self.units[boss].enemy_state.sparkle_con_retained_dr_bp = retained_dr;
            self.units[boss].enemy_state.damage_reduction_bp = retained_dr;
            if phase <= 1 {
                // Phase 1 PK failure: 开始控评！ heavy single Quantum DMG + Entanglement to duelist.
                let target = duelist
                    .filter(|&u| self.units[u].hp > 0 && self.can_enemy_target(u))
                    .or_else(|| self.select_official_enemy_target(boss));
                if let Some(target) = target {
                    self.resolve_official_enemy_multi_hit(
                        boss,
                        target,
                        &[(target, pk_p1_fail_mult_bp, 10_000)],
                        Element::Quantum,
                        Some(EnemyOnHit::Entanglement {
                            base_chance_bp: 10_000,
                            delay_bp: pk_p1_fail_entangle_delay_bp,
                            damage_multiplier_bp: 10_000,
                        }),
                    );
                }
            } else {
                // Phase 2 PK failure: 弹幕满载！ AoE Quantum DMG scaling with assistant remaining HP + penalty.
                let mult_bp = pk_p2_fail_base_mult_bp.saturating_add(percentage_of(
                    pk_p2_fail_bonus_mult_bp,
                    remaining_hp_ratio_bp,
                ));
                let penalty_chance_bp =
                    5_000_u32.saturating_add(percentage_of(5_000, remaining_hp_ratio_bp));
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, mult_bp, 10_000))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        boss,
                        primary,
                        &targets,
                        Element::Quantum,
                        Some(EnemyOnHit::Debuff {
                            kind: EnemyDebuffKind::DefenseDown,
                            base_chance_bp: penalty_chance_bp,
                            magnitude_bp: 2_000,
                            turns: 2,
                        }),
                    );
                }
            }
        }
    }

    pub(super) fn init_pom_pom_king_wave(&mut self, _boss: usize) {
        self.enemy_pom_pom_king_countdown = Some(SummonTurn {
            name: "pom_pom_king_order",
            speed_micros: 100_000_000,
            gauge_quanta: GAUGE_FULL,
            can_advance: false,
            advanced_to_front: false,
        });
    }

    pub(super) fn resolve_pom_pom_king_order_turn(&mut self) {
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5014020"))
        else {
            self.enemy_pom_pom_king_countdown = None;
            return;
        };
        if let Some(countdown) = &mut self.enemy_pom_pom_king_countdown {
            countdown.gauge_quanta = GAUGE_FULL;
            countdown.advanced_to_front = false;
        }
        // Summon enemy-side 「合金保姆」 (5012120) if a dormant slot is available.
        self.summon_specific_enemy(boss, "5012120", None);
        // Summon/activate party-side 「合金保姆」 (max 1, untargetable).
        self.units[boss].enemy_state.pom_pom_king_ally_nanny_active = true;
    }

    pub(super) fn pom_pom_king_on_punchline_gained(&mut self, source: Option<usize>, delta: u32) {
        if delta == 0 {
            return;
        }
        let bosses: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.pom_pom_king_ally_nanny_active
                    && self.is_official_enemy_id(unit, "5014020")
            })
            .collect();
        for boss in bosses {
            let (threshold, true_dmg_bp, exit_dmg_bp) = match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::PomPomKingBoss {
                        nanny_charge_threshold,
                        nanny_true_dmg_bp,
                        steam_exit_dmg_bp,
                        ..
                    } => (nanny_charge_threshold, nanny_true_dmg_bp, steam_exit_dmg_bp),
                    _ => continue,
                },
                _ => continue,
            };
            if threshold == 0 {
                continue;
            }
            self.units[boss].enemy_state.pom_pom_king_ally_nanny_charge = self.units[boss]
                .enemy_state
                .pom_pom_king_ally_nanny_charge
                .saturating_add(delta);
            while self.units[boss].hp > 0
                && self.units[boss].enemy_state.pom_pom_king_ally_nanny_charge >= threshold
            {
                self.units[boss].enemy_state.pom_pom_king_ally_nanny_charge -= threshold;
                let attacker = source
                    .filter(|&u| self.is_party_unit(u) && self.units[u].hp > 0)
                    .or_else(|| self.allies().find(|&u| self.units[u].hp > 0))
                    .unwrap_or(0);
                // Enhanced Basic Attack from party-side 「合金保姆」: True DMG + remove 1 stack 长效抗菌.
                let dmg = percentage_of(self.effective_max_hp(boss), true_dmg_bp).max(1);
                self.deal_damage(attacker, boss, DamageKind::TrueDamage, dmg, false);
                if self.units[boss].hp > 0
                    && self.units[boss]
                        .enemy_state
                        .pom_pom_king_antibacterial_stacks
                        > 0
                {
                    self.units[boss]
                        .enemy_state
                        .pom_pom_king_antibacterial_stacks -= 1;
                    if self.units[boss]
                        .enemy_state
                        .pom_pom_king_antibacterial_stacks
                        == 0
                        && self.units[boss].enemy_state.pom_pom_king_steam_active
                    {
                        let state = &mut self.units[boss].enemy_state;
                        state.pom_pom_king_steam_active = false;
                        state.enhanced_state = false;
                        state.enhanced_damage_bonus_bp = 0;
                        state.damage_reduction_bp = 0;
                        self.emit(
                            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                            Some(attacker),
                            Some(boss),
                        );
                        let exit_dmg =
                            percentage_of(self.effective_max_hp(boss), exit_dmg_bp).max(1);
                        self.deal_damage(attacker, boss, DamageKind::TrueDamage, exit_dmg, false);
                    }
                }
            }
        }
    }

    pub(super) fn trigger_pom_pom_king_labor_joy(
        &mut self,
        actor: usize,
        action: Action,
        target: Option<usize>,
    ) {
        if self.units[actor].pom_pom_king_labor_joy_turns == 0 {
            return;
        }
        let is_basic = matches!(action, Action::Basic);
        let is_skill = matches!(action, Action::Skill | Action::EnhancedSkill);
        if !is_basic && !is_skill {
            return;
        }
        let boss_params = self.enemies().find_map(|unit| {
            if self.units[unit].hp == 0 {
                return None;
            }
            match &self.plan.units[unit].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::PomPomKingBoss {
                        labor_true_dmg_bp,
                        labor_punchline,
                        labor_sp,
                        ..
                    } => Some((unit, labor_true_dmg_bp, labor_punchline, labor_sp)),
                    _ => None,
                },
                _ => None,
            }
        });
        let Some((boss, true_dmg_bp, punchline, sp)) = boss_params else {
            return;
        };
        // Consume 劳动最快乐！ (triggers at most once per application).
        self.units[actor].pom_pom_king_labor_joy_turns = 0;
        if is_basic {
            let dmg_target = target
                .filter(|&u| self.enemies().contains(&u) && self.units[u].hp > 0)
                .unwrap_or(boss);
            if self.units[dmg_target].hp > 0 {
                let dmg = percentage_of(self.effective_max_hp(dmg_target), true_dmg_bp).max(1);
                self.deal_damage(actor, dmg_target, DamageKind::TrueDamage, dmg, false);
            }
            self.grant_punchline_from_enemy(actor, punchline);
        } else if is_skill {
            self.restore_skill_points(actor, sp.min(u32::from(u8::MAX)) as u8);
        }
    }

    fn expire_pom_pom_king_labor_joy_at_turn_end(&mut self, actor: usize) {
        if self.units[actor].pom_pom_king_labor_joy_turns > 0 {
            self.units[actor].pom_pom_king_labor_joy_turns -= 1;
        }
    }

    fn pom_pom_king_on_enemy_defeated(&mut self, dead_enemy: usize) {
        if self.is_official_enemy_id(dead_enemy, "5014020") {
            self.enemy_pom_pom_king_countdown = None;
            return;
        }
        if let Kit::OfficialEnemy(kit) = &self.plan.units[dead_enemy].kit
            && let EnemyPassiveKind::PomPomKingEnemyNanny { death_punchline } = kit.passive
        {
            self.grant_punchline_from_enemy(dead_enemy, death_punchline);
        }
    }

    pub(super) fn murata_painter_apply_inferno(
        &mut self,
        caster: usize,
        target: usize,
        turns: u8,
        base_chance_bp: u32,
    ) {
        if self.units[target].hp == 0 || turns == 0 {
            return;
        }
        if self.roll_status(caster, target, base_chance_bp, false) {
            self.units[target].murata_painter_inferno_turns = turns;
            self.units[target].murata_painter_inferno_source = caster;
            self.emit(
                EventKind::StatusApplied(StatusKind::BalefireBind),
                Some(caster),
                Some(target),
            );
        }
    }

    pub(super) fn murata_painter_on_ally_turn_start(&mut self, actor: usize) {
        if self.units[actor].murata_painter_inferno_turns == 0 || self.units[actor].hp == 0 {
            return;
        }
        let source = self.units[actor].murata_painter_inferno_source;
        let ratio_bp = self
            .plan
            .units
            .get(source)
            .and_then(|unit| match &unit.kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::MurataPainterInferno {
                        turn_start_ratio_bp,
                        ..
                    } => Some(turn_start_ratio_bp),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or(20_000);
        let caster_atk = self.effective_attack(source);
        let base_damage = percentage_of(caster_atk, ratio_bp).max(1);
        let before = self.units[actor].hp;
        let after = before.saturating_sub(base_damage);
        let dealt = before.saturating_sub(after);
        self.units[actor].hp = after;
        if dealt > 0 {
            self.emit(
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    amount: dealt,
                    hp_loss: dealt,
                    absorbed: 0,
                    critical: false,
                },
                Some(source),
                Some(actor),
            );
        }
        if after == 0 {
            self.confirm_defeat(source, actor);
        }
    }

    pub(super) fn murata_painter_on_ally_action(&mut self, actor: usize, attacking: bool) {
        if self.units[actor].murata_painter_inferno_turns == 0 || self.units[actor].hp == 0 {
            return;
        }
        let source = self.units[actor].murata_painter_inferno_source;
        let (fail_ratio_bp, endure_dr_bp, extinguish_chance_bp, endure_turns) = self
            .plan
            .units
            .get(source)
            .and_then(|unit| match &unit.kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::MurataPainterInferno {
                        extinguish_fail_ratio_bp,
                        endure_dr_bp,
                        extinguish_chance_bp,
                        endure_turns,
                        ..
                    } => Some((
                        extinguish_fail_ratio_bp,
                        endure_dr_bp,
                        extinguish_chance_bp,
                        endure_turns,
                    )),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or((7_000, 3_000, 3_300, 1));
        if attacking {
            // Simulates 【扑灭火焰】: chance to extinguish immediately; on failure, deals Fire DMG.
            let roll = self.rng.below(10_000) as u32;
            if roll < extinguish_chance_bp {
                self.units[actor].murata_painter_inferno_turns = 0;
                self.emit(
                    EventKind::StatusExpired(StatusKind::BalefireBind),
                    Some(source),
                    Some(actor),
                );
            } else {
                let fail_dmg = percentage_of(self.effective_attack(source), fail_ratio_bp).max(1);
                let before = self.units[actor].hp;
                let after = before.saturating_sub(fail_dmg);
                let dealt = before.saturating_sub(after);
                self.units[actor].hp = after;
                if dealt > 0 {
                    self.emit(
                        EventKind::Damage {
                            kind: DamageKind::Direct,
                            amount: dealt,
                            hp_loss: dealt,
                            absorbed: 0,
                            critical: false,
                        },
                        Some(source),
                        Some(actor),
                    );
                }
                if after == 0 {
                    self.confirm_defeat(source, actor);
                }
            }
        } else {
            // Simulates 【忍耐灼烧】: defensive action gains 【忍耐】 DMG taken reduction.
            self.apply_ally_buff(
                actor,
                actor,
                super::support::AllyBuffKind::DamageReduction,
                endure_dr_bp,
                endure_turns.max(1),
            );
        }
    }

    fn murata_painter_on_ally_turn_end(&mut self, actor: usize) {
        if self.units[actor].murata_painter_inferno_turns == 0 {
            return;
        }
        self.units[actor].murata_painter_inferno_turns -= 1;
        if self.units[actor].murata_painter_inferno_turns == 0 {
            let source = self.units[actor].murata_painter_inferno_source;
            self.emit(
                EventKind::StatusExpired(StatusKind::BalefireBind),
                Some(source),
                Some(actor),
            );
        }
    }

    fn murata_painter_on_summon_defeated(&mut self, killer: usize, summon: usize) {
        let (owner, stacks, death_boss_hp_bp, death_sp) = {
            let state = &mut self.units[summon].enemy_state;
            let info = (
                state.summon_owner,
                state.murata_painter_enhance_stacks,
                state.murata_painter_enhance_death_boss_hp_bp,
                state.murata_painter_enhance_death_sp,
            );
            state.murata_painter_enhance_stacks = 0;
            state.max_hp_scale_bp = 10_000;
            info
        };
        if let Some(boss) = owner
            && self.units[boss].hp > 0
        {
            self.units[summon].enemy_state.dormant_summon = true;
            if stacks > 0 {
                if death_sp > 0 {
                    self.restore_skill_points(killer, death_sp);
                }
                let ratio_bp = death_boss_hp_bp.saturating_mul(u32::from(stacks));
                let boss_dmg = percentage_of(self.effective_max_hp(boss), ratio_bp).max(1);
                let before = self.units[boss].hp;
                let after = before.saturating_sub(boss_dmg);
                let dealt = before.saturating_sub(after);
                self.units[boss].hp = after;
                if dealt > 0 {
                    self.emit(
                        EventKind::Damage {
                            kind: DamageKind::Direct,
                            amount: dealt,
                            hp_loss: dealt,
                            absorbed: 0,
                            critical: false,
                        },
                        Some(killer),
                        Some(boss),
                    );
                }
                if after == 0 && !self.try_boss_phase_transition(boss) {
                    self.confirm_defeat(killer, boss);
                }
            }
        }
    }

    pub(super) fn evil_lotus_init_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "5022010", None);
        self.summon_specific_enemy(boss, "5022010", None);
    }

    fn evil_lotus_grant_severance(&mut self, ally: usize) {
        let crit_dmg_bp = self.units[ally].evil_lotus_severance_crit_dmg_bp;
        let duration = self.units[ally].evil_lotus_severance_duration.max(1);
        self.units[ally].evil_lotus_severance_turns = u8::try_from(duration).unwrap_or(2);
        self.apply_ally_buff(
            ally,
            ally,
            super::support::AllyBuffKind::CritDamage,
            crit_dmg_bp,
            duration,
        );
    }

    pub(super) fn evil_lotus_apply_puppet(&mut self, caster: usize, target: usize, turns: u8) {
        if self.units[target].hp == 0 || self.units[target].evil_lotus_severance_turns > 0 {
            return;
        }
        self.units[target].evil_lotus_happiness_stacks = 0;
        self.units[target].evil_lotus_puppet_turns = turns.max(1);
        self.emit(
            EventKind::StatusApplied(StatusKind::Fear),
            Some(caster),
            Some(target),
        );
    }

    pub(super) fn evil_lotus_on_ally_turn_start(&mut self, actor: usize) {
        if self.units[actor].hp == 0 {
            return;
        }
        if self.units[actor].evil_lotus_happiness_stacks > 0 {
            let gain = self.units[actor].evil_lotus_happiness_turn_gain;
            self.units[actor].evil_lotus_happiness_stacks = self.units[actor]
                .evil_lotus_happiness_stacks
                .saturating_add(gain);
            if let Some(boss) = self
                .enemies()
                .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5024010"))
            {
                self.summon_specific_enemy(boss, "5022010", None);
            }
        }
        if self.units[actor].evil_lotus_puppet_turns > 0 {
            let source = self
                .enemies()
                .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5024010"))
                .unwrap_or(actor);
            let use_outrage = self.rng.below(2) == 0;
            let control = if use_outrage {
                DebuffKind::Outrage
            } else {
                DebuffKind::Dominated {
                    damage_ratio_bp: 10_000,
                }
            };
            self.apply_debuff(source, actor, control, 0, 1);
            let crit_chance = self.units[actor].evil_lotus_crit_punchline_chance_bp;
            let punchlines = if (self.rng.below(10_000) as u32) < crit_chance {
                4
            } else {
                2
            };
            self.grant_punchline_from_enemy(source, punchlines);
        }
    }

    pub(super) fn evil_lotus_on_ally_attack(&mut self, actor: usize) {
        if self.units[actor].evil_lotus_happiness_stacks == 0 || self.units[actor].hp == 0 {
            return;
        }
        self.units[actor].evil_lotus_happiness_stacks -= 1;
        if self.units[actor].evil_lotus_happiness_stacks == 0 {
            self.evil_lotus_grant_severance(actor);
        }
    }

    fn evil_lotus_on_ally_turn_end(&mut self, actor: usize) {
        if self.units[actor].evil_lotus_happiness_stacks > 0
            && self.units[actor].evil_lotus_happiness_stacks
                >= self.units[actor].evil_lotus_happiness_threshold
        {
            let duration = self.units[actor].evil_lotus_puppet_duration;
            let source = self
                .enemies()
                .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5024010"))
                .unwrap_or(actor);
            self.evil_lotus_apply_puppet(source, actor, duration);
        }
        if self.units[actor].evil_lotus_puppet_turns > 0 {
            self.units[actor].evil_lotus_puppet_turns -= 1;
        }
        if self.units[actor].evil_lotus_severance_turns > 0 {
            self.units[actor].evil_lotus_severance_turns -= 1;
        }
    }

    fn evil_lotus_on_bud_defeated(&mut self, bud: usize) {
        let punchline = match &self.plan.units[bud].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::EvilLotusBudMockery { death_punchline } => death_punchline,
                _ => 5,
            },
            _ => 5,
        };
        if punchline > 0 {
            self.grant_punchline_from_enemy(bud, punchline);
        }
        if let Some(owner) = self.units[bud].enemy_state.summon_owner
            && self.units[owner].hp > 0
        {
            self.units[bud].enemy_state.dormant_summon = true;
        }
    }

    fn evil_lotus_on_enemy_defeated(&mut self) {
        let bosses: Vec<_> = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5024010"))
            .collect();
        for boss in bosses {
            let (threshold, vuln_bp, vuln_turns) = match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::EvilLotusLaughStop {
                        defeat_threshold,
                        vuln_bp,
                        vuln_turns,
                        ..
                    } => (defeat_threshold.max(1), vuln_bp, vuln_turns.max(1)),
                    _ => continue,
                },
                _ => continue,
            };
            self.units[boss].enemy_state.evil_lotus_defeat_counter = self.units[boss]
                .enemy_state
                .evil_lotus_defeat_counter
                .saturating_add(1);
            if self.units[boss].enemy_state.evil_lotus_defeat_counter >= threshold {
                self.units[boss].enemy_state.evil_lotus_defeat_counter = 0;
                if self.units[boss].enemy_state.evil_lotus_smile_stacks > 0 {
                    self.units[boss].enemy_state.evil_lotus_smile_stacks = 0;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(boss),
                        Some(boss),
                    );
                }
                let living_enemies: Vec<_> =
                    self.enemies().filter(|&u| self.units[u].hp > 0).collect();
                for enemy in living_enemies {
                    self.apply_debuff(boss, enemy, DebuffKind::Vulnerability, vuln_bp, vuln_turns);
                }
            }
        }
    }

    pub(super) fn init_apoli_wave(&mut self, apoli: usize) {
        let phase1_speed = match &self.plan.units[apoli].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::ApoliFallenBlood {
                    phase1_mitosis_speed,
                    ..
                } => phase1_mitosis_speed,
                _ => return,
            },
            _ => return,
        };
        self.enemy_apoli_mitosis_countdown = Some(SummonTurn {
            name: "apoli_mitosis",
            speed_micros: u64::from(phase1_speed) * 1_000_000,
            gauge_quanta: GAUGE_FULL,
            can_advance: false,
            advanced_to_front: false,
        });
        self.enemy_apoli_instability_countdown = None;
    }

    pub(super) fn resolve_apoli_mitosis_turn(&mut self) {
        let Some(countdown) = &mut self.enemy_apoli_mitosis_countdown else {
            return;
        };
        countdown.gauge_quanta = GAUGE_FULL;
        countdown.advanced_to_front = false;
        let Some(apoli) = self
            .enemies()
            .find(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "5034010"))
        else {
            self.enemy_apoli_mitosis_countdown = None;
            return;
        };
        self.apoli_summon_sprouts(apoli, 2);
    }

    fn apoli_summon_sprouts(&mut self, apoli: usize, max_to_spawn: usize) {
        let dormant_slots: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != apoli
                    && self.units[u].hp == 0
                    && self.units[u].enemy_state.dormant_summon
                    && self.is_official_enemy_id(u, "5032010")
            })
            .take(max_to_spawn)
            .collect();
        for slot in dormant_slots {
            self.activate_dormant_summon(apoli, slot, false, None);
        }
    }

    pub(super) fn resolve_apoli_instability_turn(&mut self) {
        let Some(countdown) = &mut self.enemy_apoli_instability_countdown else {
            return;
        };
        countdown.gauge_quanta = GAUGE_FULL;
        countdown.advanced_to_front = false;
        let Some(apoli) = self
            .enemies()
            .find(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "5034010"))
        else {
            self.enemy_apoli_instability_countdown = None;
            return;
        };
        let (per_charge_bp, break_dmg_bp) = match &self.plan.units[apoli].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::ApoliFallenBlood {
                    instability_per_charge_bp,
                    barrier_break_dmg_bp,
                    ..
                } => (instability_per_charge_bp, barrier_break_dmg_bp),
                _ => return,
            },
            _ => return,
        };
        if self.units[apoli].enemy_state.apoli_barrier_hp == 0 {
            self.enemy_apoli_instability_countdown = None;
            return;
        }
        let charges = std::mem::take(&mut self.units[apoli].enemy_state.apoli_instability_charges);
        if charges == 0 {
            return;
        }
        let barrier_dmg = percentage_of(
            self.units[apoli].enemy_state.apoli_barrier_max,
            per_charge_bp.saturating_mul(u32::from(charges)),
        );
        if barrier_dmg > 0 {
            let after = self.units[apoli]
                .enemy_state
                .apoli_barrier_hp
                .saturating_sub(barrier_dmg);
            self.units[apoli].enemy_state.apoli_barrier_hp = after;
            if after == 0 {
                self.apoli_break_barrier(apoli, apoli, break_dmg_bp);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn apoli_on_damaged(
        &mut self,
        attacker: usize,
        apoli: usize,
        kind: DamageKind,
        hp_loss: u32,
        phase1_hit_advance_bp: u32,
        barrier_hp_threshold_bp: u32,
        barrier_dr_bp: u32,
        barrier_speed_bp: u32,
        barrier_break_dmg_bp: u32,
    ) {
        if self.is_party_unit(attacker) {
            let sprouts: Vec<_> = self
                .enemies()
                .filter(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "5032010"))
                .collect();
            let in_phase1 = self.units[apoli].enemy_state.boss_phase <= 1;
            let is_new_attack =
                self.units[apoli].enemy_state.last_hit_attack_index != self.attack_index;
            if is_new_attack {
                self.units[apoli].enemy_state.last_hit_attack_index = self.attack_index;
            }
            for sprout in sprouts {
                self.units[sprout].enemy_state.locked_target = Some(attacker);
                if in_phase1 && is_new_attack && phase1_hit_advance_bp > 0 {
                    let advance = u16::try_from(phase1_hit_advance_bp).unwrap_or(u16::MAX);
                    self.shift_gauge(apoli, sprout, gauge_for(advance), true);
                }
            }
        }
        let phase = self.units[apoli].enemy_state.boss_phase;
        if self.units[apoli].enemy_state.apoli_barrier_hp > 0 {
            // While Blood-Brain Barrier is active, incoming damage chips the barrier.
            // Because 98% DR reduces hp_loss, recover approximate pre-DR damage; Elation deals 3x barrier damage.
            let dr_factor = 10_000_u32.saturating_sub(barrier_dr_bp).max(100);
            let pre_dr = u32::try_from(u64::from(hp_loss) * 10_000 / u64::from(dr_factor))
                .unwrap_or(u32::MAX);
            let barrier_chip = if kind == DamageKind::Elation {
                pre_dr.saturating_mul(3)
            } else {
                pre_dr
            };
            let after = self.units[apoli]
                .enemy_state
                .apoli_barrier_hp
                .saturating_sub(barrier_chip);
            self.units[apoli].enemy_state.apoli_barrier_hp = after;
            if after == 0 {
                self.apoli_break_barrier(attacker, apoli, barrier_break_dmg_bp);
            }
            return;
        }
        if self.units[apoli].enemy_state.apoli_barrier_triggered_phase < phase {
            let max_hp = self.effective_max_hp(apoli).max(1);
            if u64::from(self.units[apoli].hp) * 10_000
                <= u64::from(max_hp) * u64::from(barrier_hp_threshold_bp)
            {
                let barrier_max = percentage_of(max_hp, 3_500).max(1);
                let state = &mut self.units[apoli].enemy_state;
                state.apoli_barrier_triggered_phase = phase;
                state.apoli_barrier_max = barrier_max;
                state.apoli_barrier_hp = barrier_max;
                state.apoli_instability_charges = 0;
                state.toughness_locked = true;
                state.damage_reduction_bp = barrier_dr_bp;
                if phase >= 2 {
                    state.speed_ratio_bonus_bp =
                        state.speed_ratio_bonus_bp.saturating_add(barrier_speed_bp);
                }
                self.enemy_apoli_instability_countdown = Some(SummonTurn {
                    name: "apoli_instability",
                    speed_micros: 100 * 1_000_000,
                    gauge_quanta: GAUGE_FULL,
                    can_advance: false,
                    advanced_to_front: false,
                });
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(apoli),
                    Some(apoli),
                );
            }
        }
    }

    fn apoli_break_barrier(&mut self, attacker: usize, apoli: usize, break_dmg_bp: u32) {
        let barrier_speed_bp = match &self.plan.units[apoli].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::ApoliFallenBlood {
                    barrier_speed_bp, ..
                } => barrier_speed_bp,
                _ => 0,
            },
            _ => 0,
        };
        let phase = self.units[apoli].enemy_state.boss_phase;
        let state = &mut self.units[apoli].enemy_state;
        state.apoli_barrier_hp = 0;
        state.apoli_barrier_max = 0;
        state.apoli_instability_charges = 0;
        state.toughness_locked = false;
        state.damage_reduction_bp = 0;
        if phase >= 2 {
            state.speed_ratio_bonus_bp =
                state.speed_ratio_bonus_bp.saturating_sub(barrier_speed_bp);
        }
        self.enemy_apoli_instability_countdown = None;
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(attacker),
            Some(apoli),
        );
        if self.units[apoli].hp > 0 && break_dmg_bp > 0 {
            let dmg = percentage_of(self.effective_max_hp(apoli), break_dmg_bp).max(1);
            let before = self.units[apoli].hp;
            let applied = before.min(dmg);
            self.units[apoli].hp = before.saturating_sub(applied);
            self.emit(
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    amount: applied,
                    hp_loss: applied,
                    absorbed: 0,
                    critical: false,
                },
                Some(attacker),
                Some(apoli),
            );
            if self.units[apoli].hp == 0 && !self.try_boss_phase_transition(apoli) {
                self.confirm_defeat(attacker, apoli);
            }
        }
    }

    fn apoli_on_sprout_defeated(&mut self, attacker: usize, sprout: usize) {
        let Some(apoli) = self.enemies().find(|&u| {
            u != sprout && self.units[u].hp > 0 && self.is_official_enemy_id(u, "5034010")
        }) else {
            return;
        };
        let hp_loss_bp = match &self.plan.units[apoli].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::ApoliFallenBlood {
                    sprout_death_hp_loss_bp,
                    ..
                } => sprout_death_hp_loss_bp,
                _ => return,
            },
            _ => return,
        };
        if self.units[apoli].enemy_state.apoli_barrier_hp > 0 {
            self.units[apoli].enemy_state.apoli_instability_charges = self.units[apoli]
                .enemy_state
                .apoli_instability_charges
                .saturating_add(1);
        }
        if hp_loss_bp > 0 && self.units[apoli].hp > 0 {
            let loss = percentage_of(self.effective_max_hp(apoli), hp_loss_bp).max(1);
            let before = self.units[apoli].hp;
            let applied = before.min(loss);
            self.units[apoli].hp = before.saturating_sub(applied);
            self.emit(
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    amount: applied,
                    hp_loss: applied,
                    absorbed: 0,
                    critical: false,
                },
                Some(attacker),
                Some(apoli),
            );
            if self.units[apoli].hp == 0 && !self.try_boss_phase_transition(apoli) {
                self.confirm_defeat(attacker, apoli);
            }
        }
    }

    pub(super) fn apoli_apply_decay_stack(
        &mut self,
        source: usize,
        target: usize,
        threshold: u8,
        phantom_turns: u8,
    ) {
        if !self.is_party_unit(target)
            || self.units[target].hp == 0
            || self.units[target].apoli_phantom_turns > 0
        {
            return;
        }
        self.units[target].apoli_decay_stacks =
            self.units[target].apoli_decay_stacks.saturating_add(1);
        if self.units[target].apoli_decay_stacks >= threshold.max(1) {
            self.units[target].apoli_decay_stacks = 0;
            self.units[target].apoli_phantom_turns = phantom_turns.max(1);
            self.units[target].departed = true;
            self.emit(
                EventKind::StatusApplied(StatusKind::Imprisoned),
                Some(source),
                Some(target),
            );
        }
    }

    pub(super) fn apoli_cast_all_in_me(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hp_drain_bp: u32,
    ) {
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let targets: Vec<_> = allies
            .iter()
            .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
            .collect();
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
            if hp_drain_bp > 0 {
                for &unit in &allies {
                    if self.units[unit].hp > 0 && self.roll_status(actor, unit, 10_000, false) {
                        self.apply_prana_siphon(actor, unit, hp_drain_bp, 2);
                    }
                }
            }
        }
    }

    pub(super) fn init_guiji_wave(&mut self, _guiji: usize) {
        self.enemy_guiji_guest_countdown = Some(SummonTurn {
            name: "guiji_guest",
            speed_micros: 90 * 1_000_000,
            gauge_quanta: GAUGE_FULL,
            can_advance: false,
            advanced_to_front: false,
        });
        self.enemy_guiji_showtime_countdown = None;
    }

    pub(super) fn resolve_guiji_guest_turn(&mut self) {
        let Some(countdown) = &mut self.enemy_guiji_guest_countdown else {
            return;
        };
        countdown.gauge_quanta = GAUGE_FULL;
        countdown.advanced_to_front = false;
        let Some(guiji) = self
            .enemies()
            .find(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "8015030"))
        else {
            self.enemy_guiji_guest_countdown = None;
            return;
        };
        let dormant_slots: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != guiji
                    && self.units[u].hp == 0
                    && self.units[u].enemy_state.dormant_summon
                    && self.is_official_enemy_id(u, "8012040")
            })
            .take(2)
            .collect();
        for slot in dormant_slots {
            self.activate_dormant_summon(guiji, slot, false, None);
        }
    }

    pub(super) fn resolve_guiji_showtime_turn(&mut self) {
        let Some(countdown) = &mut self.enemy_guiji_showtime_countdown else {
            return;
        };
        countdown.gauge_quanta = GAUGE_FULL;
        countdown.advanced_to_front = false;
        let Some(guiji) = self
            .enemies()
            .find(|&u| self.units[u].hp > 0 && self.is_official_enemy_id(u, "8015030"))
        else {
            self.enemy_guiji_showtime_countdown = None;
            return;
        };
        let (p2_mult, p3_mult, p3_drain, sp_milli) = match &self.plan.units[guiji].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::GuijiAsatPramad {
                    showtime_p2_multiplier_bp,
                    showtime_p3_multiplier_bp,
                    showtime_p3_hp_drain_bp,
                    showtime_sp_hit_milli,
                } => (
                    showtime_p2_multiplier_bp,
                    showtime_p3_multiplier_bp,
                    showtime_p3_hp_drain_bp,
                    showtime_sp_hit_milli,
                ),
                _ => return,
            },
            _ => return,
        };
        // Cleanse control debuffs & weakness break state on Guiji.
        self.units[guiji].frozen = None;
        self.units[guiji].entanglement = None;
        self.units[guiji].debuffs.retain(|d| !d.kind.is_control());
        let max_tough = self.plan.units[guiji].kit.max_toughness();
        if self.units[guiji].toughness < max_tough {
            self.set_toughness(guiji, guiji, max_tough);
        }
        let phase = self.units[guiji].enemy_state.boss_phase;
        if phase >= 3 {
            self.guiji_cast_showtime_ultimate(guiji, Element::Quantum, p3_mult, sp_milli, p3_drain);
        } else {
            self.guiji_cast_showtime_ultimate(guiji, Element::Quantum, p2_mult, sp_milli, 0);
        }
    }

    pub(super) fn guiji_cast_showtime_ultimate(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hp_drain_bp: u32,
    ) {
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let targets: Vec<_> = allies
            .iter()
            .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
            .collect();
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
            if hp_drain_bp > 0 {
                for &unit in &allies {
                    if self.units[unit].hp > 0 && self.units[unit].shields.is_empty() {
                        self.apply_prana_siphon(actor, unit, hp_drain_bp, 2);
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Batch 32: Apocalyptic Shadow Bosses (8015012, 8025011, 1004014)
    // -------------------------------------------------------------------------

    fn as_grant_break_party_reward(&mut self, source: usize) {
        let cap = self.skill_point_cap();
        self.skill_points = cap;
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for ally in allies {
            let max_energy = self.energy_capacity_milli(ally);
            if max_energy > 0 && self.units[ally].energy_milli < max_energy {
                let delta = max_energy - self.units[ally].energy_milli;
                self.restore_energy_flat(source, ally, delta);
            }
        }
    }

    fn as_adjacent_allies(&self, primary: usize) -> Vec<usize> {
        let mut out = Vec::new();
        if let Some(left) = primary.checked_sub(1)
            && self.can_enemy_target(left)
        {
            out.push(left);
        }
        if primary + 1 < self.plan.ally_count && self.can_enemy_target(primary + 1) {
            out.push(primary + 1);
        }
        out
    }

    fn as_tenacity_params(&self, target: usize) -> Option<(u32, u32)> {
        let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit else {
            return None;
        };
        match kit.passive {
            EnemyPassiveKind::AsDoomsdayCore {
                tenacity_base_dr_bp,
                tenacity_per_weak_bp,
                ..
            }
            | EnemyPassiveKind::AsDoomsdayPart {
                tenacity_base_dr_bp,
                tenacity_per_weak_bp,
                ..
            }
            | EnemyPassiveKind::AsCocoliaBoss {
                tenacity_base_dr_bp,
                tenacity_per_weak_bp,
                ..
            }
            | EnemyPassiveKind::AsCocoliaGepard {
                tenacity_base_dr_bp,
                tenacity_per_weak_bp,
            }
            | EnemyPassiveKind::AsCocoliaIceEdge {
                tenacity_base_dr_bp,
                tenacity_per_weak_bp,
                ..
            } => Some((tenacity_base_dr_bp, tenacity_per_weak_bp)),
            _ => None,
        }
    }

    fn as_tenacity_reduction_bp(&self, target: usize) -> u32 {
        let Some((base_dr, per_weak)) = self.as_tenacity_params(target) else {
            return 0;
        };
        let bonus = self
            .count_active_weaknesses(target)
            .saturating_mul(per_weak);
        base_dr.saturating_sub(bonus)
    }

    fn as_tenacity_vulnerability_bp(&self, target: usize) -> u32 {
        let Some((base_dr, per_weak)) = self.as_tenacity_params(target) else {
            return 0;
        };
        let bonus = self
            .count_active_weaknesses(target)
            .saturating_mul(per_weak);
        bonus.saturating_sub(base_dr)
    }

    pub(super) fn as_doomsday_init_wave(&mut self, boss: usize) {
        self.units[boss].departed = true;
        self.summon_specific_enemy(boss, "8012146", None);
        self.summon_specific_enemy(boss, "8013145", None);
        self.summon_specific_enemy(boss, "8012147", None);
    }

    fn as_doomsday_revive_parts(&mut self, boss: usize) {
        let boss_phase = self.units[boss].enemy_state.boss_phase;
        let (unbroken_dr_bp, broken_vuln_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsDoomsdayCore {
                    unbroken_dr_bp,
                    broken_vuln_bp,
                    ..
                } => (unbroken_dr_bp, broken_vuln_bp),
                _ => (0, 0),
            },
            _ => (0, 0),
        };
        self.units[boss].departed = true;
        {
            let state = &mut self.units[boss].enemy_state;
            state.damage_reduction_bp = unbroken_dr_bp;
            if state.as_doomsday_broken_vuln_active {
                state.as_doomsday_broken_vuln_active = false;
                state.incoming_vulnerability_bp = state
                    .incoming_vulnerability_bp
                    .saturating_sub(broken_vuln_bp);
            }
        }
        for part_id in ["8012146", "8013145", "8012147"] {
            let existing = self.enemies().find(|&unit| {
                self.is_official_enemy_id(unit, part_id)
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            });
            if let Some(slot) = existing {
                let max_hp = self.effective_max_hp(slot).max(1);
                let max_t = self.plan.units[slot].kit.max_toughness();
                self.units[slot].hp = max_hp;
                self.units[slot].toughness = max_t;
                self.units[slot].departed = false;
                self.units[slot].enemy_state.dormant_summon = false;
                self.units[slot].enemy_state.boss_phase = boss_phase;
                self.units[slot].enemy_state.ai_flag = 1;
                self.units[slot].enemy_state.as_doomsday_enhance_level = 0;
                self.units[slot].enemy_state.as_doomsday_charged = false;
                if let Kit::OfficialEnemy(pkit) = &self.plan.units[slot].kit
                    && let EnemyPassiveKind::AsDoomsdayPart {
                        has_safeguard: true,
                        unbroken_dr_bp: part_dr,
                        broken_vuln_bp: part_vuln,
                        ..
                    } = pkit.passive
                {
                    let st = &mut self.units[slot].enemy_state;
                    st.damage_reduction_bp = part_dr;
                    if st.as_doomsday_broken_vuln_active {
                        st.as_doomsday_broken_vuln_active = false;
                        st.incoming_vulnerability_bp =
                            st.incoming_vulnerability_bp.saturating_sub(part_vuln);
                    }
                }
            } else {
                self.summon_specific_enemy(boss, part_id, None);
            }
        }
    }

    fn as_doomsday_expose_core(&mut self, killer: usize, boss: usize) {
        let (broken_vuln_bp, broken_delay_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsDoomsdayCore {
                    broken_vuln_bp,
                    broken_delay_bp,
                    ..
                } => (broken_vuln_bp, broken_delay_bp),
                _ => (0, 0),
            },
            _ => (0, 0),
        };
        self.units[boss].departed = false;
        self.units[boss].toughness = 0;
        {
            let state = &mut self.units[boss].enemy_state;
            state.damage_reduction_bp = 0;
            if !state.as_doomsday_broken_vuln_active {
                state.as_doomsday_broken_vuln_active = true;
                state.incoming_vulnerability_bp = state
                    .incoming_vulnerability_bp
                    .saturating_add(broken_vuln_bp);
            }
        }
        if broken_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(broken_delay_bp.min(u32::from(u16::MAX)) as u16));
            self.shift_gauge(killer, boss, delayed, false);
        }
        self.as_grant_break_party_reward(boss);
    }

    fn as_doomsday_apply_enchant(&mut self, actor: usize, target: usize, quantum: bool) {
        if quantum {
            self.units[target].as_doomsday_quantum_enchant = true;
        } else {
            self.units[target].as_doomsday_imaginary_enchant = true;
        }
        // 湮灭碰撞: having both Quantum & Imaginary Enchant simultaneously triggers collision!
        if self.units[target].as_doomsday_quantum_enchant
            && self.units[target].as_doomsday_imaginary_enchant
        {
            self.units[target].as_doomsday_quantum_enchant = false;
            self.units[target].as_doomsday_imaginary_enchant = false;
            let (mult_bp, delay_bp, dot_bp) = match &self.plan.units[actor].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AsDoomsdayPart {
                        collision_mult_bp,
                        collision_delay_bp,
                        collision_dot_bp,
                        ..
                    }
                    | EnemyPassiveKind::AsDoomsdayCore {
                        collision_mult_bp,
                        collision_delay_bp,
                        collision_dot_bp,
                        ..
                    } => (collision_mult_bp, collision_delay_bp, collision_dot_bp),
                    _ => (12_000, 5_000, 6_000),
                },
                _ => (12_000, 5_000, 6_000),
            };
            self.resolve_official_enemy_single_hit(
                actor,
                target,
                Element::Quantum,
                mult_bp / 2,
                0,
                Some(EnemyOnHit::Entanglement {
                    base_chance_bp: 10_000,
                    delay_bp,
                    damage_multiplier_bp: dot_bp,
                }),
            );
            if self.units[target].hp > 0 {
                self.resolve_official_enemy_single_hit(
                    actor,
                    target,
                    Element::Imaginary,
                    mult_bp - mult_bp / 2,
                    0,
                    None,
                );
            }
        }
    }

    pub(super) fn as_starcrusher_init_wave(&mut self, boss: usize) {
        let (init_eggs, max_eggs) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsStarcrusherBoss {
                    turn_end_eggs,
                    max_eggs,
                    ..
                } => (turn_end_eggs, max_eggs),
                _ => (3, 7),
            },
            _ => (3, 7),
        };
        self.units[boss].enemy_state.as_starcrusher_eggs = init_eggs.min(max_eggs);
    }

    fn as_starcrusher_minion_deathrattle(
        &mut self,
        dead_enemy: usize,
        element: Element,
        death_hp_ratio_bp: u32,
        death_vuln_per_stack_bp: u32,
        death_vuln_turns: u32,
        death_vuln_max_stacks: u8,
    ) {
        let teammates: Vec<_> = self
            .enemies()
            .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
            .collect();
        for mate in teammates {
            if self.units[mate].hp == 0 {
                continue;
            }
            self.strike(
                dead_enemy,
                mate,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: death_hp_ratio_bp,
                    toughness: 10,
                    origin: None,
                    scale: DamageScale::MaxHp,
                },
            );
            if self.units[mate].hp > 0 {
                self.apply_swarm_vulnerability(
                    dead_enemy,
                    mate,
                    1,
                    death_vuln_per_stack_bp,
                    death_vuln_max_stacks,
                    death_vuln_turns,
                );
                if matches!(
                    &self.plan.units[mate].kit,
                    Kit::OfficialEnemy(k)
                        if matches!(k.passive, EnemyPassiveKind::AsStarcrusherBoss { .. })
                ) {
                    let st = &mut self.units[mate].enemy_state;
                    st.as_starcrusher_eggs = st.as_starcrusher_eggs.saturating_sub(1);
                    if st.as_starcrusher_eggs == 0 && st.as_starcrusher_charged {
                        st.toughness_locked = false;
                    }
                }
            }
        }
    }

    pub(super) fn as_cocolia_init_wave(&mut self, boss: usize) {
        // 雪国后盾: Gepard (1004026) joins the battle at wave start.
        self.summon_specific_enemy(boss, "1004026", None);
    }

    fn as_cocolia_freeze_dmg_bonus_bp(&self, actor: usize) -> u32 {
        let boss = if matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(k) if matches!(k.passive, EnemyPassiveKind::AsCocoliaBoss { .. })
        ) {
            Some(actor)
        } else {
            self.units[actor].enemy_state.summon_owner
        };
        let Some(boss) = boss else {
            return 0;
        };
        let per_ally = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsCocoliaBoss {
                    freeze_dmg_bonus_bp,
                    ..
                } => freeze_dmg_bonus_bp,
                _ => 0,
            },
            _ => 0,
        };
        let count = self
            .allies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && (self.is_frozen(unit)
                        || self.units[unit].debuffs.iter().any(|d| {
                            matches!(
                                d.kind,
                                DebuffKind::SkillImprisonment | DebuffKind::BreakImprisonment
                            )
                        }))
            })
            .count() as u32;
        count.saturating_mul(per_ally)
    }

    fn as_cocolia_summon_ice_edges(&mut self, boss: usize) {
        for (edge_id, is_first) in [("1002015", true), ("1002016", false)] {
            let already_alive = self.enemies().any(|unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, edge_id)
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            });
            if already_alive {
                continue;
            }
            self.summon_specific_enemy(boss, edge_id, None);
            if let Some(edge) = self.enemies().find(|&unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, edge_id)
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            }) {
                // 无望冽风: transfer weaknesses from Cocolia to Ice Edge.
                let sup = &mut self.units[boss]
                    .enemy_state
                    .as_cocolia_suppressed_weaknesses;
                if is_first {
                    sup[Element::Thunder.index()] = true;
                    sup[Element::Wind.index()] = true;
                } else {
                    sup[Element::Fire.index()] = true;
                    sup[Element::Quantum.index()] = true;
                }
                // 冰冷凝视: lock onto a distinct alive ally.
                let target = self
                    .allies()
                    .find(|&u| {
                        self.can_enemy_target(u) && self.units[u].as_cocolia_locked_by.is_none()
                    })
                    .or_else(|| self.allies().find(|&u| self.can_enemy_target(u)));
                if let Some(ally) = target {
                    self.units[ally].as_cocolia_locked_by = Some(edge);
                }
            }
        }
    }

    fn as_cocolia_clear_edge_lock(&mut self, edge: usize) {
        for ally in self.allies() {
            if self.units[ally].as_cocolia_locked_by == Some(edge) {
                self.units[ally].as_cocolia_locked_by = None;
            }
        }
    }

    fn as_cocolia_on_ice_edge_defeated(&mut self, killer: usize, edge: usize, is_first: bool) {
        self.as_cocolia_clear_edge_lock(edge);
        let Some(boss) = self.units[edge].enemy_state.summon_owner else {
            return;
        };
        if self.units[boss].hp == 0 {
            return;
        }
        // Return transferred weaknesses to Cocolia.
        {
            let sup = &mut self.units[boss]
                .enemy_state
                .as_cocolia_suppressed_weaknesses;
            if is_first {
                sup[Element::Thunder.index()] = false;
                sup[Element::Wind.index()] = false;
            } else {
                sup[Element::Fire.index()] = false;
                sup[Element::Quantum.index()] = false;
            }
        }
        // 无望冽风: Ice Edge death deals extra toughness damage to Cocolia.
        let toughness_dmg = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsCocoliaBoss {
                    ice_edge_death_toughness,
                    ..
                } => ice_edge_death_toughness,
                _ => 0,
            },
            _ => 0,
        };
        if toughness_dmg > 0
            && self.units[boss].toughness > 0
            && !self.units[boss].enemy_state.toughness_locked
        {
            let after = self.units[boss].toughness.saturating_sub(toughness_dmg);
            self.set_toughness(killer, boss, after);
            if after == 0 {
                self.resolve_weakness_break(
                    killer,
                    boss,
                    Element::Ice,
                    None,
                    self.plan.units[killer].stats,
                );
            }
        }
    }

    fn as_cocolia_unlock_boss_toughness(&mut self, gepard: usize) {
        let Some(boss) = self.units[gepard].enemy_state.summon_owner else {
            return;
        };
        if self.units[boss].hp > 0 {
            self.units[boss].enemy_state.toughness_locked = false;
        }
    }

    fn as_cocolia_on_phase2_transition(
        &mut self,
        boss: usize,
        unbroken_dr_bp: u32,
        broken_vuln_bp: u32,
    ) {
        // Dismiss Phase 1 summons (Gepard & Ice Edges), return weaknesses, clear locks.
        let summons: Vec<_> = self
            .enemies()
            .filter(|&unit| unit != boss && self.units[unit].enemy_state.summon_owner == Some(boss))
            .collect();
        for summon in summons {
            self.as_cocolia_clear_edge_lock(summon);
            self.units[summon].hp = 0;
            self.units[summon].departed = true;
            self.units[summon].enemy_state.dormant_summon = true;
            self.units[summon]
                .enemy_state
                .as_cocolia_gepard_guard_active = false;
        }
        let state = &mut self.units[boss].enemy_state;
        if state.as_cocolia_broken_vuln_active {
            state.as_cocolia_broken_vuln_active = false;
            state.incoming_vulnerability_bp = state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
        }
        state.damage_reduction_bp = unbroken_dr_bp;
        state.toughness_locked = false;
        state.as_cocolia_charged = false;
        state.as_cocolia_charge_dmg_bp = 0;
        state.as_cocolia_suppressed_weaknesses = [false; Element::COUNT];
        state.as_cocolia_phase2_imaginary = true;
        // 创世者的决意: +10% SPD, +20% DMG in Phase 2.
        state.speed_ratio_bonus_bp = state.speed_ratio_bonus_bp.saturating_add(1_000);
        state.enhanced_damage_bonus_bp = 2_000;
        state.ai_flag = 1;
    }

    // -------------------------------------------------------------------------
    // Batch 33: Apocalyptic Shadow Xianzhou Luofu First-Half Bosses
    //   2004014 勾魂摄魄的支配者 (AsKafka*)
    //   2024016 弗有垂暮的不老仙 (AsImmortal*)
    //   2034014 雷奔云谲的恶狼主 (AsHoolay*)
    // -------------------------------------------------------------------------

    fn as_boss_trigger_team_break_reward(&mut self, source: usize) {
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for ally in allies {
            // Dispel control states (Freeze, Entanglement, Dominated, Outrage, Suggestion).
            self.units[ally].frozen = None;
            self.units[ally].entanglement = None;
            self.units[ally].outrage_target = None;
            self.units[ally].as_kafka_suggestion = false;
            self.units[ally].debuffs.retain(|d| !d.kind.is_control());
            // Recover 50% Max HP.
            let heal = percentage_of(self.effective_max_hp(ally), 5_000).max(1);
            self.heal_unit(source, ally, heal);
            // Activate Ultimate (restore full Energy).
            let cap = self.plan.units[ally].kit.max_energy_milli();
            if cap > 0 && self.units[ally].energy_milli < cap {
                self.set_energy(source, ally, cap);
            }
            // Immediate action (100% Action Advance).
            self.advance(ally, 10_000);
        }
    }

    fn as_boss_apply_direct_toughness_damage(
        &mut self,
        actor: usize,
        boss: usize,
        amount: u16,
        bypass_lock: bool,
    ) {
        if self.units[boss].hp == 0 || amount == 0 {
            return;
        }
        if self.units[boss].enemy_state.toughness_locked && !bypass_lock {
            return;
        }
        let mut remaining = amount;
        while remaining > 0 && self.units[boss].hp > 0 {
            let current = self.units[boss].toughness;
            if current == 0 {
                break;
            }
            let cut = current.min(remaining);
            let after = current - cut;
            remaining -= cut;
            self.set_toughness(actor, boss, after);
            if after == 0 {
                if self.units[boss].enemy_state.toughness_layers_remaining > 1 {
                    self.units[boss].enemy_state.toughness_layers_remaining -= 1;
                    let layer_max = self.units[boss]
                        .enemy_state
                        .layer_max_toughness
                        .max(self.plan.units[boss].kit.max_toughness());
                    self.set_toughness(actor, boss, layer_max);
                } else {
                    self.on_enemy_weakness_broken(actor, boss);
                    break;
                }
            }
        }
    }

    fn as_boss_apply_true_hp_damage(&mut self, actor: usize, boss: usize, hp_bp: u32) {
        if self.units[boss].hp == 0 || hp_bp == 0 {
            return;
        }
        let dmg = percentage_of(self.effective_max_hp(boss), hp_bp).max(1);
        let before = self.units[boss].hp;
        let after = before.saturating_sub(dmg);
        let loss = before - after;
        self.units[boss].hp = after;
        self.enemy_hp_lost = self.enemy_hp_lost.saturating_add(loss);
        self.emit(
            EventKind::Damage {
                kind: DamageKind::Additional,
                amount: loss,
                hp_loss: loss,
                absorbed: 0,
                critical: false,
            },
            Some(actor),
            Some(boss),
        );
        if after == 0 && !self.try_boss_phase_transition(boss) {
            self.confirm_defeat(actor, boss);
        }
    }

    // ---- 2004014 勾魂摄魄的支配者 (AsKafka*) ----

    pub(super) fn as_kafka_init_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "8003020", None);
        self.summon_specific_enemy(boss, "8003010", None);
        self.as_kafka_refresh_dr(boss);
    }

    fn as_kafka_refresh_dr(&mut self, boss: usize) {
        if self.units[boss].hp == 0 {
            return;
        }
        let (steadfast_dr_bp, per_summon_dr_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsKafkaDominator {
                    steadfast_dr_bp,
                    per_summon_dr_bp,
                    ..
                } => (steadfast_dr_bp, per_summon_dr_bp),
                _ => return,
            },
            _ => return,
        };
        let living_summons = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            })
            .count() as u32;
        let base_dr = if self.units[boss].enemy_state.as_kafka_steadfast_broken {
            0
        } else {
            steadfast_dr_bp
        };
        let total_dr = base_dr
            .saturating_add(living_summons.saturating_mul(per_summon_dr_bp))
            .min(9_500);
        self.units[boss].enemy_state.damage_reduction_bp = total_dr;
    }

    fn as_kafka_on_steadfast_broken(&mut self, actor: usize, boss: usize) {
        let (broken_vuln_bp, break_delay_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsKafkaDominator {
                    steadfast_broken_vuln_bp,
                    steadfast_break_delay_bp,
                    ..
                } => (steadfast_broken_vuln_bp, steadfast_break_delay_bp),
                _ => return,
            },
            _ => return,
        };
        if !self.units[boss].enemy_state.as_kafka_steadfast_broken {
            self.units[boss].enemy_state.as_kafka_steadfast_broken = true;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_add(broken_vuln_bp);
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(actor),
                Some(boss),
            );
        }
        self.as_kafka_refresh_dr(boss);
        if self.units[boss].hp > 0 && break_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(break_delay_bp));
            self.shift_gauge(actor, boss, delayed, false);
        }
        self.as_boss_trigger_team_break_reward(boss);
    }

    fn as_kafka_on_recover_from_break(&mut self, boss: usize) {
        let broken_vuln_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsKafkaDominator {
                    steadfast_broken_vuln_bp,
                    ..
                } => steadfast_broken_vuln_bp,
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].enemy_state.as_kafka_steadfast_broken {
            self.units[boss].enemy_state.as_kafka_steadfast_broken = false;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
            self.emit(
                EventKind::StatusExpired(StatusKind::Vulnerability),
                Some(boss),
                Some(boss),
            );
        }
        self.as_kafka_refresh_dr(boss);
    }

    fn as_kafka_on_phase_changed(&mut self, boss: usize, new_phase: u8) {
        let broken_vuln_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsKafkaDominator {
                    steadfast_broken_vuln_bp,
                    ..
                } => steadfast_broken_vuln_bp,
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].enemy_state.as_kafka_steadfast_broken {
            self.units[boss].enemy_state.as_kafka_steadfast_broken = false;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
        }
        self.units[boss].enemy_state.kafka_pursuit_charges = 1;
        self.units[boss].enemy_state.as_kafka_ai_flag_wait = 1;
        if new_phase >= 2 {
            // Clear Phase 1 summons without triggering summon-death penalty, then summon Phase 2 elites.
            let old_summons: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != boss
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.summon_owner == Some(boss)
                })
                .collect();
            for summon in old_summons {
                self.units[summon].enemy_state.summon_owner = None;
                self.units[summon].hp = 0;
                self.units[summon].enemy_state.dormant_summon = true;
            }
            self.summon_specific_enemy(boss, "3003010", None);
            self.summon_specific_enemy(boss, "3013010", None);
        }
        self.as_kafka_refresh_dr(boss);
    }

    fn as_kafka_on_summon_broken(&mut self, actor: usize, summon: usize) {
        let Some(owner) = self.units[summon].enemy_state.summon_owner else {
            return;
        };
        if !self.is_official_enemy_id(owner, "2004014") {
            return;
        }
        let summon_break_delay_bp = match &self.plan.units[owner].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsKafkaDominator {
                    summon_break_delay_bp,
                    ..
                } => summon_break_delay_bp,
                _ => return,
            },
            _ => return,
        };
        self.units[summon].enemy_state.as_kafka_summon_madness = false;
        if self.units[summon].hp > 0 && summon_break_delay_bp > 0 {
            let delayed = self.units[summon]
                .gauge_quanta
                .saturating_add(gauge_for(summon_break_delay_bp));
            self.shift_gauge(actor, summon, delayed, false);
        }
    }

    fn as_kafka_on_summon_defeated(&mut self, actor: usize, dead_summon: usize) {
        let Some(owner) = self.units[dead_summon].enemy_state.summon_owner else {
            return;
        };
        if owner == dead_summon
            || self.units[owner].hp == 0
            || !self.is_official_enemy_id(owner, "2004014")
        {
            return;
        }
        let (toughness_dmg, bloodshot_vuln_bp, bloodshot_speed_bp) =
            match &self.plan.units[owner].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AsKafkaDominator {
                        summon_death_toughness_dmg,
                        bloodshot_vuln_bp,
                        bloodshot_speed_bp,
                        ..
                    } => (
                        summon_death_toughness_dmg,
                        bloodshot_vuln_bp,
                        bloodshot_speed_bp,
                    ),
                    _ => return,
                },
                _ => return,
            };
        // Transfer dead summon's weaknesses to surviving summon & grant Bloodshot Eyes (血眼).
        let dead_weaknesses = match &self.plan.units[dead_summon].kit {
            Kit::OfficialEnemy(kit) => kit.weakness,
            _ => [false; Element::COUNT],
        };
        let survivor = self.enemies().find(|&unit| {
            unit != owner
                && unit != dead_summon
                && self.units[unit].hp > 0
                && self.units[unit].enemy_state.summon_owner == Some(owner)
        });
        if let Some(survivor) = survivor {
            for (idx, &has_weak) in dead_weaknesses.iter().enumerate() {
                if has_weak {
                    self.units[survivor].enemy_state.dynamic_weaknesses[idx] = true;
                }
            }
            if !self.units[survivor].enemy_state.as_kafka_summon_frenzy {
                let st = &mut self.units[survivor].enemy_state;
                st.as_kafka_summon_frenzy = true;
                st.incoming_vulnerability_bp = st
                    .incoming_vulnerability_bp
                    .saturating_add(bloodshot_vuln_bp);
                st.speed_ratio_bonus_bp =
                    st.speed_ratio_bonus_bp.saturating_add(bloodshot_speed_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(owner),
                    Some(survivor),
                );
            }
        }
        self.as_kafka_refresh_dr(owner);
        self.as_boss_apply_direct_toughness_damage(actor, owner, toughness_dmg, false);
    }

    pub(super) fn as_kafka_resolve_reveal_turn(&mut self) {
        self.enemy_as_kafka_reveal_countdown = None;
        let Some(kafka) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2004014"))
        else {
            let allies: Vec<_> = self.allies().collect();
            for ally in allies {
                self.units[ally].as_kafka_suggestion = false;
            }
            return;
        };
        let suggested: Vec<_> = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0 && self.units[unit].as_kafka_suggestion)
            .collect();
        for ally in suggested {
            self.units[ally].as_kafka_suggestion = false;
            self.apply_debuff(
                kafka,
                ally,
                DebuffKind::Dominated {
                    damage_ratio_bp: 15_000,
                },
                0,
                1,
            );
        }
    }

    // ---- 2024016 弗有垂暮的不老仙 (AsImmortal*) ----

    pub(super) fn as_immortal_init_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "2022010", None);
        self.summon_specific_enemy(boss, "2022060", None);
        self.summon_specific_enemy(boss, "2022070", None);
        self.summon_specific_enemy(boss, "2022080", None);
        self.as_immortal_sync_steadfast(boss);
    }

    fn as_immortal_sync_steadfast(&mut self, boss: usize) {
        if self.units[boss].hp == 0 {
            return;
        }
        let (steadfast_dr_bp, broken_vuln_bp, p2_lieutenant_dr_bp) =
            match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AsImmortalDeer {
                        steadfast_dr_bp,
                        steadfast_broken_vuln_bp,
                        p2_lieutenant_dr_bp,
                        ..
                    } => (
                        steadfast_dr_bp,
                        steadfast_broken_vuln_bp,
                        p2_lieutenant_dr_bp,
                    ),
                    _ => return,
                },
                _ => return,
            };
        let broken = self.units[boss].enemy_state.as_immortal_steadfast_broken;
        let living_lieutenants = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && self.units[unit].enemy_state.as_immortal_lieutenant
            })
            .count() as u32;
        let base_dr = if broken { 0 } else { steadfast_dr_bp };
        let boss_dr = base_dr
            .saturating_add(living_lieutenants.saturating_mul(p2_lieutenant_dr_bp))
            .min(9_500);
        self.units[boss].enemy_state.damage_reduction_bp = boss_dr;

        // Sync Steadfast Safeguard DR / Broken Vulnerability to living summons.
        let summons: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            })
            .collect();
        for summon in summons {
            let st = &mut self.units[summon].enemy_state;
            if broken {
                st.damage_reduction_bp = 0;
                st.incoming_vulnerability_bp = broken_vuln_bp;
            } else {
                st.damage_reduction_bp = steadfast_dr_bp;
                st.incoming_vulnerability_bp = 0;
            }
        }
    }

    fn as_immortal_on_steadfast_broken(&mut self, actor: usize, boss: usize) {
        let (broken_vuln_bp, break_delay_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    steadfast_broken_vuln_bp,
                    steadfast_break_delay_bp,
                    ..
                } => (steadfast_broken_vuln_bp, steadfast_break_delay_bp),
                _ => return,
            },
            _ => return,
        };
        if !self.units[boss].enemy_state.as_immortal_steadfast_broken {
            self.units[boss].enemy_state.as_immortal_steadfast_broken = true;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_add(broken_vuln_bp);
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(actor),
                Some(boss),
            );
        }
        self.as_immortal_sync_steadfast(boss);
        if self.units[boss].hp > 0 && break_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(break_delay_bp));
            self.shift_gauge(actor, boss, delayed, false);
        }
        self.as_boss_trigger_team_break_reward(boss);
    }

    fn as_immortal_on_recover_from_break(&mut self, boss: usize) {
        let (stance_layers, broken_vuln_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    stance_layers,
                    steadfast_broken_vuln_bp,
                    ..
                } => (stance_layers, steadfast_broken_vuln_bp),
                _ => return,
            },
            _ => return,
        };
        self.units[boss].enemy_state.toughness_layers_remaining = stance_layers;
        if self.units[boss].enemy_state.as_immortal_steadfast_broken {
            self.units[boss].enemy_state.as_immortal_steadfast_broken = false;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
            self.emit(
                EventKind::StatusExpired(StatusKind::Vulnerability),
                Some(boss),
                Some(boss),
            );
        }
        self.as_immortal_sync_steadfast(boss);
    }

    fn as_immortal_on_phase_changed(&mut self, boss: usize, new_phase: u8) {
        let (stance_layers, broken_vuln_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    stance_layers,
                    steadfast_broken_vuln_bp,
                    ..
                } => (stance_layers, steadfast_broken_vuln_bp),
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].enemy_state.as_immortal_steadfast_broken {
            self.units[boss].enemy_state.as_immortal_steadfast_broken = false;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
        }
        {
            let st = &mut self.units[boss].enemy_state;
            st.toughness_layers_remaining = stance_layers;
            st.as_immortal_ultra_charge = 0;
            st.as_immortal_can_use_ultra = false;
            st.temp_defense_bonus_bp = 0;
            st.temp_defense_expires_after_turn = 0;
        }
        if new_phase >= 2 {
            // Clear Phase 1 summons without death penalty, summon Phase 2 Lieutenants + Twigs.
            let old_summons: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != boss
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.summon_owner == Some(boss)
                })
                .collect();
            for summon in old_summons {
                self.units[summon].enemy_state.summon_owner = None;
                self.units[summon].enemy_state.as_immortal_lieutenant = false;
                self.units[summon].hp = 0;
                self.units[summon].enemy_state.dormant_summon = true;
            }
            self.summon_specific_enemy(boss, "2023010", None);
            self.summon_specific_enemy(boss, "2023030", None);
            self.summon_specific_enemy(boss, "2022090", None);
            self.summon_specific_enemy(boss, "2022100", None);
            let boss_weaknesses = match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => kit.weakness,
                _ => [false; Element::COUNT],
            };
            let lieutenants: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != boss
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.summon_owner == Some(boss)
                        && (self.is_official_enemy_id(unit, "2023010")
                            || self.is_official_enemy_id(unit, "2023030"))
                })
                .collect();
            for lt in lieutenants {
                self.units[lt].enemy_state.as_immortal_lieutenant = true;
                // SkillP05 泄力: transfer boss weaknesses to Lieutenants.
                for (idx, &has_weak) in boss_weaknesses.iter().enumerate() {
                    if has_weak {
                        self.units[lt].enemy_state.dynamic_weaknesses[idx] = true;
                    }
                }
            }
        }
        self.as_immortal_sync_steadfast(boss);
    }

    fn as_immortal_on_fruit_twig_acted(&mut self) {
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2024016"))
        else {
            return;
        };
        if self.units[boss].enemy_state.boss_phase < 2 {
            return;
        }
        let ultra_charge_max = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    ultra_charge_max, ..
                } => ultra_charge_max,
                _ => return,
            },
            _ => return,
        };
        let charges = self.units[boss]
            .enemy_state
            .as_immortal_ultra_charge
            .saturating_add(1);
        self.units[boss].enemy_state.as_immortal_ultra_charge = charges;
        if charges >= ultra_charge_max {
            self.units[boss].enemy_state.as_immortal_can_use_ultra = true;
            self.advance(boss, 10_000);
        }
    }

    fn as_immortal_on_enemy_turn_start(&mut self, actor: usize) {
        if self.units[actor].hp == 0 || self.is_official_enemy_id(actor, "2024016") {
            return;
        }
        if self.is_official_enemy_id(actor, "2022090") {
            return;
        }
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2024016"))
        else {
            return;
        };
        let flower_alive = self
            .enemies()
            .any(|unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2022090"));
        if !flower_alive {
            return;
        }
        let aura_heal_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer { aura_heal_bp, .. } => aura_heal_bp,
                _ => return,
            },
            _ => return,
        };
        let heal = percentage_of(self.effective_max_hp(actor), aura_heal_bp).max(1);
        self.heal_unit(boss, actor, heal);
    }

    fn as_immortal_outrage_dr_bp(&self, actual_actor: usize, target: usize) -> u32 {
        if self.units[actual_actor].outrage_target.is_none()
            || self.is_official_enemy_id(target, "2022070")
        {
            return 0;
        }
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2024016"))
        else {
            return 0;
        };
        let wind_twig_alive = self
            .enemies()
            .any(|unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2022070"));
        if !wind_twig_alive {
            return 0;
        }
        match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    aura_outrage_dr_bp, ..
                } => aura_outrage_dr_bp,
                _ => 0,
            },
            _ => 0,
        }
    }

    fn as_immortal_on_enemy_hit_by_ally(&mut self, target: usize) {
        if self.units[target].hp == 0 || self.is_official_enemy_id(target, "2022080") {
            return;
        }
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2024016"))
        else {
            return;
        };
        let leaf_twig_alive = self
            .enemies()
            .any(|unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2022080"));
        if !leaf_twig_alive {
            return;
        }
        let aura_advance_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    aura_advance_bp, ..
                } => aura_advance_bp,
                _ => return,
            },
            _ => return,
        };
        if aura_advance_bp > 0 {
            self.advance(target, aura_advance_bp);
        }
    }

    fn as_immortal_on_summon_defeated(&mut self, actor: usize, dead_summon: usize) {
        let Some(owner) = self.units[dead_summon].enemy_state.summon_owner else {
            return;
        };
        if owner == dead_summon
            || self.units[owner].hp == 0
            || !self.is_official_enemy_id(owner, "2024016")
        {
            return;
        }
        let (min_tough, min_hp_bp, lt_tough, lt_hp_bp) = match &self.plan.units[owner].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsImmortalDeer {
                    minion_death_toughness_dmg,
                    minion_death_hp_bp,
                    lieutenant_death_toughness_dmg,
                    lieutenant_death_hp_bp,
                    ..
                } => (
                    minion_death_toughness_dmg,
                    minion_death_hp_bp,
                    lieutenant_death_toughness_dmg,
                    lieutenant_death_hp_bp,
                ),
                _ => return,
            },
            _ => return,
        };
        let is_lieutenant = self.units[dead_summon].enemy_state.as_immortal_lieutenant;
        self.units[dead_summon].enemy_state.as_immortal_lieutenant = false;

        // SkillP04 滋养之力: defeating a Twig grants killer +1 stack (+10% DMG dealt).
        let is_twig = self.is_official_enemy_id(dead_summon, "2022070")
            || self.is_official_enemy_id(dead_summon, "2022080")
            || self.is_official_enemy_id(dead_summon, "2022090")
            || self.is_official_enemy_id(dead_summon, "2022100");
        let killer = self.memosprite_owner(actor).unwrap_or(actor);
        if is_twig && self.allies().contains(&killer) && self.units[killer].hp > 0 {
            self.units[killer].as_immortal_nourish_stacks = self.units[killer]
                .as_immortal_nourish_stacks
                .saturating_add(1);
        }

        if is_lieutenant {
            // SkillP05 泄力: transfer Lieutenant weaknesses to boss and remaining Lieutenants.
            let dead_weaknesses = match &self.plan.units[dead_summon].kit {
                Kit::OfficialEnemy(kit) => kit.weakness,
                _ => [false; Element::COUNT],
            };
            for (idx, &has_weak) in dead_weaknesses.iter().enumerate() {
                if has_weak {
                    self.units[owner].enemy_state.dynamic_weaknesses[idx] = true;
                }
            }
            let other_lts: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != owner
                        && unit != dead_summon
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.as_immortal_lieutenant
                })
                .collect();
            for other_lt in other_lts {
                for (idx, &has_weak) in dead_weaknesses.iter().enumerate() {
                    if has_weak {
                        self.units[other_lt].enemy_state.dynamic_weaknesses[idx] = true;
                    }
                }
            }
        }

        let (tough_dmg, hp_bp) = if is_lieutenant {
            (lt_tough, lt_hp_bp)
        } else {
            (min_tough, min_hp_bp)
        };
        self.as_boss_apply_true_hp_damage(actor, owner, hp_bp);
        self.as_boss_apply_direct_toughness_damage(actor, owner, tough_dmg, false);

        // Immediately summon a replacement Twig if boss is still alive and in battle.
        if self.units[owner].hp > 0 && actor != owner {
            self.units[dead_summon].enemy_state.dormant_summon = true;
            const TWIGS: [&str; 4] = ["2022070", "2022080", "2022090", "2022100"];
            let start = self.units[owner].enemy_state.as_immortal_summon_cursor as usize;
            let before_living = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .count();
            for offset in 0..TWIGS.len() {
                let idx = (start + offset) % TWIGS.len();
                self.summon_specific_enemy(owner, TWIGS[idx], None);
                let after_living = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                if after_living > before_living {
                    self.units[owner].enemy_state.as_immortal_summon_cursor =
                        ((idx + 1) % TWIGS.len()) as u8;
                    break;
                }
            }
            self.as_immortal_sync_steadfast(owner);
        }
    }

    // ---- 2034014 雷奔云谲的恶狼主 (AsHoolay*) ----

    pub(super) fn as_hoolay_init_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "2032010", None);
        self.summon_specific_enemy(boss, "2032020", None);
        self.as_hoolay_refresh_dr(boss);
    }

    fn as_hoolay_refresh_dr(&mut self, boss: usize) {
        if self.units[boss].hp == 0 {
            return;
        }
        let (steadfast_dr_bp, rage_dr_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    steadfast_dr_bp,
                    rage_dr_bp,
                    ..
                } => (steadfast_dr_bp, rage_dr_bp),
                _ => return,
            },
            _ => return,
        };
        let mut remaining = 10_000_u32;
        if !self.units[boss].enemy_state.as_hoolay_steadfast_broken {
            remaining = remaining * 10_000_u32.saturating_sub(steadfast_dr_bp) / 10_000;
        }
        if self.units[boss].enemy_state.moon_rage {
            remaining = remaining * 10_000_u32.saturating_sub(rage_dr_bp) / 10_000;
        }
        self.units[boss].enemy_state.damage_reduction_bp = 10_000_u32.saturating_sub(remaining);
    }

    fn as_hoolay_on_enemy_attack(&mut self) {
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2034014"))
        else {
            return;
        };
        self.as_hoolay_add_bloodthirst(boss, 1);
    }

    fn as_hoolay_add_bloodthirst(&mut self, boss: usize, amount: u8) {
        if self.units[boss].hp == 0 || self.units[boss].enemy_state.moon_rage {
            return;
        }
        let (p1_thresh, p2_thresh, max_fury) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    p1_bloodthirst_threshold,
                    p2_bloodthirst_threshold,
                    max_fury,
                    ..
                } => (p1_bloodthirst_threshold, p2_bloodthirst_threshold, max_fury),
                _ => return,
            },
            _ => return,
        };
        let threshold = if self.units[boss].enemy_state.boss_phase >= 2 {
            p2_thresh
        } else {
            p1_thresh
        };
        let stacks = self.units[boss]
            .enemy_state
            .as_hoolay_bloodthirst
            .saturating_add(amount);
        self.units[boss].enemy_state.as_hoolay_bloodthirst = stacks;
        if stacks >= threshold {
            let st = &mut self.units[boss].enemy_state;
            st.as_hoolay_bloodthirst = 0;
            st.moon_rage = true;
            st.toughness_locked = false;
            st.as_hoolay_fury = max_fury;
            st.ai_flag = 0; // Immediate next action: Skill08 孤战
            self.as_hoolay_refresh_dr(boss);
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(boss),
                Some(boss),
            );
            self.advance(boss, 10_000);
        }
    }

    fn as_hoolay_enter_solo_duel(&mut self, boss: usize, element: Element, multiplier_bp: u32) {
        let (duel_dmg_bp, fervor_dmg_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    duel_damage_bonus_bp,
                    fervor_dmg_bp_per_surge,
                    ..
                } => (duel_damage_bonus_bp, fervor_dmg_bp_per_surge),
                _ => return,
            },
            _ => return,
        };
        // Pick living ally with highest base attack (deterministic champion selection).
        let Some(duelist) = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0 && !self.units[unit].departed)
            .max_by_key(|&unit| self.plan.units[unit].stats.attack)
        else {
            return;
        };
        // Compute Back Against the Wall (背水一战) HP & ATK bonuses from party total.
        let (party_hp, party_atk) = self
            .allies()
            .filter(|&unit| unit != duelist && self.units[unit].hp > 0)
            .fold((0_u32, 0_u32), |(hp, atk), unit| {
                (
                    hp.saturating_add(self.plan.units[unit].stats.hp / 2),
                    atk.saturating_add(self.plan.units[unit].stats.attack / 2),
                )
            });
        self.units[duelist].as_hoolay_duel_hp_bonus = party_hp;
        self.units[duelist].as_hoolay_duel_atk_bonus = party_atk;
        if party_hp > 0 {
            self.heal_unit(boss, duelist, party_hp);
        }
        // Grant permanent Battle Fervor (战血激昂) equal to Blood Surge stacks.
        let surge_stacks = self.units[duelist].as_hoolay_blood_surge_stacks;
        if surge_stacks > 0 && fervor_dmg_bp > 0 {
            self.units[duelist].as_hoolay_battle_fervor_stacks = self.units[duelist]
                .as_hoolay_battle_fervor_stacks
                .saturating_add(surge_stacks);
        }
        // Restore 2 Skill Points for the team.
        self.skill_points = self
            .skill_points
            .saturating_add(2)
            .min(crate::fixture::SKILL_POINT_CAP);
        // Depart all other living allies and all other living enemies.
        let other_allies: Vec<_> = self
            .allies()
            .filter(|&unit| unit != duelist && self.units[unit].hp > 0)
            .collect();
        for other in other_allies {
            self.units[other].departed = true;
        }
        let other_enemies: Vec<_> = self
            .enemies()
            .filter(|&unit| unit != boss && self.units[unit].hp > 0)
            .collect();
        for other in other_enemies {
            self.units[other].departed = true;
        }
        let st = &mut self.units[boss].enemy_state;
        st.as_hoolay_duel_ally = Some(duelist);
        st.enhanced_damage_bonus_bp = duel_dmg_bp;
        // Deal Solo Duel Thunder damage to the chosen duelist.
        self.resolve_official_enemy_ratio_split_single(
            boss,
            duelist,
            element,
            &[10_000],
            multiplier_bp,
            0,
            None,
        );
    }

    fn as_hoolay_end_solo_duel(&mut self, boss: usize) {
        let prev_duelist = self.units[boss].enemy_state.as_hoolay_duel_ally.take();
        self.units[boss].enemy_state.enhanced_damage_bonus_bp = 0;
        if let Some(duelist) = prev_duelist {
            self.units[duelist].as_hoolay_duel_hp_bonus = 0;
            self.units[duelist].as_hoolay_duel_atk_bonus = 0;
            let max_hp = self.effective_max_hp(duelist);
            if self.units[duelist].hp > max_hp {
                self.units[duelist].hp = max_hp;
            }
        }
        // Restore all departed allies & enemies and clear Blood Surge stacks.
        let allies: Vec<_> = self.allies().collect();
        for ally in allies {
            self.units[ally].as_hoolay_blood_surge_stacks = 0;
            if self.units[ally].hp > 0 {
                self.units[ally].departed = false;
            }
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp > 0 {
                self.units[enemy].departed = false;
            }
        }
    }

    fn as_hoolay_exit_moon_rage(&mut self, boss: usize) {
        let was_raging = self.units[boss].enemy_state.moon_rage;
        self.as_hoolay_end_solo_duel(boss);
        let st = &mut self.units[boss].enemy_state;
        st.moon_rage = false;
        st.as_hoolay_fury = 0;
        st.ai_flag = 1;
        if !st.as_hoolay_steadfast_broken {
            st.toughness_locked = true;
        }
        self.as_hoolay_refresh_dr(boss);
        if was_raging {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(boss),
                Some(boss),
            );
        }
    }

    fn as_hoolay_on_turn_end(&mut self, boss: usize) {
        if !self.units[boss].enemy_state.moon_rage {
            return;
        }
        let remaining = self.units[boss]
            .enemy_state
            .as_hoolay_fury
            .saturating_sub(1);
        self.units[boss].enemy_state.as_hoolay_fury = remaining;
        if remaining == 0 {
            self.as_hoolay_exit_moon_rage(boss);
        }
    }

    fn as_hoolay_on_enemy_hit_by_ally(&mut self, actor: usize, target: usize) {
        if !self.is_official_enemy_id(target, "2034014") || self.units[target].hp == 0 {
            return;
        }
        let actual_actor = self.memosprite_owner(actor).unwrap_or(actor);
        if self.units[target].enemy_state.as_hoolay_duel_ally != Some(actual_actor) {
            return;
        }
        let surge_stacks = self.units[actual_actor].as_hoolay_blood_surge_stacks;
        if surge_stacks == 0 {
            return;
        }
        let (tough_per_surge, heal_bp_per_surge) = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    duel_toughness_per_surge,
                    duel_heal_bp_per_surge,
                    ..
                } => (duel_toughness_per_surge, duel_heal_bp_per_surge),
                _ => return,
            },
            _ => return,
        };
        let extra_tough = tough_per_surge.saturating_mul(u16::from(surge_stacks));
        if extra_tough > 0 {
            self.as_boss_apply_direct_toughness_damage(actor, target, extra_tough, false);
        }
        let heal_bp = heal_bp_per_surge.saturating_mul(u32::from(surge_stacks));
        if heal_bp > 0 && self.units[actual_actor].hp > 0 {
            let heal = percentage_of(self.effective_max_hp(actual_actor), heal_bp).max(1);
            self.heal_unit(actual_actor, actual_actor, heal);
        }
    }

    fn as_hoolay_on_steadfast_broken(&mut self, actor: usize, boss: usize) {
        let (broken_vuln_bp, break_delay_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    steadfast_broken_vuln_bp,
                    steadfast_break_delay_bp,
                    ..
                } => (steadfast_broken_vuln_bp, steadfast_break_delay_bp),
                _ => return,
            },
            _ => return,
        };
        if !self.units[boss].enemy_state.as_hoolay_steadfast_broken {
            self.units[boss].enemy_state.as_hoolay_steadfast_broken = true;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_add(broken_vuln_bp);
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(actor),
                Some(boss),
            );
        }
        // Breaking AsHoolay immediately exits Moon Rage & Solo Duel.
        self.as_hoolay_exit_moon_rage(boss);
        if self.units[boss].hp > 0 && break_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(break_delay_bp));
            self.shift_gauge(actor, boss, delayed, false);
        }
        self.as_boss_trigger_team_break_reward(boss);
    }

    fn as_hoolay_on_recover_from_break(&mut self, boss: usize) {
        let broken_vuln_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    steadfast_broken_vuln_bp,
                    ..
                } => steadfast_broken_vuln_bp,
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].enemy_state.as_hoolay_steadfast_broken {
            self.units[boss].enemy_state.as_hoolay_steadfast_broken = false;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
            self.emit(
                EventKind::StatusExpired(StatusKind::Vulnerability),
                Some(boss),
                Some(boss),
            );
        }
        if !self.units[boss].enemy_state.moon_rage {
            self.units[boss].enemy_state.toughness_locked = true;
        }
        self.as_hoolay_refresh_dr(boss);
    }

    fn as_hoolay_on_phase_changed(&mut self, boss: usize, new_phase: u8) {
        let broken_vuln_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    steadfast_broken_vuln_bp,
                    ..
                } => steadfast_broken_vuln_bp,
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].enemy_state.as_hoolay_steadfast_broken {
            self.units[boss].enemy_state.as_hoolay_steadfast_broken = false;
            self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                .enemy_state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
        }
        self.as_hoolay_exit_moon_rage(boss);
        self.units[boss].enemy_state.as_hoolay_bloodthirst = 0;
        self.units[boss].enemy_state.toughness_locked = true;
        if new_phase >= 2 {
            let living_enemies = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .count();
            if living_enemies < 5 {
                self.summon_specific_enemy(boss, "2032010", None);
                self.summon_specific_enemy(boss, "2032020", None);
            }
        }
        self.as_hoolay_refresh_dr(boss);
    }

    fn as_hoolay_on_ally_defeated(&mut self, dead_ally: usize) {
        let boss = self.enemies().find(|&unit| {
            self.units[unit].hp > 0
                && self.is_official_enemy_id(unit, "2034014")
                && self.units[unit].enemy_state.as_hoolay_duel_ally == Some(dead_ally)
        });
        if let Some(boss) = boss {
            self.as_hoolay_exit_moon_rage(boss);
        }
    }

    fn as_hoolay_on_non_boss_enemy_defeated(&mut self, actor: usize, dead_enemy: usize) {
        if self.is_official_enemy_id(dead_enemy, "2034014") {
            return;
        }
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "2034014"))
        else {
            return;
        };
        let (tough_dmg, hp_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsHoolayAlpha {
                    wolf_death_toughness_dmg,
                    wolf_death_hp_bp,
                    ..
                } => (wolf_death_toughness_dmg, wolf_death_hp_bp),
                _ => return,
            },
            _ => return,
        };
        // Grant all living allies +1 Blood Surge (血涌).
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for ally in allies {
            self.units[ally].as_hoolay_blood_surge_stacks = self.units[ally]
                .as_hoolay_blood_surge_stacks
                .saturating_add(1);
        }
        // Deal HP & Toughness damage to AsHoolay (bypasses pre-MoonRage toughness lock).
        self.as_boss_apply_true_hp_damage(actor, boss, hp_bp);
        self.as_boss_apply_direct_toughness_damage(actor, boss, tough_dmg, true);
        if self.units[boss].hp > 0 {
            self.units[dead_enemy].enemy_state.dormant_summon = true;
            // Re-summon a Borisin wolf (alternating 2032010 / 2032020).
            let cursor = self.units[boss].enemy_state.as_hoolay_summon_cursor;
            self.units[boss].enemy_state.as_hoolay_summon_cursor = cursor.wrapping_add(1);
            let wolf_id = if cursor.is_multiple_of(2) {
                "2032010"
            } else {
                "2032020"
            };
            self.summon_specific_enemy(boss, wolf_id, None);
            // Grant +1 Bloodthirst to AsHoolay.
            self.as_hoolay_add_bloodthirst(boss, 1);
        }
    }

    // ---- Batch 34: 2035012 业火焚心的影将军 (AS Feixiao) ----

    pub(super) fn init_as_feixiao_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "2032042", None);
        self.summon_specific_enemy(boss, "2032052", None);
        self.summon_specific_enemy(boss, "2032062", None);
    }

    pub(super) fn as_feixiao_on_cursed_ally_action(&mut self, actor: usize) {
        self.units[actor].as_feixiao_wolf_bloodlust = self.units[actor]
            .as_feixiao_wolf_bloodlust
            .saturating_add(1);
        self.units[actor].as_feixiao_cursed_turns =
            self.units[actor].as_feixiao_cursed_turns.saturating_sub(1);
        if self.units[actor].as_feixiao_wolf_bloodlust >= 2
            || self.units[actor].as_feixiao_cursed_turns == 0
        {
            self.units[actor].as_feixiao_cursed_turns = 0;
            self.units[actor].as_feixiao_wolf_bloodlust = 0;
            // 【吞天】: advance all alive allies by 100% and clear curse.
            let allies: Vec<_> = self
                .allies()
                .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
                .collect();
            for ally in allies {
                self.shift_gauge(actor, ally, 0, true);
            }
        }
    }

    fn as_feixiao_enhance_resonate(&mut self, actor: usize, delay_ratio_bp: u32) {
        self.units[actor].enemy_state.extra_action_enabled = true;
        self.units[actor].enemy_state.next_turn_delay_ratio_bp = Some(delay_ratio_bp);
        let cursor = self.units[actor].enemy_state.as_feixiao_resonance_cursor % 3;
        self.units[actor].enemy_state.as_feixiao_resonance_cursor = (cursor + 1) % 3;
        let part_id = match cursor {
            0 => "2032042",
            1 => "2032052",
            _ => "2032062",
        };
        if let Some(part) = self.enemies().find(|&u| {
            u != actor
                && self.units[u].hp > 0
                && self.units[u].enemy_state.summon_owner == Some(actor)
                && self.is_official_enemy_id(u, part_id)
        }) {
            let max_t = self.plan.units[part].kit.max_toughness();
            if self.units[part].toughness < max_t {
                self.set_toughness(actor, part, max_t);
            }
            self.units[part].enemy_state.as_feixiao_part_resonant = true;
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(part),
            );
        }
    }

    fn as_feixiao_charge_all_parts(&mut self, actor: usize, delay_ratio_bp: u32) {
        self.units[actor].enemy_state.as_feixiao_charging = true;
        self.units[actor].enemy_state.extra_action_enabled = false;
        self.units[actor].enemy_state.next_turn_delay_ratio_bp = Some(delay_ratio_bp);
        let parts: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != actor
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(actor)
            })
            .collect();
        for part in parts {
            let max_t = self.plan.units[part].kit.max_toughness();
            if self.units[part].toughness < max_t {
                self.set_toughness(actor, part, max_t);
            }
            self.units[part].enemy_state.as_feixiao_part_resonant = true;
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(part),
            );
        }
    }

    fn as_feixiao_tempest_ultimate(
        &mut self,
        actor: usize,
        element: Element,
        base_multiplier_bp: u32,
        per_part_multiplier_bp: u32,
        sp_hit_milli: u32,
    ) {
        self.units[actor].enemy_state.as_feixiao_charging = false;
        self.units[actor].enemy_state.extra_action_enabled = false;
        let parts: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != actor
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(actor)
            })
            .collect();
        let mut unbroken_count = 0_u32;
        let mut head_unbroken = false;
        let mut tail_unbroken = false;
        for &part in &parts {
            if self.units[part].toughness > 0 {
                unbroken_count = unbroken_count.saturating_add(1);
                if self.is_official_enemy_id(part, "2032042") {
                    head_unbroken = true;
                } else if self.is_official_enemy_id(part, "2032062") {
                    tail_unbroken = true;
                }
            }
            self.units[part].enemy_state.as_feixiao_part_resonant = false;
        }
        let total_mult_bp = base_multiplier_bp
            .saturating_add(per_part_multiplier_bp.saturating_mul(unbroken_count));
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let targets: Vec<_> = allies
            .iter()
            .map(|&unit| (unit, total_mult_bp, sp_hit_milli))
            .collect();
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
            for &ally in &allies {
                if self.units[ally].hp == 0 {
                    continue;
                }
                if head_unbroken {
                    self.apply_debuff(actor, ally, DebuffKind::Outrage, 0, 1);
                }
                if tail_unbroken {
                    self.apply_debuff(actor, ally, DebuffKind::Weaken, 2_000, 2);
                }
            }
        }
    }

    fn as_feixiao_wolf_curse(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    ) {
        self.units[actor].enemy_state.as_feixiao_skill09_prepare = false;
        self.units[actor].enemy_state.extra_action_enabled = false;
        if let Some(target) = self.select_official_enemy_target(actor) {
            self.resolve_official_enemy_single_hit(
                actor,
                target,
                element,
                multiplier_bp,
                sp_hit_milli,
                None,
            );
            if self.units[target].hp > 0 {
                self.units[target].as_feixiao_cursed_turns = 2;
                self.units[target].as_feixiao_wolf_bloodlust = 0;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn as_feixiao_part_attack(
        &mut self,
        actor: usize,
        part_kind: u8,
        element: Element,
        normal_mult_bp: u32,
        resonant_mult_bp: u32,
        blast: bool,
        sp_hit_milli: u32,
    ) {
        let resonant = self.units[actor].enemy_state.as_feixiao_part_resonant;
        self.units[actor].enemy_state.as_feixiao_part_resonant = false;
        let mult_bp = if resonant {
            resonant_mult_bp
        } else {
            normal_mult_bp
        };
        let on_hit = if resonant {
            match part_kind {
                0 => Some(EnemyOnHit::Outrage {
                    base_chance_bp: 10_000,
                    turns: 1,
                }),
                2 => Some(EnemyOnHit::Debuff {
                    kind: EnemyDebuffKind::Weaken,
                    base_chance_bp: 10_000,
                    magnitude_bp: 2_000,
                    turns: 2,
                }),
                _ => None,
            }
        } else {
            None
        };
        if blast {
            if let Some(primary) = self.select_official_enemy_target(actor) {
                let adj_mult_bp = mult_bp / 2;
                let targets = self.blast_enemy_targets(
                    primary,
                    mult_bp,
                    adj_mult_bp,
                    sp_hit_milli,
                    sp_hit_milli,
                );
                self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, on_hit);
            }
        } else {
            let allies: Vec<_> = self
                .allies()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect();
            let targets: Vec<_> = allies
                .iter()
                .map(|&unit| (unit, mult_bp, sp_hit_milli))
                .collect();
            if let Some(&(primary, _, _)) = targets.first() {
                self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, on_hit);
            }
        }
    }

    fn as_feixiao_on_boss_broken(
        &mut self,
        actor: usize,
        boss: usize,
        broken_vuln_bp: u32,
        break_delay_bp: u32,
        break_heal_bp: u32,
    ) {
        {
            let state = &mut self.units[boss].enemy_state;
            state.damage_reduction_bp = 0;
            state.as_feixiao_charging = false;
            if !state.as_feixiao_broken_vuln_active {
                state.as_feixiao_broken_vuln_active = true;
                state.incoming_vulnerability_bp = state
                    .incoming_vulnerability_bp
                    .saturating_add(broken_vuln_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::Vulnerability),
                    Some(actor),
                    Some(boss),
                );
            }
        }
        if self.units[boss].hp > 0 && break_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(u16::try_from(break_delay_bp).unwrap_or(3_500)));
            self.shift_gauge(actor, boss, delayed, false);
        }
        // Break all alive parts when Boss is broken.
        let parts: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != boss
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(boss)
            })
            .collect();
        for part in parts {
            self.units[part].enemy_state.as_feixiao_part_resonant = false;
            if self.units[part].toughness > 0 {
                self.set_toughness(actor, part, 0);
            }
        }
        // Apocalyptic Shadow Steadfast Safeguard break reward: cleanse control, heal, 100% advance.
        let allies: Vec<_> = self
            .allies()
            .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
            .collect();
        for ally in allies {
            self.cleanse_control(actor, ally);
            let heal = percentage_of(self.effective_max_hp(ally), break_heal_bp);
            if heal > 0 {
                self.heal_unit(actor, ally, heal);
            }
            self.shift_gauge(actor, ally, 0, true);
        }
    }

    fn as_feixiao_on_part_broken(&mut self, actor: usize, part: usize) {
        let was_resonant = self.units[part].enemy_state.as_feixiao_part_resonant;
        self.units[part].enemy_state.as_feixiao_part_resonant = false;
        let Some(boss) = self.units[part].enemy_state.summon_owner else {
            return;
        };
        if self.units[boss].hp == 0 {
            return;
        }
        let (part_break_toughness, resonance_break_advance_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsFeixiaoShadowGeneral {
                    part_break_toughness,
                    resonance_break_advance_bp,
                    ..
                } => (part_break_toughness, resonance_break_advance_bp),
                _ => return,
            },
            _ => return,
        };
        if was_resonant && resonance_break_advance_bp > 0 {
            let delta = gauge_for(u16::try_from(resonance_break_advance_bp).unwrap_or(1_000));
            let allies: Vec<_> = self
                .allies()
                .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
                .collect();
            for ally in allies {
                let next_gauge = self.units[ally].gauge_quanta.saturating_sub(delta);
                self.shift_gauge(actor, ally, next_gauge, true);
            }
        }
        if self.units[boss].toughness > 0 && !self.units[boss].enemy_state.toughness_locked {
            let next_t = self.units[boss]
                .toughness
                .saturating_sub(part_break_toughness);
            self.set_toughness(actor, boss, next_t);
            if next_t == 0 {
                self.on_enemy_weakness_broken(actor, boss);
            }
        }
    }

    // ---- Batch 34: 8015022 乘间抵隙的煽动者 (AS Instigator / Phantylia) ----

    pub(super) fn init_as_instigator_wave(&mut self, _boss: usize) {}

    fn as_instigator_recompute_lotus_dr(&mut self, boss: usize) {
        if self.units[boss].hp == 0 {
            return;
        }
        let (unbroken_dr_bp, lotus_dr_per_unit_bp, max_lotus_dr_count) =
            match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AsInstigatorPhantylia {
                        unbroken_dr_bp,
                        lotus_dr_per_unit_bp,
                        max_lotus_dr_count,
                        ..
                    } => (unbroken_dr_bp, lotus_dr_per_unit_bp, max_lotus_dr_count),
                    _ => return,
                },
                _ => return,
            };
        let alive_lotuses = self
            .enemies()
            .filter(|&u| {
                u != boss
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(boss)
            })
            .count();
        let capped = u32::try_from(alive_lotuses)
            .unwrap_or(u32::from(max_lotus_dr_count))
            .min(u32::from(max_lotus_dr_count));
        let lotus_dr = lotus_dr_per_unit_bp.saturating_mul(capped);
        self.units[boss].enemy_state.as_instigator_lotus_dr_bp = lotus_dr;
        if self.units[boss].toughness > 0 {
            self.units[boss].enemy_state.damage_reduction_bp =
                unbroken_dr_bp.saturating_add(lotus_dr).min(9_000);
        }
    }

    fn as_instigator_summon_lotuses(&mut self, actor: usize, phase2: bool) {
        let abundance_id = if phase2 { "8012205" } else { "8012204" };
        self.summon_specific_enemy(actor, abundance_id, None);
        self.summon_specific_enemy(actor, abundance_id, None);
        self.summon_specific_enemy(actor, "8012214", None);
        self.summon_specific_enemy(actor, "8012214", None);
        if phase2 {
            self.units[actor].enemy_state.as_instigator_summon_times = self.units[actor]
                .enemy_state
                .as_instigator_summon_times
                .saturating_add(1);
        }
        // 【移花接木】: Boss enters Toughness Protection until any Lotus is defeated.
        self.units[actor].enemy_state.toughness_locked = true;
        self.as_instigator_recompute_lotus_dr(actor);
    }

    fn as_instigator_single_delay_trigger(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        delay_bp: u16,
        trigger_destruction: bool,
    ) {
        if let Some(target) = self.select_official_enemy_target(actor) {
            self.resolve_official_enemy_single_hit(
                actor,
                target,
                element,
                multiplier_bp,
                sp_hit_milli,
                Some(EnemyOnHit::ActionDelay {
                    base_chance_bp: 10_000,
                    delay_bp,
                }),
            );
            let lotuses: Vec<_> = self
                .enemies()
                .filter(|&u| {
                    u != actor
                        && self.units[u].hp > 0
                        && self.units[u].toughness > 0
                        && self.units[u].enemy_state.summon_owner == Some(actor)
                        && if trigger_destruction {
                            self.is_official_enemy_id(u, "8012214")
                        } else {
                            self.is_official_enemy_id(u, "8012204")
                                || self.is_official_enemy_id(u, "8012205")
                        }
                })
                .collect();
            for lotus in lotuses {
                if self.units[target].hp == 0 {
                    break;
                }
                if trigger_destruction {
                    self.apply_prana_siphon(lotus, target, 2_500, 2);
                } else {
                    self.units[target].energy_milli =
                        self.units[target].energy_milli.saturating_sub(5_000);
                }
            }
        }
    }

    fn as_instigator_phase2_all_delay_trigger(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        delay_bp: u16,
    ) {
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let targets: Vec<_> = allies
            .iter()
            .map(|&unit| (unit, multiplier_bp, 0))
            .collect();
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(
                actor,
                primary,
                &targets,
                element,
                Some(EnemyOnHit::ActionDelay {
                    base_chance_bp: 10_000,
                    delay_bp,
                }),
            );
            let lotuses: Vec<_> = self
                .enemies()
                .filter(|&u| {
                    u != actor
                        && self.units[u].hp > 0
                        && self.units[u].toughness > 0
                        && self.units[u].enemy_state.summon_owner == Some(actor)
                })
                .collect();
            for lotus in lotuses {
                if self.is_official_enemy_id(lotus, "8012214") {
                    if let Some(t) = self.select_official_enemy_target(lotus) {
                        self.apply_prana_siphon(lotus, t, 2_500, 2);
                    }
                } else if let Some(t) = self.select_official_enemy_target(lotus) {
                    self.units[t].energy_milli = self.units[t].energy_milli.saturating_sub(5_000);
                }
            }
        }
    }

    fn as_instigator_lock_allies(&mut self, actor: usize) {
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let has_lotus = self.enemies().any(|u| {
            u != actor
                && self.units[u].hp > 0
                && self.units[u].enemy_state.summon_owner == Some(actor)
        });
        if has_lotus && !allies.is_empty() {
            self.units[actor].enemy_state.multi_locked_targets = allies;
            self.units[actor].enemy_state.as_instigator_lotus_charge = true;
        }
    }

    fn as_instigator_calamity_ultimate(
        &mut self,
        actor: usize,
        element: Element,
        low_mult_bp: u32,
        high_mult_bp: u32,
        sp_hit_milli: u32,
    ) {
        let locked: Vec<_> = self.units[actor]
            .enemy_state
            .multi_locked_targets
            .iter()
            .copied()
            .filter(|&u| self.can_enemy_target(u))
            .collect();
        self.units[actor].enemy_state.multi_locked_targets.clear();
        self.units[actor].enemy_state.as_instigator_lotus_charge = false;
        let targets_list = if locked.is_empty() {
            self.allies()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect::<Vec<_>>()
        } else {
            locked
        };
        let mult_bp = if targets_list.len() >= 3 {
            high_mult_bp
        } else {
            low_mult_bp
        };
        let targets: Vec<_> = targets_list
            .iter()
            .map(|&unit| (unit, mult_bp, sp_hit_milli))
            .collect();
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
        }
    }

    fn as_instigator_abundance_lotus_act(
        &mut self,
        actor: usize,
        energy_drain_milli: u32,
        phase2: bool,
    ) {
        if phase2
            && let Some(boss) = self.units[actor].enemy_state.summon_owner
            && self.units[boss].hp > 0
            && self.units[boss].enemy_state.as_instigator_lotus_charge
        {
            self.as_instigator_calamity_ultimate(boss, Element::Imaginary, 55_000, 60_000, 30_000);
            return;
        }
        if let Some(target) = self.select_official_enemy_target(actor) {
            self.units[target].energy_milli = self.units[target]
                .energy_milli
                .saturating_sub(energy_drain_milli);
        }
    }

    fn as_instigator_destruction_lotus_act(
        &mut self,
        actor: usize,
        prana_bp: u32,
        prana_turns: u32,
        base_chance_bp: u32,
        sp_hit_milli: u32,
    ) {
        if let Some(boss) = self.units[actor].enemy_state.summon_owner
            && self.units[boss].hp > 0
            && self.units[boss].enemy_state.as_instigator_lotus_charge
        {
            self.as_instigator_calamity_ultimate(boss, Element::Imaginary, 55_000, 60_000, 30_000);
            return;
        }
        if let Some(target) = self.select_official_enemy_target(actor) {
            if sp_hit_milli > 0 {
                self.gain_energy(actor, target, sp_hit_milli);
            }
            if self.roll_effect(actor, target, base_chance_bp) {
                self.apply_prana_siphon(actor, target, prana_bp, prana_turns);
            }
        }
    }

    fn as_instigator_on_boss_broken(
        &mut self,
        actor: usize,
        boss: usize,
        broken_vuln_bp: u32,
        break_delay_bp: u32,
        break_heal_bp: u32,
    ) {
        {
            let state = &mut self.units[boss].enemy_state;
            state.damage_reduction_bp = 0;
            state.as_instigator_lotus_charge = false;
            state.multi_locked_targets.clear();
            if !state.as_instigator_broken_vuln_active {
                state.as_instigator_broken_vuln_active = true;
                state.incoming_vulnerability_bp = state
                    .incoming_vulnerability_bp
                    .saturating_add(broken_vuln_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::Vulnerability),
                    Some(actor),
                    Some(boss),
                );
            }
        }
        if self.units[boss].hp > 0 && break_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(u16::try_from(break_delay_bp).unwrap_or(5_000)));
            self.shift_gauge(actor, boss, delayed, false);
        }
        // Breaking Boss immediately breaks all alive Lotuses.
        let lotuses: Vec<_> = self
            .enemies()
            .filter(|&u| {
                u != boss
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(boss)
            })
            .collect();
        for lotus in lotuses {
            if self.units[lotus].toughness > 0 {
                self.set_toughness(actor, lotus, 0);
                self.on_enemy_weakness_broken(actor, lotus);
            }
        }
        // Apocalyptic Shadow Steadfast Safeguard break reward: cleanse control, heal, 100% advance.
        let allies: Vec<_> = self
            .allies()
            .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
            .collect();
        for ally in allies {
            self.cleanse_control(actor, ally);
            let heal = percentage_of(self.effective_max_hp(ally), break_heal_bp);
            if heal > 0 {
                self.heal_unit(actor, ally, heal);
            }
            self.shift_gauge(actor, ally, 0, true);
        }
    }

    fn as_instigator_on_lotus_defeated(&mut self, actor: usize, lotus: usize) {
        let Some(boss) = self.units[lotus].enemy_state.summon_owner else {
            return;
        };
        if self.units[boss].hp == 0 {
            return;
        }
        // 【移花接木】: Defeating any Lotus removes Toughness Protection on Boss.
        self.units[boss].enemy_state.toughness_locked = false;
        self.as_instigator_recompute_lotus_dr(boss);
        // If all Lotuses are defeated, cancel pending 【空劫】 charge.
        let any_lotus_alive = self.enemies().any(|u| {
            u != boss
                && self.units[u].hp > 0
                && self.units[u].enemy_state.summon_owner == Some(boss)
        });
        if !any_lotus_alive {
            self.units[boss].enemy_state.as_instigator_lotus_charge = false;
            self.units[boss].enemy_state.multi_locked_targets.clear();
        }
        let (abundance_max_stacks, destruction_max_stacks) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsInstigatorPhantylia {
                    abundance_max_stacks,
                    destruction_max_stacks,
                    ..
                } => (abundance_max_stacks, destruction_max_stacks),
                _ => return,
            },
            _ => return,
        };
        let passive = match &self.plan.units[lotus].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => return,
        };
        let (boss_hp_bp, boss_toughness) = match passive {
            EnemyPassiveKind::AsInstigatorAbundanceLotus {
                death_boss_hp_bp,
                death_boss_toughness,
                death_team_energy_milli,
                ..
            } => {
                // 【丰饶增益】: +1 stack if team has not locked into 【毁灭增益】.
                if self.as_instigator_destruction_stacks == 0 {
                    self.as_instigator_abundance_stacks = self
                        .as_instigator_abundance_stacks
                        .saturating_add(1)
                        .min(abundance_max_stacks);
                }
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
                    .collect();
                for ally in allies {
                    self.gain_energy(actor, ally, death_team_energy_milli);
                }
                (death_boss_hp_bp, death_boss_toughness)
            }
            EnemyPassiveKind::AsInstigatorDestructionLotus {
                death_boss_hp_bp,
                death_boss_toughness,
                death_team_heal_bp,
                ..
            } => {
                // 【毁灭增益】: +1 stack if team has not locked into 【丰饶增益】.
                if self.as_instigator_abundance_stacks == 0 {
                    self.as_instigator_destruction_stacks = self
                        .as_instigator_destruction_stacks
                        .saturating_add(1)
                        .min(destruction_max_stacks);
                }
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
                    .collect();
                for ally in allies {
                    while self.dispel_one(actor, ally) {}
                    let heal = percentage_of(self.effective_max_hp(ally), death_team_heal_bp);
                    if heal > 0 {
                        self.heal_unit(actor, ally, heal);
                    }
                }
                (death_boss_hp_bp, death_boss_toughness)
            }
            _ => return,
        };
        // Deal fixed HP damage and toughness damage to Boss.
        let fixed_dmg = percentage_of(self.effective_max_hp(boss), boss_hp_bp).max(1);
        let before = self.units[boss].hp;
        let after = before.saturating_sub(fixed_dmg);
        self.units[boss].hp = after;
        self.enemy_hp_lost = self.enemy_hp_lost.saturating_add(before - after);
        self.emit(
            EventKind::Damage {
                kind: DamageKind::Additional,
                amount: fixed_dmg,
                hp_loss: before - after,
                absorbed: 0,
                critical: false,
            },
            Some(actor),
            Some(boss),
        );
        if after == 0 && !self.try_boss_phase_transition(boss) {
            self.confirm_defeat(actor, boss);
            return;
        }
        if self.units[boss].hp > 0
            && self.units[boss].toughness > 0
            && !self.units[boss].enemy_state.toughness_locked
        {
            let next_t = self.units[boss].toughness.saturating_sub(boss_toughness);
            self.set_toughness(actor, boss, next_t);
            if next_t == 0 {
                self.on_enemy_weakness_broken(actor, boss);
            }
        }
    }
}

fn combine_damage_factors(first_bp: u32, second_bp: u32) -> u32 {
    (u64::from(first_bp) * u64::from(second_bp) / 10_000).min(u64::from(u32::MAX)) as u32
}

fn saturating_stat(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

pub(super) fn gauge_for(basis_points: u16) -> u64 {
    GAUGE_FULL / 10_000 * u64::from(basis_points)
}
