//! Unit state queries, target lookups, speed calculations, and action checks for [`super::Battle`].

use std::ops::Range;
use std::sync::Arc;

use crate::{Action, BattleError, Command, EventKind, StatusKind, fixture::Target};

use super::{
    Battle, CheckedAction, Mechanics, SkillPoints, SummonTurn, enemy, official, setup::Kit,
};

impl<'a> Battle<'a> {
    pub(in crate::battle) fn check_action(
        &self,
        actor: usize,
        action: Action,
    ) -> Result<CheckedAction<'a>, BattleError> {
        if action == Action::ElationSkill {
            return Err(BattleError::IllegalTiming);
        }
        if self.units[actor].hp == 0 {
            return Err(BattleError::InvalidActor);
        }
        if let Some(current) = self.ordinary_actor
            && actor != current
            && self.units[current]
                .sparxie_state
                .in_livestream(self.in_extra_turn(current))
        {
            return Err(BattleError::IllegalTiming);
        }
        let suspended = self.turn_is_suspended(actor)
            && !(action.is_ultimate()
                && self
                    .mechanics(actor)
                    .is_some_and(|rules| rules.can_ult_while_suspended()));
        if suspended || !self.in_territory(actor) {
            return Err(BattleError::IllegalTiming);
        }
        let kit = &self.plan.units[actor].kit;
        let (ability, skill_points) = match kit {
            Kit::Ally(kit) => (
                kit.ability(action).ok_or(BattleError::IllegalTiming)?,
                match action {
                    Action::Basic => SkillPoints::Generate,
                    Action::Skill | Action::EnhancedSkill => SkillPoints::Spend,
                    Action::Ultimate
                    | Action::EnhancedUltimate
                    | Action::AssistSkill
                    | Action::ElationSkill => SkillPoints::Unchanged,
                },
            ),
            Kit::Official(kit) => kit
                .mechanics
                .ability_override(self, actor, action)
                .map(official::OfficialAbility::resolve)
                .or_else(|| kit.ability(action))
                .ok_or(BattleError::IllegalTiming)?,
            Kit::Enemy(_) | Kit::OfficialEnemy(_) | Kit::Dummy { .. } | Kit::Memosprite { .. } => {
                return Err(BattleError::InvalidActor);
            }
        };
        if (self.taunted_enemy_source(actor).is_some() || self.has_outrage(actor))
            && action != Action::Basic
        {
            return Err(BattleError::IllegalTiming);
        }
        let ultimate_cost_milli = if action.is_ultimate() {
            if self.is_ultimate_disabled_by_debuff(actor) {
                return Err(BattleError::IllegalTiming);
            }
            if self
                .mechanics(actor)
                .is_some_and(|rules| !rules.can_use_ultimate(self, actor))
            {
                return Err(BattleError::IllegalTiming);
            }
            match self
                .mechanics(actor)
                .and_then(|mechanics| mechanics.alternate_ultimate_resource_ready(self, actor))
            {
                Some(false) => return Err(BattleError::InsufficientUltimateResource),
                Some(true) => Some(0),
                None => {
                    let energy_range = self
                        .mechanics(actor)
                        .and_then(|mechanics| mechanics.ultimate_energy_range(action))
                        .unwrap_or_else(|| kit.max_energy_milli()..=kit.max_energy_milli());
                    let current_energy = self.units[actor].energy_milli;
                    let cost = *energy_range.start();
                    if current_energy < cost {
                        return Err(BattleError::InsufficientEnergy);
                    }
                    if current_energy > *energy_range.end() {
                        return Err(BattleError::IllegalTiming);
                    }
                    Some(cost)
                }
            }
        } else {
            if self.ordinary_actor != Some(actor)
                || self.mechanics(actor).is_some_and(|rules| match action {
                    Action::Basic => !rules.can_use_basic(self, actor),
                    Action::Skill | Action::EnhancedSkill => {
                        !rules.can_use_skill_action(self, actor, action)
                    }
                    Action::Ultimate
                    | Action::EnhancedUltimate
                    | Action::AssistSkill
                    | Action::ElationSkill => false,
                })
            {
                return Err(BattleError::IllegalTiming);
            }
            let shared_cost = self.mechanics(actor).map_or(0, |rules| {
                rules.shared_skill_point_cost(self, actor, action)
            });
            let cost = shared_cost.saturating_add(u8::from(skill_points == SkillPoints::Spend));
            if self.skill_points < cost {
                return Err(BattleError::InsufficientSkillPoints);
            }
            None
        };
        Ok(CheckedAction {
            ability,
            skill_points,
            ultimate_cost_milli,
        })
    }

    pub(in crate::battle) fn list_actions(
        &self,
        actor: usize,
        action: Action,
        actions: &mut Vec<Command>,
    ) {
        let Ok(CheckedAction { ability, .. }) = self.check_action(actor, action) else {
            return;
        };
        let forced_target = self.units[actor]
            .outrage_target
            .filter(|&unit| self.is_targetable(unit))
            .or_else(|| self.taunted_enemy_source(actor))
            .or_else(|| {
                matches!(ability.target, Target::Enemy)
                    .then(|| self.units[actor].deadlock_owner)
                    .flatten()
                    .filter(|&unit| self.is_targetable(unit))
            })
            .or_else(|| {
                self.mechanics(actor)
                    .and_then(|rules| rules.forced_action_target(self, actor, action))
            });
        let mut add = |target: Option<usize>| {
            actions.push(Command {
                decision_index: self.decision_index,
                actor_id: self.plan.units[actor].id.clone(),
                action,
                target_id: target.map(|unit| self.plan.units[unit].id.clone()),
            })
        };
        match ability.target {
            Target::SelfOnly | Target::AllAllies | Target::AllEnemies => add(None),
            Target::Ally | Target::OtherAlly | Target::Enemy => {
                let range = match ability.target {
                    Target::Ally | Target::OtherAlly => self.allies(),
                    _ => self.enemies(),
                };
                for unit in range.filter(|&unit| {
                    self.is_targetable(unit)
                        && (!matches!(ability.target, Target::Enemy)
                            || (!self.units[unit].enemy_state.stealth
                                && !self.units[unit].enemy_state.aventurine_gamble_active
                                && !self.units[unit].enemy_state.anti_creator_skill07_charging
                                && !self.units[unit].enemy_state.irontomb_linked_to_core))
                        && forced_target.is_none_or(|forced| forced == unit)
                        && (!matches!(ability.target, Target::OtherAlly) || unit != actor)
                }) {
                    add(Some(unit));
                }
            }
        }
    }

    pub(in crate::battle) fn assist_provider(
        &self,
        actor: usize,
    ) -> Option<(usize, Arc<dyn Mechanics>, u8)> {
        if self.ordinary_actor != Some(actor)
            || !self.available_for_ordinary_turn(actor)
            || self.is_crowd_controlled(actor)
            || self.taunted_enemy_source(actor).is_some()
        {
            return None;
        }
        self.allies()
            .filter(|&owner| self.is_targetable(owner) && self.in_territory(owner))
            .find_map(|owner| {
                let rules = self.mechanics(owner)?;
                let priority = rules.assist_skill_priority(self, owner, actor)?;
                Some((owner, rules, priority))
            })
    }

    pub(in crate::battle) fn find_target(
        &self,
        mut units: Range<usize>,
        id: &str,
    ) -> Result<Option<usize>, BattleError> {
        units
            .find(|&unit| self.is_targetable(unit) && self.plan.units[unit].id == id)
            .map(Some)
            .ok_or(BattleError::InvalidTarget)
    }

    pub(in crate::battle) fn allies(&self) -> Range<usize> {
        0..self.plan.ally_count
    }

    pub(in crate::battle) fn memosprites(&self) -> Range<usize> {
        self.plan
            .wave_ends
            .last()
            .copied()
            .unwrap_or(self.plan.ally_count)..self.units.len()
    }

    pub(in crate::battle) fn party_units(&self) -> impl Iterator<Item = usize> + use<> {
        self.allies().chain(self.memosprites())
    }

    pub(in crate::battle) fn is_party_unit(&self, unit: usize) -> bool {
        self.allies().contains(&unit) || self.memosprites().contains(&unit)
    }

    pub(in crate::battle) fn memosprite_owner(&self, unit: usize) -> Option<usize> {
        match self.plan.units[unit].kit {
            Kit::Memosprite { owner } => Some(owner),
            _ => None,
        }
    }

    pub(in crate::battle) fn memosprite(&self, owner: usize) -> Option<usize> {
        self.memosprites()
            .find(|&sprite| self.memosprite_owner(sprite) == Some(owner))
    }

    pub(in crate::battle) fn active_memosprite(&self, owner: usize) -> Option<usize> {
        self.memosprite(owner)
            .filter(|&sprite| self.is_targetable(sprite))
    }

    pub(in crate::battle) fn has_fixed_zero_speed(&self, unit: usize) -> bool {
        self.memosprite_owner(unit)
            .and_then(|owner| self.mechanics(owner))
            .is_some_and(|rules| rules.memosprite_has_fixed_zero_speed())
    }

    pub(in crate::battle) fn immune_to_debuffs(&self, unit: usize) -> bool {
        self.memosprite_owner(unit)
            .and_then(|owner| self.mechanics(owner))
            .is_some_and(|rules| rules.memosprite_immune_to_debuffs())
    }

    pub(in crate::battle) fn max_hp_damage_source(&self, actor: usize) -> usize {
        self.memosprite_owner(actor)
            .filter(|&owner| {
                self.mechanics(owner)
                    .is_some_and(|rules| rules.memosprite_uses_owner_max_hp())
            })
            .unwrap_or(actor)
    }

    pub(in crate::battle) fn remove_memosprite_of(&mut self, owner: usize) {
        if let Some(sprite) = self.active_memosprite(owner) {
            self.despawn_memosprite(owner, sprite);
        }
    }

    pub(in crate::battle) fn despawn_memosprite(&mut self, owner: usize, sprite: usize) {
        self.units[sprite].hp = 0;
        self.clear_defeated_effects(sprite);
        self.emit(EventKind::UnitDefeated, Some(owner), Some(sprite));
        self.notify_memosprite_departed(sprite);
    }

    pub(in crate::battle) fn notify_memosprite_departed(&mut self, sprite: usize) {
        if let Some(owner) = self.memosprite_owner(sprite) {
            self.units[owner].summon_turn = None;
            if let Some(rules) = self.mechanics(owner) {
                rules.on_memosprite_departed(self, owner, sprite);
            }
        }
        self.notify_zandar_phase2_defeat(1);
    }

    pub(in crate::battle) fn notify_memosprite_turn_finished(&mut self, sprite: usize) {
        for owner in self.allies() {
            if self.is_targetable(owner)
                && let Some(rules) = self.mechanics(owner)
            {
                rules.on_memosprite_turn_finished(self, owner, sprite);
            }
        }
    }

    pub(in crate::battle) fn is_targetable(&self, unit: usize) -> bool {
        let state = &self.units[unit];
        state.hp > 0 && !state.departed && self.in_territory(unit)
    }

    pub(in crate::battle) fn in_territory(&self, unit: usize) -> bool {
        self.territory_owner.is_none_or(|owner| {
            unit == owner || self.memosprite_owner(unit) == Some(owner) || !self.is_party_unit(unit)
        })
    }

    pub(in crate::battle) fn available_for_ordinary_turn(&self, unit: usize) -> bool {
        self.is_targetable(unit) && !self.turn_is_suspended(unit)
    }

    pub(in crate::battle) fn turn_is_suspended(&self, unit: usize) -> bool {
        self.units[unit].enemy_state.action_suspended
            || matches!(&self.plan.units[unit].kit, Kit::Official(kit)
                if kit.mechanics.suspends_turn(self, unit))
    }

    pub(in crate::battle) fn mechanics(&self, unit: usize) -> Option<Arc<dyn Mechanics>> {
        match &self.plan.units[unit].kit {
            Kit::Official(kit) => Some(Arc::clone(&kit.mechanics)),
            _ => None,
        }
    }

    pub(in crate::battle) fn hp(&self, unit: usize) -> (u32, u32) {
        (self.units[unit].hp, self.effective_max_hp(unit))
    }

    pub(in crate::battle) fn defense(&self, unit: usize) -> u32 {
        self.effective_defense(unit)
    }

    pub(in crate::battle) fn has_weakness(
        &self,
        unit: usize,
        element: crate::fixture::Element,
    ) -> bool {
        (self.territory_owner.is_some()
            && self.enemies().contains(&unit)
            && element == crate::fixture::Element::Physical)
            || (self.plan.units[unit].kit.matches_weakness(element)
                && !self.units[unit]
                    .enemy_state
                    .as_cocolia_suppressed_weaknesses[element.index()])
            || self.units[unit].enemy_state.vanity_crown.is_some_and(|_| {
                matches!(
                    element,
                    crate::fixture::Element::Physical | crate::fixture::Element::Fire
                )
            })
            || self.units[unit].enemy_state.dynamic_weaknesses[element.index()]
            || self.units[unit]
                .debuffs
                .iter()
                .any(|status| status.kind.grants_weakness(element))
    }

    pub(super) fn count_active_weaknesses(&self, unit: usize) -> u32 {
        crate::fixture::Element::ALL
            .iter()
            .filter(|&&element| self.has_weakness(unit, element))
            .count() as u32
    }

    pub(in crate::battle) fn is_elite(&self, unit: usize) -> bool {
        self.plan.units[unit].kit.max_toughness() >= 120
    }

    pub(in crate::battle) fn in_follow_up(&self) -> bool {
        self.resolving_follow_up
    }

    pub(in crate::battle) fn is_frozen(&self, unit: usize) -> bool {
        self.units[unit].frozen.is_some()
    }

    pub(in crate::battle) fn notify_ally_targets(
        &mut self,
        source: usize,
        target: Option<usize>,
        targeting: Target,
        action: Action,
    ) {
        let targets = match (targeting, target) {
            (Target::SelfOnly, None) => source..source + 1,
            (Target::Ally | Target::OtherAlly, Some(unit)) => unit..unit + 1,
            (Target::AllAllies, None) => self.allies(),
            _ => return,
        };
        for owner in targets {
            if self.is_targetable(owner)
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.on_ally_targeted(self, owner, source, action);
            }
        }
    }

    pub(in crate::battle) fn activate_attack_bonuses(&mut self, actor: usize, action: Action) {
        let state = &mut self.units[actor];
        state.active_attack_bonus_bp = std::mem::take(&mut state.next_attack_bonus_bp);
        if let Some((bp, cooldown)) = state.pending_penetration.take() {
            state.active_penetration_bp = bp;
            let after_this_turn = u32::from(!action.is_ultimate());
            state.penetration_ready_after_turn = state.finished_turns + after_this_turn + cooldown;
        }
    }

    pub(in crate::battle) fn arm_next_attack_bonus(&mut self, actor: usize, bp: u32) {
        self.units[actor].next_attack_bonus_bp = bp;
    }

    pub(in crate::battle) fn arm_resistance_penetration(
        &mut self,
        actor: usize,
        bp: u32,
        cooldown_turns: u32,
    ) {
        let state = &mut self.units[actor];
        if state.finished_turns >= state.penetration_ready_after_turn {
            state.pending_penetration = Some((bp, cooldown_turns));
        }
    }

    pub(in crate::battle) fn current_action(&self) -> Option<Action> {
        self.action
    }

    pub(in crate::battle) fn current_target(&self) -> Option<usize> {
        self.action_target
    }

    pub(in crate::battle) fn attack_targets(&self) -> &[usize] {
        &self.attack_targets
    }

    pub(in crate::battle) fn begin_attack(&mut self) {
        self.attack_spent_skill_points = false;
        self.attack_sp_spent = 0;
        self.attack_targets.clear();
        self.attack_implants.clear();
        self.attack_damage = self.tracks_attack_damage.then_some(0);
        self.super_break_targets.clear();
        self.attack_index += 1;
        for enemy in self.enemies() {
            self.units[enemy].enemy_state.vanity_attack_damage = 0;
            if matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, enemy::EnemyPassiveKind::DeathrattleLuckyDraw { .. })
            ) {
                self.units[enemy].enemy_state.aux_counter = 0;
            }
        }
    }

    pub(in crate::battle) fn take_once_per_battle(&mut self, actor: usize) -> bool {
        !std::mem::replace(&mut self.units[actor].survival_triggered, true)
    }

    pub(in crate::battle) fn enemies(&self) -> Range<usize> {
        let start = if self.wave_index == 0 {
            self.plan.ally_count
        } else {
            self.plan.wave_ends[self.wave_index - 1]
        };
        start..self.plan.wave_ends[self.wave_index]
    }

    pub(in crate::battle) fn speed_micros(&self, unit: usize) -> u64 {
        if self.has_fixed_zero_speed(unit) {
            return 0;
        }
        let stats = self.plan.units[unit].stats;
        let bonus_bp = u64::from(self.units[unit].magnitude(StatusKind::SpeedUp));
        let bonus_bp = bonus_bp
            + u64::from(
                self.mechanics(unit)
                    .map_or(0, |mechanics| mechanics.speed_bonus_bp(self, unit)),
            );
        let slow_bp: u64 = self.units[unit]
            .debuffs
            .iter()
            .filter(|status| status.kind.is_speed_down())
            .map(|status| u64::from(status.bp))
            .sum();
        let (flat_buff, ratio_buff) = self.support_speed(unit);
        let initial_speed = self
            .memosprite_owner(unit)
            .and_then(|owner| self.units[owner].summon_turn)
            .map_or(stats.base_speed_micros + stats.flat_speed_micros, |timer| {
                timer.speed_micros
            });
        let speed = initial_speed
            + stats.base_speed_micros
                * (bonus_bp
                    + ratio_buff
                    + u64::from(self.units[unit].enemy_state.total_speed_ratio_bonus_bp()))
                / 10_000
            + flat_buff
            + self.units[unit].enemy_state.speed_bonus_micros;
        speed
            .saturating_sub(stats.base_speed_micros * slow_bp / 10_000)
            .max(1_000_000)
    }

    pub(in crate::battle) fn turn_candidates(&self) -> impl Iterator<Item = usize> {
        self.allies()
            .chain(self.enemies())
            .filter(|&unit| self.available_for_ordinary_turn(unit))
    }

    pub(in crate::battle) fn gauge_quanta(&self, actor: usize) -> u64 {
        if self.territory_owner == Some(actor)
            && let Some(countdown) = self.units[actor].countdown
        {
            return countdown.gauge_quanta;
        }
        self.memosprite_owner(actor)
            .and_then(|owner| self.units[owner].summon_turn)
            .map_or(self.units[actor].gauge_quanta, |summon| summon.gauge_quanta)
    }

    pub(in crate::battle) fn has_advanceable_summon(&self, owner: usize, holder: usize) -> bool {
        self.units[owner]
            .summon_turn
            .is_some_and(|summon| summon.can_advance)
            && self.is_targetable(owner)
            && self
                .mechanics(owner)
                .map_or(owner, |rules| rules.summon_holder(self, owner))
                == holder
    }

    pub(in crate::battle) fn summon_speed_micros(&self, owner: usize, summon: SummonTurn) -> u64 {
        self.memosprite(owner)
            .map_or(summon.speed_micros, |sprite| self.speed_micros(sprite))
    }
}
