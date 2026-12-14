//! Follow-up queueing, resolution, nested skills, and attack notifications.

use crate::Action;
use crate::DamageKind;
use crate::EventKind;
use crate::battle::Battle;
use crate::battle::NestedSkill;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::FollowUp;
use crate::battle::resolve::FollowUpAttack;
use crate::battle::resolve::FollowUpBounces;
use crate::battle::resolve::FollowUpTargets;
use crate::battle::resolve::Hit;
use crate::battle::resolve::JointFollowUpAttack;
use crate::battle::resolve::PendingAttack;
use crate::fixture::Ability;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn follow_up(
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

    pub(in crate::battle) fn follow_up_single(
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

    pub(in crate::battle) fn queue_special_follow_up(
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

    pub(in crate::battle) fn has_pending_special_follow_up(&self, actor: usize) -> bool {
        self.pending_follow_ups.iter().any(|pending| {
            matches!(pending, PendingAttack::FollowUp(queued)
                if queued.actor == actor && matches!(queued.targets, FollowUpTargets::Special))
        })
    }

    /// Hit the original target and its neighbors while the primary target is still living.
    pub(in crate::battle) fn follow_up_blast(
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
    pub(in crate::battle) fn follow_up_random(
        &mut self,
        actor: usize,
        origin: Action,
        hit_count: u8,
        attack: FollowUpAttack,
    ) {
        self.follow_up_random_blast(actor, origin, hit_count, None, attack);
    }

    /// Each bounce resolves primary damage and then optional adjacent damage with no toughness.
    pub(in crate::battle) fn follow_up_random_blast(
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

    pub(in crate::battle) fn follow_up_bouncing_from(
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

    pub(in crate::battle) fn follow_up_single_or_random(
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

    pub(in crate::battle) fn queue_triggered_skill(&mut self, actor: usize, target: usize) {
        self.pending_follow_ups
            .push_back(PendingAttack::TriggeredSkill { actor, target });
    }

    pub(in crate::battle) fn queue_joint_follow_up(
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

    pub(in crate::battle) fn queue_counter_blast(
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

    pub(in crate::battle) fn perform_triggered_skill(
        &mut self,
        actor: usize,
        target: usize,
        ability: Ability<'_>,
    ) {
        self.perform_nested_skill(actor, Some(target), ability, Action::Skill, None);
    }

    pub(in crate::battle) fn perform_skill_copy(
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

    pub(in crate::battle) fn perform_nested_skill(
        &mut self,
        actor: usize,
        target: Option<usize>,
        ability: Ability<'_>,
        action: Action,
        copy_source: Option<usize>,
    ) {
        let previous_action = self.action.replace(action);
        let previous_target = std::mem::replace(&mut self.action_target, target);
        let previous_nested = self.nested_skill.replace(NestedSkill {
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

    pub(in crate::battle) fn copied_skill_provider(&self, actor: usize) -> Option<usize> {
        self.nested_skill
            .filter(|skill| skill.actor == actor)
            .and_then(|skill| skill.copied_by)
            .filter(|&owner| owner != actor)
    }

    pub(in crate::battle) fn resolve_follow_ups(&mut self) {
        while let Some(attack) = self.pending_follow_ups.pop_front() {
            let follow_up = match attack {
                PendingAttack::FollowUp(follow_up) => follow_up,
                PendingAttack::ElationSkillFromBanger { actor } => {
                    if self.is_targetable(actor)
                        && self.enemies().any(|target| self.is_targetable(target))
                    {
                        self.resolve_elation_skill(
                            actor,
                            crate::battle::elation::AhaInstant {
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
                    use crate::battle::elation::{AhaInstant, ElationSkillSource};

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
            self.resolve_queued_follow_up(follow_up);
        }
    }

    fn resolve_queued_follow_up(&mut self, follow_up: FollowUp) {
        let FollowUp {
            actor,
            targets,
            origin,
            attack,
        } = follow_up;
        if self.units[actor].hp == 0 || !self.in_territory(actor) {
            return;
        }
        let mechanics = self.mechanics(actor);
        let special = matches!(targets, FollowUpTargets::Special);
        if !special
            && mechanics
                .as_ref()
                .is_some_and(|rules| !rules.can_execute_follow_up(self, actor))
        {
            return;
        }
        let Some(single) = self.select_follow_up_primary_target(actor, targets) else {
            return;
        };
        let candidates = single.map_or_else(|| self.enemies(), |unit| unit..unit + 1);
        if !candidates.clone().any(|unit| self.is_targetable(unit)) {
            return;
        }
        let was_follow_up = std::mem::replace(&mut self.resolving_follow_up, true);
        let parent_debuff_targets = self.begin_debuff_action();
        self.begin_attack();
        self.emit(EventKind::FollowUp, Some(actor), single);
        self.equipment_on_follow_up(actor);
        if !special && let Some(mechanics) = &mechanics {
            mechanics.before_follow_up(self, actor);
        }
        if special {
            if let (Some(mechanics), Some(target)) = (&mechanics, single) {
                mechanics.resolve_special_follow_up(self, actor, target, origin);
                self.gain_energy(actor, actor, attack.energy_milli);
            }
        } else if let FollowUpTargets::Random {
            first_target,
            hit_count,
            adjacent_multiplier_bp,
        } = targets
        {
            self.resolve_random_follow_up(
                actor,
                origin,
                attack,
                first_target,
                hit_count,
                adjacent_multiplier_bp,
            );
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
                for (multiplier_bp, toughness) in attack.first_hit.into_iter().chain([remaining]) {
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
                self.resolve_follow_up_bounces(actor, origin, attack.element, bounces);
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

    fn select_follow_up_primary_target(
        &mut self,
        actor: usize,
        targets: FollowUpTargets,
    ) -> Option<Option<usize>> {
        let mechanics = self.mechanics(actor);
        match targets {
            FollowUpTargets::All | FollowUpTargets::Random { .. } => Some(None),
            FollowUpTargets::Special => mechanics
                .as_ref()
                .and_then(|rules| rules.special_follow_up_target(self, actor))
                .map(Some),
            FollowUpTargets::Single(unit) | FollowUpTargets::SingleBlast { target: unit, .. } => {
                Some(Some(unit))
            }
            FollowUpTargets::SingleOrRandom(target)
            | FollowUpTargets::CounterBlast { target, .. } => target
                .filter(|&unit| self.is_targetable(unit))
                .or_else(|| self.random_living_enemy())
                .map(Some),
        }
    }

    fn resolve_follow_up_bounces(
        &mut self,
        actor: usize,
        origin: Action,
        element: Element,
        bounces: FollowUpBounces,
    ) {
        let mechanics = self.mechanics(actor);
        // Carry fractional toughness between hits on each enemy within this attack.
        let mut fractional_targets = Vec::new();
        for _ in 0..bounces.hit_count {
            let Some(target) = self.random_living_enemy() else {
                break;
            };
            let mut toughness = bounces.toughness_half_units / 2;
            if !bounces.toughness_half_units.is_multiple_of(2) {
                if let Some(slot) = fractional_targets.iter().position(|&unit| unit == target) {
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
                element,
                bounces.multiplier_bp,
                toughness,
            );
            if let Some(mechanics) = &mechanics {
                mechanics.after_follow_up_hit(self, actor, target, origin);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_random_follow_up(
        &mut self,
        actor: usize,
        origin: Action,
        attack: FollowUpAttack,
        mut first_target: Option<usize>,
        hit_count: u8,
        adjacent_multiplier_bp: Option<u16>,
    ) {
        let mechanics = self.mechanics(actor);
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
                    self.follow_up_hit(actor, neighbor, origin, attack.element, multiplier_bp, 0);
                }
            }
            if let Some(mechanics) = &mechanics {
                mechanics.after_follow_up_hit(self, actor, target, origin);
            }
            self.gain_energy(actor, actor, attack.energy_milli);
        }
    }
    pub(in crate::battle) fn resolve_joint_follow_up(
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
            self.equipment_on_follow_up(actor);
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

    pub(in crate::battle) fn follow_up_hit(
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

    pub(in crate::battle) fn follow_up_hit_with_max_hp(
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

    pub(in crate::battle) fn follow_up_hit_with_multiplier(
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
}
