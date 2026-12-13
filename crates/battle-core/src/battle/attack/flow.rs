//! Core strike_scaled attack pipeline and hit modifiers.

use crate::Action;
use crate::DamageKind;
use crate::EventKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::resolve::DamageCritical;
use crate::battle::resolve::DamageEvent;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::DamageView;
use crate::battle::resolve::Hit;
use crate::battle::resolve::SuperBreakConversion;
use crate::battle::resolve::SuperBreakSegment;
use crate::battle::support::percentage_of;
use crate::damage;
use crate::fixture::Element;
use crate::fixture::Stats;

impl Battle<'_> {
    pub(in crate::battle) fn strike_scaled(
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
        let Some(target) = self.strike_redirect_enemy_target(actor, target, kind, is_attack) else {
            return false;
        };
        let trigger_wave_berth_advance =
            self.strike_pre_hit_enemy_passives_a(actor, target, kind, origin, is_attack);
        self.strike_pre_hit_enemy_passives_b(actor, target, element, kind);
        self.strike_pre_hit_ally_and_enemy_hooks(actor, target, kind, origin, is_attack);
        let (mut source, scale) = self.strike_prepare_source_and_scale(actor, element, kind, scale);
        let (
            hit_weakness,
            personal_toughness_bp,
            flat_damage_bp,
            action_factor_bp,
            crit_rate,
            base_hp,
            max_hp_multiplier_bp,
            uses_elation,
            intrinsic_elation,
            fallback_elation,
        ) = self.strike_prepare_hit_modifiers(
            actor,
            target,
            element,
            kind,
            origin,
            toughness,
            scale,
            assisted_by,
            &mut source,
            &mut multiplier_bp,
        );
        let mechanics = self.mechanics(actor);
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
                Self::compute_strike_hit_damage(
                    mechanics.as_ref(),
                    element,
                    source,
                    scale,
                    multiplier_bp,
                    ratio_bp,
                    flat_damage_bp,
                    action_factor_bp,
                    base_hp,
                    max_hp_multiplier_bp,
                    uses_elation,
                    intrinsic_elation,
                    fallback_elation,
                    view,
                )
            },
        );

        self.strike_post_hit_effects(
            actor,
            target,
            element,
            kind,
            origin,
            toughness,
            source,
            hit_weakness,
            personal_toughness_bp,
            crit,
            is_attack,
            hp_before,
            trigger_wave_berth_advance,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn compute_strike_hit_damage(
        mechanics: Option<&std::sync::Arc<dyn crate::battle::official::Mechanics>>,
        element: Element,
        source: Stats,
        scale: DamageScale,
        multiplier_bp: u32,
        ratio_bp: u16,
        flat_damage_bp: u64,
        action_factor_bp: u16,
        base_hp: u32,
        max_hp_multiplier_bp: u32,
        uses_elation: bool,
        intrinsic_elation: u32,
        fallback_elation: u32,
        view: DamageView,
    ) -> u32 {
        let element_index = element.index();
        let mut adjusted = source;
        let converted_damage = mechanics.as_ref().map_or(0, |mechanics| {
            mechanics.damage_bonus_from_break_effect_bp(
                source
                    .break_effect_bp
                    .saturating_add(view.bonus.break_effect_bp),
            )
        });
        adjusted.element_damage_bp[element_index] = adjusted.element_damage_bp[element_index]
            .saturating_add(view.bonus.damage_bp)
            .saturating_add(converted_damage);
        adjusted.crit_damage_bp = adjusted
            .crit_damage_bp
            .saturating_add(view.bonus.crit_damage_bp);
        let elation_bp = if uses_elation {
            let converted = mechanics.as_ref().map_or(0, |rules| {
                rules
                    .elation_from_attack_bp(view.attack)
                    .saturating_add(rules.elation_from_crit_damage_bp(adjusted.crit_damage_bp))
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
            DamageScale::AttackWithElation(factor_bp) => {
                multiplier_bp.saturating_add(percentage_of(elation_bp, u32::from(factor_bp)))
            }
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
    }

    fn strike_redirect_enemy_target(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        is_attack: bool,
    ) -> Option<usize> {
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
                return None;
            }
            if (self.units[target].enemy_state.aventurine_gamble_active
                || self.units[target].enemy_state.anti_creator_skill07_charging
                || self.units[target].enemy_state.irontomb_linked_to_core)
                && self.is_party_unit(actor)
            {
                return None;
            }
        }
        Some(target)
    }

    fn strike_pre_hit_ally_and_enemy_hooks(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        origin: Option<Action>,
        is_attack: bool,
    ) {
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
    }

    fn strike_prepare_source_and_scale(
        &self,
        actor: usize,
        element: Element,
        kind: DamageKind,
        scale: DamageScale,
    ) -> (Stats, DamageScale) {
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
        (source, scale)
    }

    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    fn strike_prepare_hit_modifiers(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        kind: DamageKind,
        origin: Option<Action>,
        toughness: u16,
        scale: DamageScale,
        assisted_by: Option<usize>,
        source: &mut Stats,
        multiplier_bp: &mut u32,
    ) -> (bool, u32, u64, u16, u32, u32, u32, bool, u32, u32) {
        let mechanics = self.mechanics(actor);
        let element_index = element.index();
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
            *multiplier_bp =
                mechanics.damage_multiplier_bp(self, actor, target, origin, kind, *multiplier_bp);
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
        (
            hit_weakness,
            personal_toughness_bp,
            flat_damage_bp,
            action_factor_bp,
            crit_rate,
            base_hp,
            max_hp_multiplier_bp,
            uses_elation,
            intrinsic_elation,
            fallback_elation,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn strike_post_hit_effects(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        kind: DamageKind,
        origin: Option<Action>,
        toughness: u16,
        source: Stats,
        hit_weakness: bool,
        personal_toughness_bp: u32,
        crit: bool,
        is_attack: bool,
        hp_before: u32,
        trigger_wave_berth_advance: bool,
    ) -> bool {
        let mechanics = self.mechanics(actor);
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
}
