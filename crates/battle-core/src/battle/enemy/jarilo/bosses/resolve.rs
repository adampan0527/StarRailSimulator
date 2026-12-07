//! Battle skill resolution for Jarilo-VI Belobog bosses (Cocolia, Gepard, Bronya, Svarog).
//! Each boss has its own concise helper to stay under the function length limit.

use crate::{
    DamageKind, EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{EnemyDebuffKind, EnemyOnHit, EnemyTurnFlow},
        resolve::{DamageScale, Hit},
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::jarilo) fn resolve_jarilo_boss_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::CocoliaChillingSpikes { .. }
            | Skill::CocoliaSummonIceEdges
            | Skill::CocoliaCharge { .. }
            | Skill::CocoliaPunishment { .. } => self.resolve_cocolia_skill(actor, skill),
            Skill::GepardSummonAndLock { .. }
            | Skill::GepardBarrierAllTeammates
            | Skill::GepardFrigidWaterfall { .. } => self.resolve_gepard_skill(actor, skill),
            Skill::BronyaRedeployTeammate | Skill::BronyaSummonGuards => {
                self.resolve_bronya_skill(actor, skill)
            }
            Skill::SvarogSummonArm | Skill::SvarogBombardment { .. } => {
                self.resolve_svarog_skill(actor, skill)
            }
        }
    }

    fn resolve_cocolia_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::CocoliaChillingSpikes {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    // Boss_Cocolia_P1_Skill06_Phase02: 7 hits [0.2, 0.3, 0.1, 0.1, 0.1, 0.1, 0.1].
                    self.resolve_official_enemy_ratio_split_single(
                        actor,
                        target,
                        element,
                        &[2_000, 3_000, 1_000, 1_000, 1_000, 1_000, 1_000],
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::CocoliaSummonIceEdges => {
                self.notify_active_ability(actor);
                // Boss_Cocolia_P1_Skill02_Phase02: summon 1002011 (delay 0) and 1002012 (delay 0.5).
                let slot1 = self.enemies().find(|&unit| {
                    unit != actor
                        && self.units[unit].hp == 0
                        && self.units[unit].enemy_state.dormant_summon
                        && self.is_official_enemy_id(unit, "1002011")
                });
                if let Some(slot) = slot1 {
                    self.activate_dormant_summon(actor, slot, false, None);
                    self.units[slot].gauge_quanta = 0; // DelayRatio = 0
                }
                let slot2 = self.enemies().find(|&unit| {
                    unit != actor
                        && self.units[unit].hp == 0
                        && self.units[unit].enemy_state.dormant_summon
                        && self.is_official_enemy_id(unit, "1002012")
                });
                if let Some(slot) = slot2 {
                    self.activate_dormant_summon(actor, slot, false, Some(5_000));
                }
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            Skill::CocoliaCharge { damage_bonus_bp } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.enhanced_damage_bonus_bp = damage_bonus_bp;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            Skill::CocoliaPunishment {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    // Boss_Cocolia_P1_Skill03_Phase02: 3 hits [0.33, 0.33, 0.34] across AllEnemy.
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        primary,
                        &targets,
                        element,
                        &[3_300, 3_300, 3_400],
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                let had_charge = self.units[actor].enemy_state.enhanced_state
                    || self.units[actor].enemy_state.enhanced_damage_bonus_bp > 0;
                self.units[actor].enemy_state.enhanced_state = false;
                self.units[actor].enemy_state.enhanced_damage_bonus_bp = 0;
                if had_charge {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                EnemyTurnFlow::EndTurn
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_gepard_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::GepardSummonAndLock { lock_turns } => {
                self.notify_active_ability(actor);
                let _ = lock_turns;
                // Monster_W1_Gepard_00_Skill12_Phase02:
                // aux_counter==1 -> summon 1x 1002030 (DelayRatio=0), flip to 0;
                // aux_counter==0 -> summon up to 2x 1002050, flip to 1.
                let counter = self.units[actor].enemy_state.aux_counter;
                let count_teammates = |b: &Self| {
                    b.enemies()
                        .filter(|&u| u != actor && b.units[u].hp > 0)
                        .count()
                };
                if counter == 0 {
                    for _ in 0..2 {
                        if count_teammates(self) <= 3 {
                            let slot = self.enemies().find(|&unit| {
                                unit != actor
                                    && self.units[unit].hp == 0
                                    && self.units[unit].enemy_state.dormant_summon
                                    && self.is_official_enemy_id(unit, "1002050")
                            });
                            if let Some(slot) = slot {
                                self.activate_dormant_summon(actor, slot, false, None);
                            }
                        }
                    }
                    self.units[actor].enemy_state.aux_counter = 1;
                } else {
                    if count_teammates(self) <= 3 {
                        let slot = self.enemies().find(|&unit| {
                            unit != actor
                                && self.units[unit].hp == 0
                                && self.units[unit].enemy_state.dormant_summon
                                && self.is_official_enemy_id(unit, "1002030")
                        });
                        if let Some(slot) = slot {
                            self.activate_dormant_summon(actor, slot, false, None);
                            self.units[slot].gauge_quanta = 0; // DelayRatio = 0
                        }
                    }
                    self.units[actor].enemy_state.aux_counter = 0;
                }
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
            Skill::GepardBarrierAllTeammates => {
                self.notify_active_ability(actor);
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                    .collect();
                for teammate in teammates {
                    if !self.units[teammate].enemy_state.barrier_active {
                        self.units[teammate].enemy_state.barrier_active = true;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::Barrier),
                            Some(actor),
                            Some(teammate),
                        );
                    }
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::GepardFrigidWaterfall {
                element,
                multiplier_bp,
                sp_hit_milli,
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
                        &[10_000],
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::EndTurn
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_bronya_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::BronyaRedeployTeammate => {
                self.notify_active_ability(actor);
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                    .collect();
                if !teammates.is_empty() {
                    let chosen = teammates[self.random_index(teammates.len())];
                    // Monster_W1_Bronya_00_Skill02_Phase02: DispelStatus + SetActionDelay(0).
                    let st = &mut self.units[chosen];
                    st.debuffs.clear();
                    st.skill_dots.clear();
                    st.break_dots.clear();
                    st.shocks.clear();
                    st.frozen = None;
                    st.entanglement = None;
                    self.advance_ally_immediate(actor, chosen);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::BronyaSummonGuards => {
                self.notify_active_ability(actor);
                // Monster_W1_Bronya_00_Skill03_Phase02:
                // Bronya_SummonMode==0 (!aux_flag) -> summon 1002040 + 1002050, set mode=1;
                // Bronya_SummonMode==1 (aux_flag) -> alternate 1002040 / 1002050 with DelayRatio=0.
                if !self.units[actor].enemy_state.aux_flag {
                    for id in ["1002040", "1002050"] {
                        let slot = self.enemies().find(|&unit| {
                            unit != actor
                                && self.units[unit].hp == 0
                                && self.units[unit].enemy_state.dormant_summon
                                && self.is_official_enemy_id(unit, id)
                        });
                        if let Some(slot) = slot {
                            self.activate_dormant_summon(actor, slot, false, None);
                        }
                    }
                    self.units[actor].enemy_state.aux_flag = true;
                } else {
                    let id = if self.units[actor].enemy_state.aux_counter == 0 {
                        self.units[actor].enemy_state.aux_counter = 1;
                        "1002040"
                    } else {
                        self.units[actor].enemy_state.aux_counter = 0;
                        "1002050"
                    };
                    let slot = self.enemies().find(|&unit| {
                        unit != actor
                            && self.units[unit].hp == 0
                            && self.units[unit].enemy_state.dormant_summon
                            && self.is_official_enemy_id(unit, id)
                    });
                    if let Some(slot) = slot {
                        self.activate_dormant_summon(actor, slot, false, None);
                        self.units[slot].gauge_quanta = 0; // DelayRatio = 0
                    }
                }
                self.refresh_bronya_weakness_lock();
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_svarog_summon_arm(&mut self, actor: usize) -> EnemyTurnFlow {
        self.notify_active_ability(actor);
        let slot = self.enemies().find(|&unit| {
            unit != actor
                && self.units[unit].hp == 0
                && self.units[unit].enemy_state.dormant_summon
                && self.is_official_enemy_id(unit, "1012040")
        });
        if let Some(slot) = slot {
            self.activate_dormant_summon(actor, slot, false, None);
            self.units[slot].gauge_quanta = 0; // DelayRatio = 0
        }
        self.finish_enemy_action();
        EnemyTurnFlow::Continue
    }

    fn resolve_svarog_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::SvarogSummonArm => self.resolve_svarog_summon_arm(actor),
            Skill::SvarogBombardment {
                element,
                hit_count,
                per_hit_multiplier_bp,
                per_hit_sp_milli,
                def_down_chance_bp,
                def_down_bp,
                def_down_turns,
            } => {
                // Monster_W1_GS_Svarog_Skill04_Phase02: 12 random hits (20% ATK, 2 SP each)
                // + 100% base chance 30% DEF Down for 2 turns on all allies.
                let initial_targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = initial_targets.first() {
                    let shielded: Vec<_> = initial_targets
                        .iter()
                        .map(|&unit| (unit, self.shield_amount(unit) > 0))
                        .collect();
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
                    let mut sp_per_target: Vec<(usize, u32)> =
                        initial_targets.iter().map(|&u| (u, 0_u32)).collect();
                    for _ in 0..hit_count {
                        let live: Vec<_> = self
                            .party_units()
                            .filter(|&unit| self.can_enemy_target(unit))
                            .collect();
                        if live.is_empty() {
                            break;
                        }
                        let target = live[self.random_index(live.len())];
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
                        if let Some(entry) = sp_per_target.iter_mut().find(|(u, _)| *u == target) {
                            entry.1 = entry.1.saturating_add(per_hit_sp_milli);
                        }
                    }
                    let def_down = Some(EnemyOnHit::Debuff {
                        kind: EnemyDebuffKind::DefenseDown,
                        base_chance_bp: def_down_chance_bp,
                        magnitude_bp: def_down_bp,
                        turns: def_down_turns,
                    });
                    for &target in &initial_targets {
                        if self.units[target].hp > 0 {
                            self.apply_enemy_post_hit_effects(actor, target, def_down);
                        }
                    }
                    self.finish_enemy_action();
                    self.on_enemy_attack_completed(actor);
                    for (target, total_sp) in sp_per_target {
                        let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
                        if self.units[energy_recipient].hp > 0 && total_sp > 0 {
                            self.gain_energy(actor, energy_recipient, total_sp);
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
                                mechanics.after_enemy_attack_seen(
                                    self,
                                    owner,
                                    actor,
                                    target,
                                    was_shielded,
                                );
                            }
                        }
                    }
                    self.resolve_follow_ups();
                    self.notify_enemies_enemy_attacked();
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
