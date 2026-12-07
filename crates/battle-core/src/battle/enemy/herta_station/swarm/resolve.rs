//! Battle skill resolution for Herta Space Station Swarm enemies.
//! Handles True Sting, Starcrusher Swarm King, Lesser Sting, and Gnaw Sting actions.

use crate::{
    Action, EventKind, StatusKind,
    battle::{
        Battle, Kit,
        combat_status::DebuffKind,
        enemy::{EnemyDotScale, EnemyOnHit, EnemyTurnFlow},
    },
    fixture::Element,
};

use super::{GNAW_STING_ID, JUVENILE_STING_ID, LESSER_STING_ID, Skill, TRUE_STING_ID};

impl Battle<'_> {
    pub(in crate::battle::enemy::herta_station) fn resolve_swarm_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::StingHornAttack {
                element,
                hit_count,
                total_multiplier_bp,
                total_sp_hit_milli,
            } => self.resolve_sting_horn(
                actor,
                element,
                hit_count,
                total_multiplier_bp,
                total_sp_hit_milli,
            ),
            Skill::BlastSelfDestructOutrage {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
                outrage_chance_bp,
                outrage_turns,
            } => self.resolve_blast_self_destruct_outrage(
                actor,
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
                outrage_chance_bp,
                outrage_turns,
            ),
            Skill::TrueStingDetonateWindShear {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => self.resolve_true_sting_detonate(actor, element, multiplier_bp, sp_hit_milli),
            Skill::TrueStingBreed => self.resolve_true_sting_breed(actor),
            Skill::TrueStingSwarmOnslaught {
                main_multiplier_bp,
                sp_hit_milli,
                wind_shear_bp,
                wind_shear_turns,
                wind_shear_max_stacks,
                minion_multiplier_bp,
                minion_sp_hit_milli,
                rally_minions,
            } => self.resolve_true_sting_onslaught(
                actor,
                main_multiplier_bp,
                sp_hit_milli,
                wind_shear_bp,
                wind_shear_turns,
                wind_shear_max_stacks,
                minion_multiplier_bp,
                minion_sp_hit_milli,
                rally_minions,
            ),
            Skill::StarcrusherRadiantVenom {
                element,
                multiplier_bp,
                sp_hit_milli,
                entangle_chance_bp,
                entangle_delay_bp,
                entangle_dot_bp,
            } => self.resolve_starcrusher_radiant_venom(
                actor,
                element,
                multiplier_bp,
                sp_hit_milli,
                entangle_chance_bp,
                entangle_delay_bp,
                entangle_dot_bp,
            ),
            Skill::StarcrusherCarapace {
                is_phase2,
                dr_bp,
                next_turn_delay_ratio_bp,
            } => {
                self.resolve_starcrusher_carapace(actor, is_phase2, dr_bp, next_turn_delay_ratio_bp)
            }
        }
    }

    fn resolve_sting_horn(
        &mut self,
        actor: usize,
        element: Element,
        hit_count: u8,
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
    ) -> EnemyTurnFlow {
        let taunt = self.allies().find(|&owner| {
            self.is_targetable(owner)
                && self
                    .mechanics(owner)
                    .is_some_and(|rules| rules.taunts_enemy(self, owner, actor))
        });
        let entangled = self
            .party_units()
            .find(|&unit| self.can_enemy_target(unit) && self.has_entanglement(unit));
        if let Some(target) = taunt
            .or(entangled)
            .or_else(|| self.select_official_enemy_target(actor))
        {
            self.resolve_official_enemy_sting_horn(
                actor,
                target,
                element,
                hit_count,
                total_multiplier_bp,
                total_sp_hit_milli,
            );
        }
        EnemyTurnFlow::Continue
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_blast_self_destruct_outrage(
        &mut self,
        actor: usize,
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
        outrage_chance_bp: u32,
        outrage_turns: u32,
    ) -> EnemyTurnFlow {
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
            for (target, _, _) in &targets {
                let target = *target;
                if self.units[target].hp > 0
                    && self.roll_status(actor, target, outrage_chance_bp, true)
                {
                    self.apply_debuff(actor, target, DebuffKind::Outrage, 0, outrage_turns);
                }
            }
        }
        if self.units[actor].hp > 0 {
            self.confirm_defeat(actor, actor);
        }
        EnemyTurnFlow::EndTurn
    }

    fn resolve_true_sting_detonate(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    ) -> EnemyTurnFlow {
        let target = self
            .random_party_target_matching(|battle, unit| {
                battle.has_elemental_dot(unit, Element::Wind)
            })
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
            if self.units[target].hp > 0 && self.has_elemental_dot(target, Element::Wind) {
                self.detonate_dots(actor, target, Element::Wind, 10_000, Action::Skill);
            }
        }
        EnemyTurnFlow::Continue
    }

    fn resolve_true_sting_breed(&mut self, actor: usize) -> EnemyTurnFlow {
        self.notify_active_ability(actor);
        let phase = self.units[actor].enemy_state.boss_phase;
        if phase <= 1 {
            self.summon_specific_enemy(actor, JUVENILE_STING_ID, None);
        } else {
            self.summon_specific_enemy(actor, LESSER_STING_ID, None);
            self.summon_specific_enemy(actor, JUVENILE_STING_ID, None);
        }
        self.finish_enemy_action();
        EnemyTurnFlow::Continue
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_true_sting_onslaught(
        &mut self,
        actor: usize,
        main_multiplier_bp: u32,
        sp_hit_milli: u32,
        wind_shear_bp: u16,
        wind_shear_turns: u32,
        wind_shear_max_stacks: u8,
        minion_multiplier_bp: u32,
        minion_sp_hit_milli: u32,
        rally_minions: bool,
    ) -> EnemyTurnFlow {
        if self.units[actor].enemy_state.enhanced_state {
            self.units[actor].enemy_state.enhanced_state = false;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        if rally_minions {
            let teammates: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != actor
                        && self.units[unit].hp > 0
                        && matches!(
                            &self.plan.units[unit].kit,
                            Kit::OfficialEnemy(other)
                                if matches!(
                                    other.enemy_id.as_str(),
                                    JUVENILE_STING_ID | LESSER_STING_ID | TRUE_STING_ID
                                )
                        )
                })
                .collect();
            for mate in teammates {
                self.units[mate].frozen = None;
                self.units[mate].entanglement = None;
                self.units[mate]
                    .debuffs
                    .retain(|status| !status.kind.is_control());
                let mate_max_toughness = self.plan.units[mate].kit.max_toughness();
                if self.units[mate].toughness == 0 && mate_max_toughness > 0 {
                    self.set_toughness(actor, mate, mate_max_toughness);
                }
                if let Some(target) = self.random_party_target_matching(|_, _| true) {
                    self.resolve_official_enemy_single_hit(
                        mate,
                        target,
                        Element::Wind,
                        minion_multiplier_bp,
                        minion_sp_hit_milli,
                        Some(EnemyOnHit::WindShearStacks {
                            stacks: 1,
                            scale: EnemyDotScale::Attack(wind_shear_bp),
                            base_chance_bp: 10_000,
                            turns: wind_shear_turns,
                            max_stacks: wind_shear_max_stacks,
                        }),
                    );
                }
            }
        }
        let targets: Vec<_> = self
            .party_units()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        if let Some(&primary) = targets.first() {
            self.resolve_official_enemy_split_aoe(
                actor,
                primary,
                &targets,
                Element::Wind,
                &[10_000],
                main_multiplier_bp,
                sp_hit_milli,
                Some(EnemyOnHit::WindShearStacks {
                    stacks: 1,
                    scale: EnemyDotScale::Attack(wind_shear_bp),
                    base_chance_bp: 10_000,
                    turns: wind_shear_turns,
                    max_stacks: wind_shear_max_stacks,
                }),
            );
        }
        EnemyTurnFlow::Continue
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_starcrusher_radiant_venom(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        entangle_chance_bp: u32,
        entangle_delay_bp: u16,
        entangle_dot_bp: u16,
    ) -> EnemyTurnFlow {
        let target = self
            .random_party_target_matching(|battle, unit| battle.units[unit].entanglement.is_none())
            .or_else(|| self.select_official_enemy_target(actor));
        if let Some(target) = target {
            self.resolve_official_enemy_single_hit(
                actor,
                target,
                element,
                multiplier_bp,
                sp_hit_milli,
                Some(EnemyOnHit::Entanglement {
                    base_chance_bp: entangle_chance_bp,
                    delay_bp: entangle_delay_bp,
                    damage_multiplier_bp: entangle_dot_bp,
                }),
            );
        }
        self.summon_specific_enemy(actor, GNAW_STING_ID, None);
        EnemyTurnFlow::Continue
    }

    fn resolve_starcrusher_carapace(
        &mut self,
        actor: usize,
        is_phase2: bool,
        dr_bp: u32,
        next_turn_delay_ratio_bp: u32,
    ) -> EnemyTurnFlow {
        self.notify_active_ability(actor);
        let state = &mut self.units[actor].enemy_state;
        let was_enhanced = state.enhanced_state;
        state.enhanced_state = true;
        state.aux_flag = is_phase2;
        state.damage_reduction_bp = dr_bp;
        state.next_turn_delay_ratio_bp = Some(next_turn_delay_ratio_bp);
        if !was_enhanced {
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        self.finish_enemy_action();
        EnemyTurnFlow::EndTurn
    }
}
