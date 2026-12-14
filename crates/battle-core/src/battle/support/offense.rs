//! Offensive buff aggregation, stat calculation, and ally lifecycle notifications.

use crate::{
    Action, DamageKind,
    fixture::{Ability, Element},
};

use super::{
    super::{Battle, combat_status::DebuffKind},
    AllyBuffKind, OffenseBuffs, OffenseContext, percentage_of,
};

impl Battle<'_> {
    pub(in crate::battle) fn offense_buffs_from(
        &self,
        source: usize,
        context: OffenseContext,
    ) -> OffenseBuffs {
        let OffenseContext {
            actor: target,
            max_hp_source,
            enemy,
            element,
            summon,
            ..
        } = context;
        let mut bonuses = OffenseBuffs::default();
        for buff in self.units[target]
            .ally_buffs
            .iter()
            .filter(|buff| buff.source == source)
        {
            let total = match buff.kind {
                AllyBuffKind::AttackFlat => &mut bonuses.attack_flat,
                AllyBuffKind::AttackPercent => &mut bonuses.attack_bp,
                AllyBuffKind::BreakEffect => &mut bonuses.break_effect_bp,
                AllyBuffKind::CritRate => &mut bonuses.crit_rate_bp,
                AllyBuffKind::CritDamage => &mut bonuses.crit_damage_bp,
                AllyBuffKind::CritOverflowRatio => &mut bonuses.crit_overflow_ratio_bp,
                AllyBuffKind::Damage => &mut bonuses.damage_bp,
                AllyBuffKind::Elation => &mut bonuses.elation_bp,
                AllyBuffKind::ResistancePenetration => &mut bonuses.resistance_penetration_bp,
                AllyBuffKind::ElementResistancePenetration(affected) if affected == element => {
                    &mut bonuses.resistance_penetration_bp
                }
                AllyBuffKind::DefenseIgnore {
                    summon: applies_to_summon,
                } if summon == applies_to_summon => &mut bonuses.defense_ignore_bp,
                AllyBuffKind::DefensePercent => &mut bonuses.defense_bp,
                AllyBuffKind::SpeedFlat
                | AllyBuffKind::DamageReduction
                | AllyBuffKind::SpeedPercent
                | AllyBuffKind::EffectResistance
                | AllyBuffKind::MaxHpFlat
                | AllyBuffKind::ElementResistancePenetration(_)
                | AllyBuffKind::DefenseIgnore { .. } => continue,
            };
            *total = total.saturating_add(buff.value);
        }
        bonuses.max_hp_flat = self.units[max_hp_source]
            .ally_buffs
            .iter()
            .filter(|buff| buff.source == source && buff.kind == AllyBuffKind::MaxHpFlat)
            .map(|buff| buff.value)
            .fold(0, u32::saturating_add);
        if let Some(enemy) = enemy {
            for debuff in self.units[enemy]
                .debuffs
                .iter()
                .filter(|debuff| debuff.source == source && debuff.kind == DebuffKind::Unnerved)
            {
                bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(debuff.bp);
            }
        }
        if self.units[source].hp > 0
            && let Some(mechanics) = self.mechanics(source)
        {
            self.add_mechanics_offense_buffs(&mut bonuses, source, context, &*mechanics);
        }
        self.add_equipment_offense_buffs(&mut bonuses, source, context);
        bonuses
    }

    fn add_mechanics_offense_buffs(
        &self,
        bonuses: &mut OffenseBuffs,
        source: usize,
        context: OffenseContext,
        mechanics: &dyn super::super::Mechanics,
    ) {
        let OffenseContext {
            actor: target,
            max_hp_source,
            enemy,
            element,
            kind,
            break_damage,
            follow_up,
            ultimate,
            direct_skill,
            ..
        } = context;

        if self.is_party_unit(target) && self.is_targetable(source) {
            if self.aha.is_some() {
                bonuses.elation_bp = bonuses
                    .elation_bp
                    .saturating_add(mechanics.ally_elation_bp(self, source, target));
            }
            bonuses.defense_ignore_bp = bonuses
                .defense_ignore_bp
                .saturating_add(mechanics.ally_defense_ignore_bp(self, source));
            bonuses.resistance_penetration_bp = bonuses
                .resistance_penetration_bp
                .saturating_add(mechanics.ally_resistance_penetration_bp(self, source));
            if kind == DamageKind::Elation {
                bonuses.merrymake_bp = mechanics.ally_merrymake_bp(self, source, target);
                bonuses.defense_ignore_bp = bonuses
                    .defense_ignore_bp
                    .saturating_add(mechanics.ally_elation_defense_ignore_bp(self, source));
            }
            bonuses.break_effect_bp = bonuses
                .break_effect_bp
                .saturating_add(mechanics.ally_break_effect_bonus_bp(self, source, target));
            if kind == DamageKind::SuperBreak {
                bonuses.toughness_efficiency_bp =
                    mechanics.ally_toughness_bonus_bp(self, source, target);
                bonuses.off_element_toughness_bp =
                    mechanics.off_element_toughness_bp(self, source, target);
                bonuses.unbroken_super_break = mechanics.allows_unbroken_super_break(self, source);
                if mechanics.provides_fixed_attack_toughness() {
                    bonuses.fixed_toughness_providers = 1 << source;
                }
            }
            if break_damage {
                bonuses.break_damage_bonus_bp =
                    mechanics.ally_break_damage_bonus_bp(self, source, target);
            }
        }
        bonuses.max_hp_flat =
            bonuses
                .max_hp_flat
                .saturating_add(if self.memosprite_owner(max_hp_source).is_some() {
                    mechanics.memosprite_max_hp_bonus(self, source, max_hp_source)
                } else {
                    mechanics.ally_max_hp_bonus(self, source, max_hp_source)
                });
        bonuses.attack_bp = bonuses
            .attack_bp
            .saturating_add(mechanics.ally_attack_bonus_bp(self, source, target));
        bonuses.attack_flat = bonuses
            .attack_flat
            .saturating_add(mechanics.ally_attack_bonus_flat(self, source, target));
        bonuses.crit_rate_bp = bonuses
            .crit_rate_bp
            .saturating_add(mechanics.ally_crit_rate_bonus_bp(self, source, target));
        bonuses.crit_damage_bp = bonuses
            .crit_damage_bp
            .saturating_add(mechanics.ally_crit_damage_bonus_bp(self, source, target));
        if direct_skill {
            bonuses.damage_bp = bonuses
                .damage_bp
                .saturating_add(mechanics.ally_skill_damage_bonus_bp(self, source, target));
            bonuses.crit_damage_bp = bonuses
                .crit_damage_bp
                .saturating_add(mechanics.ally_skill_crit_damage_bp(self, source, target));
            bonuses.defense_ignore_bp = bonuses
                .defense_ignore_bp
                .saturating_add(mechanics.ally_skill_defense_ignore_bp(self, source, target));
            bonuses.skill_damage_factor_bonus_bp = bonuses
                .skill_damage_factor_bonus_bp
                .saturating_add(mechanics.ally_skill_damage_factor_bonus_bp(self, source, target));
        }
        bonuses.damage_bp = bonuses
            .damage_bp
            .saturating_add(mechanics.ally_damage_bonus_bp(self, source, target, element));
        if self.is_targetable(source) {
            if follow_up {
                bonuses.damage_bp = bonuses
                    .damage_bp
                    .saturating_add(mechanics.ally_follow_up_damage_bonus_bp());
            }
            if ultimate {
                bonuses.damage_bp = bonuses
                    .damage_bp
                    .saturating_add(mechanics.ally_ultimate_damage_bonus_bp(self, source));
            }
        }
        if kind == DamageKind::DamageOverTime {
            bonuses.damage_bp = bonuses
                .damage_bp
                .saturating_add(mechanics.ally_dot_damage_bonus_bp(self, source, target));
        }
        if let Some(enemy) = enemy {
            bonuses.attack_bp = bonuses
                .attack_bp
                .saturating_add(mechanics.ally_target_attack_bonus_bp(self, source, enemy));
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(
                mechanics.ally_target_damage_bonus_bp(self, source, target, enemy, kind),
            );
            bonuses.crit_damage_bp = bonuses
                .crit_damage_bp
                .saturating_add(mechanics.target_crit_damage_bonus_bp(self, source, enemy));
            if follow_up {
                bonuses.crit_damage_bp = bonuses
                    .crit_damage_bp
                    .saturating_add(mechanics.follow_up_crit_damage_bonus_bp(self, source, enemy));
            }
        }
    }

    pub(in crate::battle) fn offense_buffs(
        &self,
        context: OffenseContext,
        allow: impl Fn(usize) -> bool,
    ) -> OffenseBuffs {
        if !self.is_party_unit(context.actor) {
            return OffenseBuffs::default();
        }
        let mut total = OffenseBuffs::default();
        if self.units[context.actor].sam_predator_break_bp > 0 {
            total.break_effect_bp = total
                .break_effect_bp
                .saturating_add(self.units[context.actor].sam_predator_break_bp);
        }
        let aquila_temp_dmg = self.aquila_temperature_damage_bonus_bp();
        if aquila_temp_dmg > 0 {
            total.damage_bp = total.damage_bp.saturating_add(aquila_temp_dmg);
        }
        if self.units[context.actor].nikador_glory_stacks > 0 {
            let glory_dmg_bp = u32::from(self.units[context.actor].nikador_glory_stacks) * 1_000;
            total.damage_bp = total.damage_bp.saturating_add(glory_dmg_bp);
        }
        if self.as_instigator_abundance_stacks > 0 {
            let abundance_dmg_bp = u32::from(self.as_instigator_abundance_stacks) * 2_000;
            total.damage_bp = total.damage_bp.saturating_add(abundance_dmg_bp);
        }
        if self.as_instigator_destruction_stacks > 0 {
            let destruction_be_bp = u32::from(self.as_instigator_destruction_stacks) * 2_500;
            total.break_effect_bp = total.break_effect_bp.saturating_add(destruction_be_bp);
        }
        for source in self.allies().filter(|&source| allow(source)) {
            total.add(self.offense_buffs_from(source, context));
        }
        self.add_stage_offense_buffs(&mut total, context);
        total
    }

    pub(in crate::battle) fn effective_crit_damage_bp(&self, actor: usize) -> u32 {
        self.effective_crit_damage_bp_without(actor, None)
    }

    pub(in crate::battle) fn effective_crit_damage_bp_without(
        &self,
        actor: usize,
        excluded_owner: Option<usize>,
    ) -> u32 {
        self.plan.units[actor].stats.crit_damage_bp.saturating_add(
            self.offense_buffs(
                OffenseContext {
                    actor,
                    max_hp_source: actor,
                    enemy: None,
                    element: Element::Physical,
                    kind: DamageKind::Direct,
                    break_damage: false,
                    follow_up: false,
                    ultimate: false,
                    summon: self.memosprite_owner(actor).is_some(),
                    direct_skill: false,
                },
                |source| Some(source) != excluded_owner,
            )
            .crit_damage_bp,
        )
    }

    pub(in crate::battle) fn effective_attack(&self, actor: usize) -> u32 {
        self.effective_attack_excluding(actor, None)
    }

    pub(in crate::battle) fn effective_attack_excluding(
        &self,
        actor: usize,
        excluded: Option<usize>,
    ) -> u32 {
        let buffs = self.offense_buffs(
            OffenseContext {
                actor,
                max_hp_source: actor,
                enemy: None,
                element: Element::Physical,
                kind: DamageKind::Direct,
                break_damage: false,
                follow_up: false,
                ultimate: false,
                summon: false,
                direct_skill: false,
            },
            |source| Some(source) != excluded,
        );
        self.attack_with_buffs(actor, buffs)
    }

    pub(in crate::battle) fn attack_with_buffs(&self, actor: usize, buffs: OffenseBuffs) -> u32 {
        let stats = self.plan.units[actor].stats;
        let personal_bp = self.units[actor].attack_bonus.map_or(0, |(bp, _)| bp);
        let mechanics = self.mechanics(actor);
        let flat = mechanics
            .as_ref()
            .map_or(0, |rules| rules.bonus_attack_flat(self, actor));
        let conversion_bp = mechanics
            .as_ref()
            .map_or(0, |rules| rules.attack_conversion_from_defense_bp());
        let break_conversion_bp = mechanics.as_ref().map_or(0, |rules| {
            let break_effect = stats
                .break_effect_bp
                .saturating_add(rules.break_effect_bonus_bp(self, actor))
                .saturating_add(buffs.break_effect_bp);
            rules.attack_bonus_from_break_effect_bp(break_effect)
        });
        let defense = self.defense_with_buff(actor, buffs.defense_bp);
        let attack = stats
            .attack
            .saturating_add(percentage_of(
                stats.base_attack,
                personal_bp
                    .saturating_add(buffs.attack_bp)
                    .saturating_add(break_conversion_bp)
                    .saturating_add(self.units[actor].enemy_state.total_attack_bonus_bp()),
            ))
            .saturating_add(percentage_of(defense, conversion_bp))
            .saturating_add(flat)
            .saturating_add(buffs.attack_flat);
        if actor < self.plan.ally_count {
            return attack.saturating_sub(self.eater_stolen_attack_from(actor));
        }
        let reduction = self
            .allies()
            .filter(|&owner| self.units[owner].hp > 0)
            .filter_map(|owner| {
                self.mechanics(owner)
                    .map(|rules| rules.attack_reduction_bp(self, owner, actor))
            })
            .fold(self.attack_down_bp(actor), u32::saturating_add);
        let scaled_attack = if self.units[actor].enemy_state.attack_scale_bp > 0 {
            percentage_of(attack, self.units[actor].enemy_state.attack_scale_bp)
        } else {
            attack
        };
        scaled_attack.saturating_sub(percentage_of(stats.base_attack, reduction))
    }

    pub(in crate::battle) fn defense_with_buff(&self, actor: usize, buff_bp: u32) -> u32 {
        let stats = self.plan.units[actor].stats;
        let mechanics = self.mechanics(actor);
        if mechanics
            .as_ref()
            .is_some_and(|rules| rules.defense_is_zero(self, actor))
        {
            return 0;
        }
        let personal_bp = mechanics.map_or(0, |rules| rules.defense_bonus_bp(self, actor));
        stats.defense.saturating_add(percentage_of(
            stats.base_defense,
            buff_bp.saturating_add(personal_bp),
        ))
    }

    pub(in crate::battle) fn effective_defense(&self, actor: usize) -> u32 {
        self.defense_with_buff(
            actor,
            self.ally_buff_total(actor, AllyBuffKind::DefensePercent)
                .saturating_add(self.units[actor].enemy_state.temp_defense_bonus_bp),
        )
    }

    pub(in crate::battle) fn energy_capacity_milli(&self, actor: usize) -> u32 {
        let multiplier = self
            .mechanics(actor)
            .map_or(1, |rules| rules.energy_storage_multiplier(self, actor));
        self.plan.units[actor]
            .kit
            .max_energy_milli()
            .saturating_mul(multiplier)
    }

    pub(in crate::battle) fn ally_advance_blocked(&self, source: usize, target: usize) -> bool {
        source != target
            && self.is_party_unit(source)
            && self.is_party_unit(target)
            && self.allies().any(|owner| {
                self.is_targetable(owner)
                    && self
                        .mechanics(owner)
                        .is_some_and(|rules| rules.blocks_ally_advance(self, owner, source))
            })
    }

    pub(in crate::battle) fn restore_energy_flat(
        &mut self,
        source: usize,
        target: usize,
        amount_milli: u32,
    ) {
        let cap = self.energy_capacity_milli(target);
        if cap == 0 {
            self.notify_external_energy(source, target);
            return;
        }
        let energy = self.units[target].energy_milli.saturating_add(amount_milli);
        if energy > cap
            && let Some(rules) = self.mechanics(target)
        {
            rules.on_energy_overflow(self, target, energy - cap);
        }
        self.set_energy(source, target, energy.min(cap));
    }

    pub(in crate::battle) fn notify_external_energy(&mut self, source: usize, target: usize) {
        if source != target
            && self.is_party_unit(source)
            && self.is_targetable(target)
            && let Some(rules) = self.mechanics(target)
        {
            rules.on_external_energy(self, target);
        }
    }

    pub(in crate::battle) fn notify_ally_turn_opening(&mut self, actor: usize, extra: bool) {
        for owner in self.allies() {
            if self.is_targetable(owner)
                && let Some(rules) = self.mechanics(owner)
            {
                rules.on_ally_turn_opening(self, owner, actor, extra);
            }
        }
        self.enforce_permanent_banger_caps();
    }

    pub(in crate::battle) fn notify_active_ability(&mut self, actor: usize) {
        if !self.tracks_active_abilities {
            return;
        }
        for owner in self.allies() {
            if self.is_targetable(owner)
                && let Some(rules) = self.mechanics(owner)
                && rules.tracks_active_abilities()
            {
                rules.on_active_ability(self, owner, actor);
            }
        }
    }

    pub(in crate::battle) fn prepare_skill_copy(
        &mut self,
        actor: usize,
        target: Option<usize>,
        ability: Ability<'_>,
    ) {
        if !self.tracks_skill_copies
            || !matches!(self.action, Some(Action::Skill | Action::EnhancedSkill))
        {
            return;
        }
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(rules) = self.mechanics(owner)
                && rules.tracks_skill_copies()
            {
                rules.before_ally_skill_copy(self, owner, actor, target, ability);
            }
        }
    }

    pub(in crate::battle) fn notify_ally_action_started(
        &mut self,
        actor: usize,
        target: Option<usize>,
        ability: Ability<'_>,
    ) {
        if let Some(action) = self.action {
            self.on_stage_buff_ally_action(actor, action);
        }
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(rules) = self.mechanics(owner)
            {
                rules.before_ally_action(self, owner, actor, target, ability);
            }
        }
    }

    pub(in crate::battle) fn notify_ally_action_finished(&mut self, actor: usize, action: Action) {
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(rules) = self.mechanics(owner)
            {
                rules.on_ally_action_finished(self, owner, actor, action);
            }
        }
    }

    pub(in crate::battle) fn notify_ordinary_turn_finished(&mut self, actor: usize) {
        if actor < self.plan.ally_count {
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(rules) = self.mechanics(owner)
                {
                    rules.after_ordinary_turn(self, owner, actor);
                }
            }
        }
    }

    pub(in crate::battle) fn notify_unit_action_finished(&mut self, actor: usize) {
        if self.tracks_action_end_reactions {
            // Resolve new reactions before the owners clear any per-action counters.
            for owner in self.allies() {
                if self.is_targetable(owner)
                    && let Some(rules) = self.mechanics(owner)
                    && rules.tracks_action_end_reactions()
                {
                    rules.react_to_action_end(self, owner, actor);
                }
            }
        }
        for owner in self.allies() {
            if self.is_targetable(owner)
                && let Some(rules) = self.mechanics(owner)
            {
                rules.on_unit_action_finished(self, owner, actor);
            }
        }
        if self.is_party_unit(actor) {
            self.trigger_sunday_time_pause_advance();
            self.aquila_on_ally_action_finished(actor);
        }
    }

    pub(in crate::battle) fn notify_battle_turn_finished(&mut self, actor: usize, extra: bool) {
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(rules) = self.mechanics(owner)
            {
                rules.after_battle_turn(self, owner, actor, extra);
            }
        }
    }
}
