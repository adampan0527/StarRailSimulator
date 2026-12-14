//! Apocalyptic Shadow Amphoreus boss and summon skill resolution.

use crate::{
    EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{EnemyOnHit, EnemyTurnFlow, OfficialEnemyKit},
        support::percentage_of,
    },
    fixture::Element,
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::apocalyptic_shadow) fn resolve_as_amphoreus_skill(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::NikadorBounce { .. }
            | Skill::NikadorEnhanceArmor { .. }
            | Skill::NikadorSharedUltimate { .. } => self.resolve_as_nikador_skill(actor, skill),
            Skill::PolluxSingle { .. }
            | Skill::PolluxSharedAoe { .. }
            | Skill::PolluxDecayAoe { .. }
            | Skill::PolluxRecoverArms
            | Skill::PolluxArmStrike { .. } => self.resolve_as_pollux_skill(actor, skill),
            Skill::FlameReaverSummonAttack { .. }
            | Skill::FlameReaverEnhanceVessels
            | Skill::FlameReaverCoAttackAbsorb { .. }
            | Skill::FlameReaverShackleBreak
            | Skill::FlameReaverChargeCalamity { .. }
            | Skill::FlameReaverCalamityUltimate { .. } => {
                self.resolve_as_flame_reaver_skill(actor, skill)
            }
            Skill::JudgeShieldCheckStrike { .. }
            | Skill::JudgeSummonPheasants
            | Skill::JudgeTargetLock
            | Skill::JudgeChargeBehead
            | Skill::JudgeBeheadUltimate { .. } => self.resolve_as_judge_skill(actor, skill),
        }
    }

    fn resolve_as_nikador_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::NikadorBounce {
                multiplier_bp,
                hits,
                delay_bp,
                sp_hit_milli,
            } => {
                let on_hit = if self.units[actor].enemy_state.boss_phase >= 2 {
                    Some(EnemyOnHit::ActionDelay {
                        base_chance_bp: 10_000,
                        delay_bp,
                    })
                } else {
                    None
                };
                for _ in 0..hits {
                    if let Some(target) = self.select_official_enemy_target(actor) {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Imaginary,
                            multiplier_bp,
                            sp_hit_milli,
                            on_hit,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::NikadorEnhanceArmor {
                multiplier_bp,
                bonus_layers,
                sp_hit_milli,
            } => {
                self.units[actor].enemy_state.war_armor_layers = self.units[actor]
                    .enemy_state
                    .war_armor_layers
                    .saturating_add(bonus_layers);
                let targets: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .map(|u| (u, multiplier_bp, sp_hit_milli))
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
                EnemyTurnFlow::Continue
            }
            Skill::NikadorSharedUltimate {
                multiplier_bp,
                sp_hit_milli,
            } => {
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .collect();
                let count = u32::try_from(allies.len()).unwrap_or(1).max(1);
                let share = (multiplier_bp / count).max(1);
                let targets: Vec<_> = allies.iter().map(|&u| (u, share, sp_hit_milli)).collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Imaginary,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_pollux_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::PolluxSingle {
                multiplier_bp,
                decay_bp,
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
                    if self.units[actor].enemy_state.enhanced_state {
                        self.as_pollux_apply_decay(actor, target, decay_bp);
                    }
                    self.as_pollux_advance_dream(actor);
                }
                EnemyTurnFlow::Continue
            }
            Skill::PolluxSharedAoe {
                multiplier_bp,
                decay_bp,
                sp_hit_milli,
            } => {
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .collect();
                let count = u32::try_from(allies.len()).unwrap_or(1).max(1);
                let share = (multiplier_bp / count).max(1);
                let targets: Vec<_> = allies.iter().map(|&u| (u, share, sp_hit_milli)).collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Quantum,
                        None,
                    );
                }
                if self.units[actor].enemy_state.enhanced_state {
                    for ally in allies {
                        self.as_pollux_apply_decay(actor, ally, decay_bp);
                    }
                }
                self.as_pollux_advance_dream(actor);
                EnemyTurnFlow::Continue
            }
            Skill::PolluxDecayAoe {
                decay_bp,
                sp_hit_milli,
            } => {
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .collect();
                let targets: Vec<_> = allies.iter().map(|&u| (u, 10_000, sp_hit_milli)).collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Quantum,
                        None,
                    );
                }
                for ally in allies {
                    self.as_pollux_apply_decay(actor, ally, decay_bp);
                }
                self.as_pollux_advance_dream(actor);
                EnemyTurnFlow::Continue
            }
            Skill::PolluxRecoverArms => {
                let arms: Vec<_> = self
                    .enemies()
                    .filter(|&u| {
                        u != actor
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                for arm in arms {
                    let max_t = self.plan.units[arm].kit.max_toughness();
                    self.set_toughness(actor, arm, max_t);
                    self.shift_gauge(actor, arm, 0, true);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::PolluxArmStrike {
                single_bp,
                blast_main_bp,
                blast_adj_bp,
                sp_hit_milli,
            } => {
                self.resolve_as_pollux_arm_strike(
                    actor,
                    single_bp,
                    blast_main_bp,
                    blast_adj_bp,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_pollux_arm_strike(
        &mut self,
        actor: usize,
        single_bp: u32,
        blast_main_bp: u32,
        blast_adj_bp: u32,
        sp_hit_milli: u32,
    ) {
        let enhanced = self.units[actor]
            .enemy_state
            .summon_owner
            .is_some_and(|boss| self.units[boss].enemy_state.enhanced_state);
        if let Some(primary) = self.select_official_enemy_target(actor) {
            if enhanced {
                let mut targets = vec![(primary, blast_main_bp, sp_hit_milli)];
                for adj in self.as_adjacent_allies(primary) {
                    targets.push((adj, blast_adj_bp, sp_hit_milli));
                }
                self.resolve_official_enemy_multi_hit(
                    actor,
                    primary,
                    &targets,
                    Element::Quantum,
                    None,
                );
            } else {
                self.resolve_official_enemy_single_hit(
                    actor,
                    primary,
                    Element::Quantum,
                    single_bp,
                    sp_hit_milli,
                    None,
                );
            }
        }
    }

    fn resolve_as_flame_reaver_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::FlameReaverSummonAttack {
                aoe,
                main_bp,
                adj_bp,
                sp_hit_milli,
            } => {
                self.resolve_as_flame_reaver_summon_attack(
                    actor,
                    aoe,
                    main_bp,
                    adj_bp,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            Skill::FlameReaverEnhanceVessels => {
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::FlameReaverCoAttackAbsorb {
                multiplier_bp,
                sp_hit_milli,
            } => {
                let vessels: Vec<_> = self
                    .enemies()
                    .filter(|&u| {
                        u != actor
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                let bonus = u32::try_from(vessels.len())
                    .unwrap_or(0)
                    .saturating_mul(5_000);
                let total_mult = multiplier_bp.saturating_add(bonus);
                let targets: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .map(|u| (u, total_mult, sp_hit_milli))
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
                for v in vessels {
                    self.units[v].hp = 0;
                    self.units[v].departed = true;
                    self.units[v].enemy_state.dormant_summon = true;
                }
                EnemyTurnFlow::Continue
            }
            Skill::FlameReaverShackleBreak => {
                self.as_flame_reaver_enter_shackle_break(actor);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::FlameReaverChargeCalamity { stacks } => {
                self.units[actor].enemy_state.aux_counter = stacks;
                self.as_flame_reaver_fill_vessels(actor);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::FlameReaverCalamityUltimate {
                base_bp,
                per_stack_bp,
                sp_hit_milli,
            } => {
                let stacks = u32::from(self.units[actor].enemy_state.aux_counter);
                self.units[actor].enemy_state.aux_counter = 0;
                let total_mult = base_bp.saturating_add(per_stack_bp.saturating_mul(stacks));
                let targets: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .map(|u| (u, total_mult, sp_hit_milli))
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
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_judge_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::JudgeShieldCheckStrike {
                multiplier_bp,
                sp_hit_milli,
            } => {
                let target = self.units[actor]
                    .enemy_state
                    .locked_target
                    .filter(|&u| self.can_enemy_target(u))
                    .or_else(|| self.select_official_enemy_target(actor));
                if let Some(target) = target {
                    let had_shield = self.shield_amount(target) > 0;
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Imaginary,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    if had_shield {
                        self.as_judge_trigger_backlash(target, actor, 180);
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::JudgeSummonPheasants => {
                let alive = self
                    .enemies()
                    .filter(|&u| {
                        u != actor
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.summon_owner == Some(actor)
                    })
                    .count();
                for _ in 0..2usize.saturating_sub(alive) {
                    self.summon_specific_enemy(actor, "406201002", None);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::JudgeTargetLock => {
                self.units[actor].enemy_state.locked_target =
                    self.select_official_enemy_target(actor);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::JudgeChargeBehead => {
                self.units[actor].enemy_state.locked_target =
                    self.select_official_enemy_target(actor);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::JudgeBeheadUltimate {
                locked_bp,
                other_bp,
                sp_hit_milli,
            } => {
                let locked = self.units[actor].enemy_state.locked_target.take();
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .collect();
                let targets: Vec<_> = allies
                    .iter()
                    .map(|&u| {
                        let m = if Some(u) == locked {
                            locked_bp
                        } else {
                            other_bp
                        };
                        (u, m, sp_hit_milli)
                    })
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
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_flame_reaver_summon_attack(
        &mut self,
        actor: usize,
        aoe: bool,
        main_bp: u32,
        adj_bp: u32,
        sp_hit_milli: u32,
    ) {
        let alive_vessels = self
            .enemies()
            .filter(|&u| {
                u != actor
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(actor)
            })
            .count();
        if alive_vessels < 4 {
            self.summon_specific_enemy(actor, "403202111", None);
        }
        if aoe {
            let targets: Vec<_> = self
                .allies()
                .filter(|&u| self.can_enemy_target(u))
                .map(|u| (u, main_bp, sp_hit_milli))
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
        } else if let Some(primary) = self.select_official_enemy_target(actor) {
            let mut targets = vec![(primary, main_bp, sp_hit_milli)];
            for adj in self.as_adjacent_allies(primary) {
                targets.push((adj, adj_bp, sp_hit_milli));
            }
            self.resolve_official_enemy_multi_hit(
                actor,
                primary,
                &targets,
                Element::Physical,
                None,
            );
        }
    }

    fn as_pollux_apply_decay(&mut self, _actor: usize, ally: usize, decay_bp: u32) {
        if self.units[ally].hp <= 1 {
            return;
        }
        let loss = percentage_of(self.effective_max_hp(ally), decay_bp);
        self.units[ally].hp = self.units[ally].hp.saturating_sub(loss).max(1);
    }
}
