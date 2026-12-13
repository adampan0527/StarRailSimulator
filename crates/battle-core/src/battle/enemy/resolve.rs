//! Official enemy skill selection context, dispatch, and post-action hooks.

mod actions_1;
mod actions_2;
mod actions_3;
mod actions_4;
mod actions_5;
mod actions_6;

use crate::{EventKind, StatusKind};

use super::super::{Battle, Kit, support::percentage_of};
use super::{
    EnemyPassiveKind, EnemySelectContext, EnemySkillAction, EnemyTurnFlow, OfficialEnemyKit,
};

type ActionDispatcher<'a> =
    fn(&mut Battle<'a>, usize, &OfficialEnemyKit, EnemySkillAction) -> Option<EnemyTurnFlow>;

impl<'a> Battle<'a> {
    pub(in crate::battle) fn resolve_official_enemy(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        has_more_actions: bool,
    ) -> EnemyTurnFlow {
        let context = self.build_enemy_select_context(actor, kit, has_more_actions);
        let Some(skill_index) =
            kit.select_next_skill(&mut self.units[actor].enemy_state, context, &mut self.rng)
        else {
            return EnemyTurnFlow::Continue;
        };
        let Some(skill) = kit.skills.get(skill_index) else {
            return EnemyTurnFlow::Continue;
        };
        let nikador_should_clear_glory =
            self.prepare_official_enemy_action(actor, kit, skill.action);
        let flow = self.dispatch_official_enemy_action(actor, kit, skill.action);
        self.finish_official_enemy_action(
            actor,
            kit,
            skill.action,
            nikador_should_clear_glory,
            flow,
        )
    }

    fn build_enemy_select_context(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        has_more_actions: bool,
    ) -> EnemySelectContext {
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
        let mut context = EnemySelectContext {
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
            living_dark_team_count: 0,
            living_dark_team_stealth_count: 0,
            living_mirage_children: 0,
            any_mirage_command_active: false,
            any_mirage_command_cd: false,
            has_scholar_preach_target: false,
            has_harpy_fast_action_target: false,
            any_ally_corroded: false,
            any_enemy_deadlock: false,
            any_rock_rebel_charging: false,
            has_eater_devour_target: false,
            has_left_three_ally: false,
            has_right_three_ally: false,
            any_ally_captured_by_svarog: false,
            svarog_summoner_disabled: false,
            xuanlu_twig_counts: [0; 4],
            xuanlu_boss_has_atk_buff: false,
            living_swarm_teammates: 0,
            sunday_active_echoes: 0,
            has_unsoulfreed_statue: false,
            aventurine_has_gamble_losers: false,
            evil_lotus_any_ally_happy_or_puppet: false,
            as_cocolia_any_ally_frozen: false,
            as_cocolia_living_ice_edges: 0,
        };
        self.fill_enemy_select_field_flags(actor, kit, any_ally_has_dot, &mut context);
        self.fill_enemy_select_boss_flags(actor, &mut context);
        context
    }

    fn fill_enemy_select_field_flags(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        any_ally_has_dot: bool,
        context: &mut EnemySelectContext,
    ) {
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
        context.living_dark_team_count = living_dark_team_count;
        context.living_dark_team_stealth_count = living_dark_team_stealth_count;
        context.living_mirage_children = living_mirage_children;
        context.any_mirage_command_active = any_mirage_command_active;
        context.any_mirage_command_cd = any_mirage_command_cd;
        context.has_scholar_preach_target = has_scholar_preach_target;
        context.has_harpy_fast_action_target = has_harpy_fast_action_target;
        context.any_ally_corroded = any_ally_corroded;
        context.any_enemy_deadlock = any_enemy_deadlock;
        context.any_rock_rebel_charging = any_rock_rebel_charging;
        context.has_eater_devour_target = has_eater_devour_target;
        context.has_left_three_ally = has_left_three_ally;
        context.has_right_three_ally = has_right_three_ally;
        context.any_ally_captured_by_svarog = any_ally_captured_by_svarog;
        context.svarog_summoner_disabled = svarog_summoner_disabled;
    }

    fn fill_enemy_select_boss_flags(&self, actor: usize, context: &mut EnemySelectContext) {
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
        context.xuanlu_twig_counts = xuanlu_twig_counts;
        context.xuanlu_boss_has_atk_buff = xuanlu_boss_has_atk_buff;
        context.living_swarm_teammates = living_swarm_teammates;
        context.sunday_active_echoes = sunday_active_echoes;
        context.has_unsoulfreed_statue = has_unsoulfreed_statue;
        context.aventurine_has_gamble_losers = aventurine_has_gamble_losers;
        context.evil_lotus_any_ally_happy_or_puppet = evil_lotus_any_ally_happy_or_puppet;
        context.as_cocolia_any_ally_frozen = as_cocolia_any_ally_frozen;
        context.as_cocolia_living_ice_edges = as_cocolia_living_ice_edges;
    }

    fn prepare_official_enemy_action(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> bool {
        let nikador_should_clear_glory =
            matches!(kit.passive, EnemyPassiveKind::NikadorBoss { .. })
                && !matches!(
                    action,
                    EnemySkillAction::Amphoreus(super::amphoreus::Skill::Titans(
                        super::amphoreus::titans::Skill::NikadorCalamity { .. }
                    ))
                )
                && (self.units[actor].enemy_state.nikador_glory_clear_pending
                    || self.units[actor].enemy_state.nikador_titan_body_layers > 0);
        if let EnemyPassiveKind::NikadorBoss {
            titan_next_dmg_bp, ..
        } = kit.passive
            && !matches!(
                action,
                EnemySkillAction::Amphoreus(super::amphoreus::Skill::Titans(
                    super::amphoreus::titans::Skill::NikadorCalamity { .. }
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
                action,
                EnemySkillAction::Amphoreus(super::amphoreus::Skill::Titans(
                    super::amphoreus::titans::Skill::PolluxEmpowerArms { .. }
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
                    action,
                    EnemySkillAction::Amphoreus(super::amphoreus::Skill::Titans(
                        super::amphoreus::titans::Skill::PolluxEnterFragrance { .. }
                    )) | EnemySkillAction::Amphoreus(super::amphoreus::Skill::Titans(
                        super::amphoreus::titans::Skill::PolluxDeathDesiresMore { .. }
                    ))
                )
            {
                self.exit_pollux_fragrance(actor, actor);
            }
        }
        nikador_should_clear_glory
    }

    fn dispatch_official_enemy_action(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> EnemyTurnFlow {
        let dispatchers: [ActionDispatcher<'a>; 39] = [
            Battle::resolve_enemy_action_part_1,
            Battle::resolve_enemy_action_part_2,
            Battle::resolve_enemy_action_part_3,
            Battle::resolve_enemy_action_part_4,
            Battle::resolve_enemy_action_part_5,
            Battle::resolve_enemy_action_part_6,
            Battle::resolve_enemy_action_part_7,
            Battle::resolve_enemy_action_part_8,
            Battle::resolve_enemy_action_part_9,
            Battle::resolve_enemy_action_part_10,
            Battle::resolve_enemy_action_part_11,
            Battle::resolve_enemy_action_part_12,
            Battle::resolve_enemy_action_part_13,
            Battle::resolve_enemy_action_part_14,
            Battle::resolve_enemy_action_part_15,
            Battle::resolve_enemy_action_part_16,
            Battle::resolve_enemy_action_part_17,
            Battle::resolve_enemy_action_part_18,
            Battle::resolve_enemy_action_part_19,
            Battle::resolve_enemy_action_part_20,
            Battle::resolve_enemy_action_part_21,
            Battle::resolve_enemy_action_part_22,
            Battle::resolve_enemy_action_part_23,
            Battle::resolve_enemy_action_part_24,
            Battle::resolve_enemy_action_part_25,
            Battle::resolve_enemy_action_part_26,
            Battle::resolve_enemy_action_part_27,
            Battle::resolve_enemy_action_part_28,
            Battle::resolve_enemy_action_part_29,
            Battle::resolve_enemy_action_part_30,
            Battle::resolve_enemy_action_part_31,
            Battle::resolve_enemy_action_part_32,
            Battle::resolve_enemy_action_part_33,
            Battle::resolve_enemy_action_part_34,
            Battle::resolve_enemy_action_part_35,
            Battle::resolve_enemy_action_part_36,
            Battle::resolve_enemy_action_part_37,
            Battle::resolve_enemy_action_part_38,
            Battle::resolve_enemy_action_part_39,
        ];
        for dispatch in dispatchers {
            if let Some(flow) = dispatch(self, actor, kit, action) {
                return flow;
            }
        }
        EnemyTurnFlow::Continue
    }

    fn finish_official_enemy_action(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
        nikador_should_clear_glory: bool,
        flow: EnemyTurnFlow,
    ) -> EnemyTurnFlow {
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
                action,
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
}
