//! Official enemy skill action resolution batch 4.

use super::super::super::Battle;
use super::super::super::Kit;
use super::super::super::resolve::DamageScale;
use super::super::super::resolve::Hit;
use super::super::EnemyDotScale;
use super::super::EnemyOnHit;
use super::super::EnemyPassiveKind;
use super::super::{EnemyCounterSpec, EnemySkillAction, EnemyTurnFlow, OfficialEnemyKit};
use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::fixture::Element;

impl Battle<'_> {
    pub(super) fn resolve_enemy_action_part_22(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::W5GuardianStrike {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => Some({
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
            }),
            EnemySkillAction::Jarilo(skill) => Some(self.resolve_jarilo_skill(actor, skill)),
            EnemySkillAction::Luofu(skill) => Some(self.resolve_luofu_skill(actor, kit, skill)),
            EnemySkillAction::Penacony(skill) => {
                Some(self.resolve_penacony_skill(actor, kit, skill))
            }
            EnemySkillAction::SplitAllAttack {
                element,
                hit_count,
                per_hit_split_bp,
                final_hit_split_bp,
                multiplier_bp,
                sp_hit_milli,
                end_turn,
                clear_enhanced_after,
            } => Some({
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
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_23(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::SummonAllies {
                count,
                grant_extra_action,
                inherit_current_hp,
                delay_ratios_bp,
            } => Some({
                self.notify_active_ability(actor);
                self.summon_official_enemies(actor, count, inherit_current_hp, &delay_ratios_bp);
                self.finish_enemy_action();
                if grant_extra_action {
                    EnemyTurnFlow::GrantExtra(1)
                } else {
                    EnemyTurnFlow::Continue
                }
            }),
            EnemySkillAction::Amphoreus(skill) => {
                Some(self.resolve_amphoreus_skill(actor, kit, skill))
            }
            EnemySkillAction::Erxiang(skill) => Some(self.resolve_erxiang_skill(actor, kit, skill)),
            EnemySkillAction::ApocalypticShadow(skill) => {
                Some(self.resolve_apocalyptic_shadow_skill(actor, kit, skill))
            }
            EnemySkillAction::SvarogArmCapture {
                max_hp_ratio_bp,
                sp_hit_milli,
            } => Some({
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
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_24(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::SvarogArmSqueeze {
                max_hp_ratio_bp,
                sp_hit_milli,
            } => Some({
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
            }),
            EnemySkillAction::SvarogArmOverload => Some({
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
            }),
            EnemySkillAction::SvarogArmSelfDestruct {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => Some({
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
            }),
            EnemySkillAction::SvarogArmWait => Some({
                self.notify_active_ability(actor);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_25(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::XuanluYellowTwigBuff { attack_bp, turns } => Some({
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
            }),
            EnemySkillAction::XuanluYellowTwigCounter => Some({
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
            }),
            EnemySkillAction::XuanluFruitTwigGrow { is_final } => Some({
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
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_26(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::SamStingAttack {
                element,
                multiplier_bp,
                sp_hit_milli,
                wind_shear_bp,
                wind_shear_turns,
            } => Some({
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
            }),
            EnemySkillAction::ArgentiHonoredBuff {
                dmg_per_stack_bp,
                normal_stacks,
                soulfreed_stacks,
            } => Some({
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
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_27(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::ArgentiSpeartipAttack {
                normal_multiplier_bp,
                soulfreed_multiplier_bp,
                sp_hit_milli,
            } => Some({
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
            }),
            EnemySkillAction::ArgentiShieldBarrier => Some({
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
            }),
            EnemySkillAction::SingleSplitAttack {
                element,
                multiplier_bp,
                splits,
                sp_hit_milli,
                on_hit,
            } => Some({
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
            }),
            _ => None,
        }
    }

    pub(super) fn resolve_enemy_action_part_28(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        action: EnemySkillAction,
    ) -> Option<EnemyTurnFlow> {
        let _ = kit;
        match action {
            EnemySkillAction::BlastSplitAttack {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                splits,
                sp_hit_milli,
                adjacent_sp_hit_milli,
                on_hit,
            } => Some({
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
            }),
            EnemySkillAction::AllSplitAttack {
                element,
                multiplier_bp,
                splits,
                sp_hit_milli,
                on_hit,
            } => Some({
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
            }),
            EnemySkillAction::DeathTombIdle => Some(EnemyTurnFlow::EndTurn),
            EnemySkillAction::AquilaPartIdle => Some({
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }),
            _ => None,
        }
    }
}
