//! Player command validation and action execution for [`super::super::Battle`].

use std::sync::Arc;

use crate::{
    Action, BattleError, Command, EventKind, Outcome, StatusKind,
    fixture::{Ability, Target},
};

use super::super::{Battle, CheckedAction, Mechanics, SkillPoints};

impl Battle<'_> {
    pub(in crate::battle) fn resolve_command(
        &mut self,
        command: &Command,
    ) -> Result<(), BattleError> {
        if self.outcome != Outcome::Ongoing {
            return Err(BattleError::BattleEnded);
        }
        if command.decision_index != self.decision_index {
            return Err(BattleError::StaleDecision);
        }
        let actor = self
            .allies()
            .find(|&unit| self.plan.units[unit].id == command.actor_id)
            .ok_or(BattleError::InvalidActor)?;
        if command.action == Action::AssistSkill {
            return self.resolve_assist_skill(actor, command);
        }
        let CheckedAction {
            ability,
            skill_points,
            ultimate_cost_milli,
        } = self.check_action(actor, command.action)?;
        let mechanics = self.mechanics(actor);
        let mut target =
            self.resolve_command_target(actor, &ability, command, mechanics.as_ref())?;
        let attacking = ability.effects.iter().any(|effect| effect.deals_damage())
            || mechanics
                .as_ref()
                .is_some_and(|rules| rules.resolves_attack_without_effects(command.action));
        let keeps_turn = mechanics
            .as_ref()
            .is_some_and(|rules| rules.keeps_turn(command.action));
        let ends_turn = ultimate_cost_milli.is_none() && !keeps_turn;
        self.decision_index += 1;
        if ends_turn
            && mechanics
                .as_ref()
                .is_some_and(|rules| rules.ends_turn_without_ability(command.action))
        {
            self.emit(EventKind::Action(command.action), Some(actor), target);
            self.clear_moon_mark_on_ultimate(actor, command.action);
            self.end_retained_turn(actor);
            self.resolve_aha_extra_turn();
            self.resolve_wave_or_end();
            return Ok(());
        }
        if keeps_turn
            && mechanics
                .as_ref()
                .is_some_and(|rules| rules.prepare_action(self, actor, command.action))
        {
            return Ok(());
        }
        self.action = Some(command.action);
        self.action_target = target;
        let parent_debuff_targets = self.begin_debuff_action();
        self.begin_attack();
        self.emit(EventKind::Action(command.action), Some(actor), target);
        self.clear_moon_mark_on_ultimate(actor, command.action);
        self.apply_command_costs(actor, skill_points, ultimate_cost_milli, ends_turn);
        let extra_turn = ends_turn && self.in_extra_turn(actor);
        self.notify_active_ability(actor);
        self.notify_pre_action_enemy_hooks(actor, command.action);
        self.notify_ally_targets(actor, target, ability.target, command.action);
        if !keeps_turn || attacking {
            self.activate_attack_bonuses(actor, command.action);
        }
        if let Some(mechanics) = &mechanics {
            mechanics.before_action(self, actor, command.action, target);
        }
        self.equipment_before_action(actor, command.action, target, ability.target);
        let consumes_performance_points = attacking
            && matches!(
                command.action,
                Action::Basic
                    | Action::Skill
                    | Action::EnhancedSkill
                    | Action::Ultimate
                    | Action::EnhancedUltimate
            );
        if consumes_performance_points {
            self.units[actor].ipc_performance_points_gained_in_attack = 0;
        }
        if attacking && self.is_party_unit(actor) {
            self.begin_ally_corrosion_attack(actor);
        }
        self.prepare_skill_copy(actor, target, ability);
        target = self.action_target;
        self.notify_ally_action_started(actor, target, ability);
        self.resolve_ability(actor, target, ability);
        self.gain_energy(actor, actor, ability.energy_milli);
        if command.action == Action::Basic {
            self.trigger_elation_control_on_basic(actor);
        }
        if let Some(mechanics) = &mechanics {
            mechanics.after_action(self, actor, command.action, target);
        }
        self.equipment_after_action(actor, command.action, target, ability.target);
        self.finish_command_action(
            actor,
            command.action,
            target,
            ability,
            mechanics.as_ref(),
            attacking,
            consumes_performance_points,
            parent_debuff_targets,
            extra_turn,
            ends_turn,
        );
        Ok(())
    }

    fn resolve_assist_skill(&mut self, actor: usize, command: &Command) -> Result<(), BattleError> {
        if command.target_id.is_some() {
            return Err(BattleError::InvalidTarget);
        }
        let (owner, rules, _) = self
            .assist_provider(actor)
            .ok_or(BattleError::IllegalTiming)?;
        let extra_turn = self.in_extra_turn(actor);
        self.decision_index += 1;
        if !extra_turn {
            self.reset_gauge(actor);
        }
        self.emit(EventKind::Action(Action::AssistSkill), Some(actor), None);
        rules.on_assist_skill(self, owner, actor);
        if extra_turn {
            self.finish_extra_turn();
        } else {
            self.finish_turn(actor);
            self.ordinary_actor = None;
        }
        self.notify_unit_action_finished(actor);
        self.resolve_aha_extra_turn();
        self.resolve_wave_or_end();
        Ok(())
    }

    fn resolve_command_target(
        &self,
        actor: usize,
        ability: &Ability<'_>,
        command: &Command,
        mechanics: Option<&Arc<dyn Mechanics>>,
    ) -> Result<Option<usize>, BattleError> {
        let target = match (ability.target, command.target_id.as_deref()) {
            (Target::Ally | Target::OtherAlly, Some(id)) => {
                let target = self.find_target(self.allies(), id)?;
                if matches!(ability.target, Target::OtherAlly) && target == Some(actor) {
                    return Err(BattleError::InvalidTarget);
                }
                target
            }
            (Target::Enemy, Some(id)) => {
                let target = self.find_target(self.enemies(), id)?;
                if target.is_some_and(|unit| {
                    self.units[unit].enemy_state.stealth
                        || self.units[unit].enemy_state.aventurine_gamble_active
                        || self.units[unit].enemy_state.anti_creator_skill07_charging
                        || self.units[unit].enemy_state.irontomb_linked_to_core
                }) {
                    return Err(BattleError::InvalidTarget);
                }
                target
            }
            (Target::SelfOnly | Target::AllAllies | Target::AllEnemies, None) => None,
            _ => return Err(BattleError::InvalidTarget),
        };
        if let Some(unit) = self.units[actor]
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
                mechanics.and_then(|rules| rules.forced_action_target(self, actor, command.action))
            })
            && target != Some(unit)
        {
            return Err(BattleError::InvalidTarget);
        }
        Ok(target)
    }

    fn clear_moon_mark_on_ultimate(&mut self, actor: usize, action: Action) {
        if action.is_ultimate() && self.units[actor].moon_mark_owner.take().is_some() {
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(actor),
                Some(actor),
            );
        }
    }

    fn apply_command_costs(
        &mut self,
        actor: usize,
        skill_points: SkillPoints,
        ultimate_cost_milli: Option<u32>,
        ends_turn: bool,
    ) {
        match skill_points {
            SkillPoints::Generate => {
                self.restore_skill_points(actor, 1);
            }
            SkillPoints::Spend => self.spend_skill_points(actor, 1),
            SkillPoints::Unchanged => {}
        }
        let extra_turn = ends_turn && self.in_extra_turn(actor);
        if let Some(cost) = ultimate_cost_milli {
            self.set_energy(actor, actor, self.units[actor].energy_milli - cost);
            for owner in self.allies() {
                if self.is_targetable(owner)
                    && let Some(rules) = self.mechanics(owner)
                {
                    rules.on_ally_ultimate_started(self, owner, actor, cost);
                }
            }
        } else if ends_turn && !extra_turn {
            self.reset_gauge(actor);
        }
    }

    fn notify_pre_action_enemy_hooks(&mut self, actor: usize, action: Action) {
        if !self.is_party_unit(actor) {
            return;
        }
        if matches!(action, Action::Skill | Action::EnhancedSkill) {
            self.notify_enemies_ally_skill(actor);
        }
        if action.is_ultimate() {
            self.trigger_zandar_antinomy_on_ultimate(actor);
        }
        if self.units[actor].apoli_decay_stacks > 0 {
            self.units[actor].apoli_decay_stacks =
                self.units[actor].apoli_decay_stacks.saturating_sub(1);
        }
        if self.units[actor].as_feixiao_cursed_turns > 0
            && matches!(
                action,
                Action::Basic | Action::Skill | Action::EnhancedSkill
            )
        {
            self.as_feixiao_on_cursed_ally_action(actor);
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn finish_command_action(
        &mut self,
        actor: usize,
        action: Action,
        target: Option<usize>,
        ability: Ability<'_>,
        mechanics: Option<&Arc<dyn Mechanics>>,
        attacking: bool,
        consumes_performance_points: bool,
        parent_debuff_targets: Option<Vec<usize>>,
        extra_turn: bool,
        ends_turn: bool,
    ) {
        if attacking {
            let source = mechanics.map_or(actor, |rules| {
                rules.attack_source(self, actor, action, ability)
            });
            self.notify_attack(
                source,
                action,
                target.filter(|unit| self.enemies().contains(unit)),
            );
        }
        if attacking && self.is_party_unit(actor) {
            self.finish_ally_corrosion_attack(actor);
        }
        if consumes_performance_points {
            self.consume_ally_performance_points_after_attack(actor);
        }
        self.finish_debuff_action(actor, parent_debuff_targets);
        self.resolve_follow_ups();
        self.sync_zandar_memosprite_summons();
        self.notify_ally_action_finished(actor, action);
        if self.is_party_unit(actor) {
            self.trigger_enemy_action_edicts(actor, action);
            self.on_death_meme_ally_action(actor, action);
            self.on_nikador_ally_action(actor, action);
            self.trigger_pom_pom_king_labor_joy(actor, action, target);
            self.murata_painter_on_ally_action(actor, attacking);
            if attacking {
                self.evil_lotus_on_ally_attack(actor);
            }
        }
        self.units[actor].active_attack_bonus_bp = 0;
        self.units[actor].active_penetration_bp = 0;
        self.action = None;
        self.action_target = None;
        if extra_turn {
            self.finish_extra_turn();
        } else if ends_turn {
            self.finish_turn(actor);
            self.ordinary_actor = None;
        }
        if let Some(retained) = self.ordinary_actor
            && self
                .mechanics(retained)
                .is_some_and(|rules| rules.ends_retained_turn(self, retained))
        {
            self.end_retained_turn(retained);
        }
        self.notify_unit_action_finished(actor);
        self.resolve_aha_extra_turn();
        self.resolve_wave_or_end();
    }
}
