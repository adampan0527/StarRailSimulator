//! Apocalyptic Shadow Planarcadia bosses (SparkleCon 5014014 & Pom-Pom King 5014024):
//! passive definitions, kit construction, AI selection, skill resolution, and lifecycle hooks.

use crate::{
    BattleError, EventKind, StatusKind,
    battle::{Battle, Kit, resolve::gauge_for, support::percentage_of},
    fixture::Element,
    rng::Rng,
};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
    EnemyTurnFlow, OfficialEnemyKit,
    catalog::RawEnemy,
    kit::{EliteKitSpec, find_skill, param_bp, param_u16_bp, param_u32, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    SparkleCon,
    PomPomKing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Passive {
    SparkleConBoss {
        steadfast_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u16,
        pk_clear_toughness: u16,
        pk_clear_hp_bp: u32,
        pk_clear_vuln_bp: u32,
    },
    PomPomKingBoss {
        steadfast_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u16,
        steam_dmg_bp: u32,
        p1_antibac_stacks: u8,
        p2_antibac_stacks: u8,
        antibac_dr_bp: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    SparkleConStartPk,
    SparkleConPushStream {
        advance_bp: u16,
    },
    PomPomSteamWash,
    PomPomPunchlineAoe {
        multiplier_bp: u32,
        punchline: u32,
        sp_hit_milli: u32,
    },
    PomPomChargeSweep,
    PomPomSaturatedSweep {
        multiplier_bp: u32,
        punchline: u32,
        sp_hit_milli: u32,
    },
}

fn skill_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::ApocalypticShadow(super::Skill::Erxiang(skill))
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "5014014" => build_5014014(raw),
        "5014024" => build_5014024(raw),
        _ => Ok(None),
    }
}

fn build_5014014(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501401401")?; // [3.5], sp=10
    let s2 = find_skill(raw, "501401402")?; // [3.5], sp=10
    let s3 = find_skill(raw, "501401403")?; // 抬你上麦
    let s4 = find_skill(raw, "501401404")?; // [0.25, 0.25, 1]
    let sp1 = find_skill(raw, "501401409")?; // [..., 600, 0.1]
    let ex1 = find_skill(raw, "501401411")?; // [0.5, 1, 1.5]
    let pk_clear_t = u16::try_from(param_u32(raw, sp1, 7)? / 3).unwrap_or(200);
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: skill_action(Skill::SparkleConStartPk),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: skill_action(Skill::SparkleConPushStream {
                advance_bp: param_u16_bp(raw, s4, 0)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::Erxiang(
            Ai::SparkleCon,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["5012040".into(), "5012050".into()],
        passive: EnemyPassiveKind::AsErxiang(Passive::SparkleConBoss {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp: param_u16_bp(raw, ex1, 2)?,
            pk_clear_toughness: pk_clear_t,
            pk_clear_hp_bp: param_bp(raw, sp1, 8)?,
            pk_clear_vuln_bp: 5_000,
        }),
        skills,
    }))
}

fn build_5014024(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501402401")?; // [3, 0], sp=10
    let s2 = find_skill(raw, "501402402")?; // [3, 3], sp=10
    let s3 = find_skill(raw, "501402403")?; // [0.3, 2, 0.44, 0.1, 4, 0.22]
    let s4 = find_skill(raw, "501402404")?; // [1.5, 1, 0.02, 5, 2, 1], sp=10
    let s5 = find_skill(raw, "501402405")?; // []
    let s6 = find_skill(raw, "501402406")?; // [5, 8], sp=15
    let ex1 = find_skill(raw, "501402411")?; // [0.5, 1, 1.5]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: skill_action(Skill::PomPomPunchlineAoe {
                multiplier_bp: param_bp(raw, s2, 0)?,
                punchline: param_u32(raw, s2, 1)?,
                sp_hit_milli: sp_milli(raw, s2)?,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: skill_action(Skill::PomPomSteamWash),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: skill_action(Skill::PomPomPunchlineAoe {
                multiplier_bp: param_bp(raw, s4, 0)?,
                punchline: param_u32(raw, s4, 3)?,
                sp_hit_milli: sp_milli(raw, s4)?,
            }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: skill_action(Skill::PomPomChargeSweep),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: skill_action(Skill::PomPomSaturatedSweep {
                multiplier_bp: param_bp(raw, s6, 0)?,
                punchline: param_u32(raw, s6, 1)?,
                sp_hit_milli: sp_milli(raw, s6)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::Erxiang(
            Ai::PomPomKing,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["5013040".into(), "5013050".into()],
        passive: EnemyPassiveKind::AsErxiang(Passive::PomPomKingBoss {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp: param_u16_bp(raw, ex1, 2)?,
            steam_dmg_bp: param_bp(raw, s3, 0)?,
            p1_antibac_stacks: u8::try_from(param_u32(raw, s3, 1)?).unwrap_or(2),
            p2_antibac_stacks: u8::try_from(param_u32(raw, s3, 4)?).unwrap_or(4),
            antibac_dr_bp: param_bp(raw, s3, 5)?,
        }),
        skills,
    }))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::SparkleCon => select_sparkle_con(state, ctx),
        Ai::PomPomKing => select_pom_pom(state, ctx),
    }
}

fn select_sparkle_con(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    let p2 = state.boss_phase >= 2;
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(if p2 { 1 } else { 0 })
        }
        2 => {
            if ctx.has_more_actions {
                Some(if p2 { 0 } else { 1 })
            } else {
                state.ai_flag = 3;
                Some(2) // Skill03 start PK
            }
        }
        3 if ctx.living_own_summons > 0 => Some(3), // Skill04 push stream
        _ => {
            state.ai_flag = 1;
            Some(if p2 { 0 } else { 1 })
        }
    }
}

fn select_pom_pom(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0)
            }
            2 => {
                if ctx.has_more_actions {
                    Some(0)
                } else {
                    state.ai_flag = 3;
                    Some(2) // Skill03 steam wash
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(0)
            }
            _ => {
                if ctx.has_more_actions {
                    Some(0)
                } else {
                    state.ai_flag = 3;
                    Some(1) // Skill02 AoE
                }
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(3) // Skill04
            }
            2 => {
                if ctx.has_more_actions {
                    Some(0)
                } else {
                    state.ai_flag = 3;
                    Some(1)
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(1)
            }
            4 => {
                if ctx.has_more_actions {
                    Some(1)
                } else {
                    state.ai_flag = 5;
                    Some(4) // Skill05 charge sweep
                }
            }
            5 => {
                state.ai_flag = 1;
                Some(5) // Skill06 saturated sweep
            }
            _ => {
                state.ai_flag = 1;
                Some(0)
            }
        }
    }
}

impl Battle<'_> {
    pub(in crate::battle::enemy::apocalyptic_shadow) fn resolve_as_erxiang_skill(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::SparkleConStartPk => {
                self.units[actor].enemy_state.enhanced_state = true;
                self.units[actor].enemy_state.toughness_locked = true;
                self.summon_specific_enemy(actor, "5012040", None);
                self.summon_specific_enemy(actor, "5012050", None);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::SparkleConPushStream { advance_bp } => {
                let delta = gauge_for(advance_bp);
                let adds: Vec<_> = self
                    .enemies()
                    .filter(|&u| {
                        u != actor
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                for add in adds {
                    let next = self.units[add].gauge_quanta.saturating_sub(delta);
                    self.shift_gauge(actor, add, next, true);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::PomPomSteamWash => {
                if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                    && let EnemyPassiveKind::AsErxiang(Passive::PomPomKingBoss {
                        steadfast_dr_bp,
                        steam_dmg_bp,
                        p1_antibac_stacks,
                        p2_antibac_stacks,
                        antibac_dr_bp,
                        ..
                    }) = kit.passive
                {
                    let stacks = if self.units[actor].enemy_state.boss_phase >= 2 {
                        p2_antibac_stacks
                    } else {
                        p1_antibac_stacks
                    };
                    let st = &mut self.units[actor].enemy_state;
                    st.enhanced_state = true;
                    st.aux_counter = stacks;
                    st.enhanced_damage_bonus_bp = steam_dmg_bp;
                    st.damage_reduction_bp =
                        steadfast_dr_bp.saturating_add(antibac_dr_bp).min(9_000);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::PomPomPunchlineAoe {
                multiplier_bp,
                punchline,
                sp_hit_milli,
            }
            | Skill::PomPomSaturatedSweep {
                multiplier_bp,
                punchline,
                sp_hit_milli,
            } => {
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
                        Element::Quantum,
                        None,
                    );
                }
                self.grant_punchline_from_enemy(actor, punchline);
                EnemyTurnFlow::Continue
            }
            Skill::PomPomChargeSweep => {
                self.units[actor].enemy_state.toughness_locked = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
        }
    }

    pub(in crate::battle) fn init_as_erxiang_wave(&mut self, boss: usize, passive: Passive) {
        match passive {
            Passive::SparkleConBoss { .. } => {
                self.units[boss].enemy_state.toughness_locked = true;
            }
            Passive::PomPomKingBoss { .. } => {
                self.units[boss].enemy_state.toughness_locked = true;
                self.summon_specific_enemy(boss, "5013040", None);
                self.summon_specific_enemy(boss, "5013050", None);
            }
        }
    }

    pub(in crate::battle) fn as_erxiang_on_weakness_broken(
        &mut self,
        actor: usize,
        target: usize,
    ) -> bool {
        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsErxiang(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        match passive {
            Passive::SparkleConBoss {
                broken_vuln_bp,
                break_delay_bp,
                ..
            }
            | Passive::PomPomKingBoss {
                broken_vuln_bp,
                break_delay_bp,
                ..
            } => {
                self.as_apply_steadfast_break(actor, target, broken_vuln_bp, break_delay_bp);
                true
            }
        }
    }

    pub(in crate::battle) fn as_erxiang_on_break_recovered(&mut self, actor: usize) -> bool {
        let passive = match &self.plan.units[actor].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsErxiang(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        match passive {
            Passive::SparkleConBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            }
            | Passive::PomPomKingBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                self.as_restore_steadfast(actor, steadfast_dr_bp, broken_vuln_bp);
                true
            }
        }
    }

    pub(in crate::battle) fn as_erxiang_on_defeated(&mut self, dead: usize, killer: usize) -> bool {
        if let Kit::OfficialEnemy(kit) = &self.plan.units[dead].kit
            && matches!(kit.passive, EnemyPassiveKind::AsErxiang(_))
        {
            self.as_dismiss_owned_summons(dead);
            return true;
        }
        let Some(boss) = self.units[dead].enemy_state.summon_owner else {
            return false;
        };
        if self.units[boss].hp == 0 {
            return false;
        }
        let passive = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsErxiang(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        let remaining_adds = self
            .enemies()
            .filter(|&u| {
                u != boss
                    && u != dead
                    && self.units[u].hp > 0
                    && self.units[u].enemy_state.summon_owner == Some(boss)
            })
            .count();
        match passive {
            Passive::SparkleConBoss {
                pk_clear_toughness,
                pk_clear_hp_bp,
                pk_clear_vuln_bp,
                ..
            } => {
                if remaining_adds == 0 {
                    self.units[boss].enemy_state.enhanced_state = false;
                    self.units[boss].enemy_state.toughness_locked = false;
                    self.units[boss].enemy_state.incoming_vulnerability_bp = self.units[boss]
                        .enemy_state
                        .incoming_vulnerability_bp
                        .saturating_add(pk_clear_vuln_bp);
                    let cap = self.skill_point_cap();
                    self.skill_points = self.skill_points.saturating_add(2).min(cap);
                    let loss = percentage_of(self.effective_max_hp(boss), pk_clear_hp_bp);
                    self.units[boss].hp = self.units[boss].hp.saturating_sub(loss).max(1);
                    if self.units[boss].toughness > 0 {
                        let next_t = self.units[boss]
                            .toughness
                            .saturating_sub(pk_clear_toughness);
                        self.set_toughness(killer, boss, next_t);
                        if next_t == 0 {
                            self.on_enemy_weakness_broken(killer, boss);
                        }
                    }
                }
                true
            }
            Passive::PomPomKingBoss {
                steadfast_dr_bp, ..
            } => {
                self.units[boss].enemy_state.aux_counter =
                    self.units[boss].enemy_state.aux_counter.saturating_sub(1);
                if self.units[boss].enemy_state.aux_counter == 0 {
                    self.units[boss].enemy_state.enhanced_state = false;
                    self.units[boss].enemy_state.damage_reduction_bp = steadfast_dr_bp;
                }
                if remaining_adds == 0 {
                    self.units[boss].enemy_state.toughness_locked = false;
                }
                let loss = percentage_of(self.effective_max_hp(boss), 1_000);
                self.units[boss].hp = self.units[boss].hp.saturating_sub(loss).max(1);
                if self.units[boss].toughness > 0 {
                    let next_t = self.units[boss].toughness.saturating_sub(120);
                    self.set_toughness(killer, boss, next_t);
                    if next_t == 0 {
                        self.on_enemy_weakness_broken(killer, boss);
                    }
                }
                true
            }
        }
    }

    pub(in crate::battle) fn as_erxiang_on_phase_changed(
        &mut self,
        target: usize,
        _new_phase: u8,
    ) -> bool {
        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsErxiang(p) => p,
                _ => return false,
            },
            _ => return false,
        };
        match passive {
            Passive::SparkleConBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                self.as_restore_steadfast(target, steadfast_dr_bp, broken_vuln_bp);
                self.units[target].enemy_state.toughness_locked = true;
                true
            }
            Passive::PomPomKingBoss {
                steadfast_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                self.as_restore_steadfast(target, steadfast_dr_bp, broken_vuln_bp);
                self.units[target].enemy_state.toughness_locked = true;
                self.summon_specific_enemy(target, "5013040", None);
                self.summon_specific_enemy(target, "5013050", None);
                true
            }
        }
    }
}
