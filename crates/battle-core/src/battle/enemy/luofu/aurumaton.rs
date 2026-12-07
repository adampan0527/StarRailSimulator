//! Xianzhou Luofu Aurumaton enemy family: kit construction, AI selection, and skill resolution.
//! Does not contain non-Luofu enemies or shared combat formulas.

use crate::{
    BattleError, EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{
            EliteAiKind, EnemyActionSelector, EnemyDebuffKind, EnemyOnHit, EnemyPassiveKind,
            EnemySkillAction, EnemySkillPlan, EnemyTurnFlow,
            catalog::{RawEnemy, scaled_u32, scaled_u64},
            kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
            runtime::{EnemyRuntimeState, EnemySelectContext},
        },
    },
    fixture::Element,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    AurumatonGatekeeper,
    AurumatonSpectralEnvoy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    SanctionDread {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: EnemyOnHit,
    },
    SanctionEnchainment {
        element: Element,
        hit_ratios_bp: [u16; 2],
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
        on_hit: EnemyOnHit,
    },
    EnvoySkyfall {
        element: Element,
        base_multiplier_bp: u32,
        bonus_multiplier_bp: u32,
        base_sp_hit_milli: u32,
        bonus_sp_hit_milli: u32,
    },
}

fn family_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Luofu(super::Skill::Aurumaton(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match ai {
        Ai::AurumatonGatekeeper => select_aurumaton_gatekeeper(state, ctx),
        Ai::AurumatonSpectralEnvoy => select_aurumaton_spectral_envoy(state),
    }
}

fn select_aurumaton_gatekeeper(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    {
        if state.ai_flag == 2 {
            if ctx.has_more_actions {
                Some(1) // Skill02 戒退
            } else {
                Some(2) // Skill03 缚束
            }
        } else {
            Some(0) // Skill01 儆惧
        }
    }
}
fn select_aurumaton_spectral_envoy(state: &mut EnemyRuntimeState) -> Option<usize> {
    {
        if state.aux_flag {
            return Some(3); // Skill04/Skill06 天坠
        }
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 剖判
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 镇魂 (prefers non-StrongReverberation)
            }
            3 => {
                state.ai_flag = 4;
                Some(1) // Skill02 镇魂
            }
            _ => {
                state.ai_flag = 1;
                Some(2) // Skill03 转阴阳 (AoE Reverberation)
            }
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "2013010" => build_2013010(raw),
        "2013020" => build_2013020(raw),
        "2012010" => build_2012010(raw),
        "2002010" => build_2002010(raw),
        _ => Ok(None),
    }
}

fn build_2013010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let sp = find_skill(raw, "201301001")?; // 奉辞罚罪 params=[30]
    let s1 = find_skill(raw, "201301002")?; // 儆惧 params=[1.5, 0.6, 0.2, 2], spHit=5
    let s2 = find_skill(raw, "201301003")?; // 戒退 params=[3], spHit=10
    let s3 = find_skill(raw, "201301004")?; // 缚束 params=[5, 1, 1, 0.5], spHit=15 (0.2 + 0.8)
    let speed_delta = sp.params.first().copied().ok_or_else(|| {
        BattleError::InvalidInput(format!("enemy {} skill {} missing speed", raw.id, sp.id))
    })?;
    let speed_bonus_micros = scaled_u64(speed_delta * 1_000_000.0, "speedDelta", &raw.id)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: family_action(Skill::SanctionDread {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: EnemyOnHit::Debuff {
                    kind: EnemyDebuffKind::Weaken,
                    base_chance_bp: param_bp(raw, s1, 1)?,
                    magnitude_bp: param_bp(raw, s1, 2)?,
                    turns: param_turns(raw, s1, 3)?,
                },
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: family_action(Skill::SanctionEnchainment {
                element: Element::Imaginary,
                hit_ratios_bp: [2_000, 8_000],
                total_multiplier_bp: param_bp(raw, s3, 0)?,
                total_sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: EnemyOnHit::Imprisonment {
                    base_chance_bp: param_bp(raw, s3, 1)?,
                    delay_bp: param_u16_bp(raw, s3, 3)?,
                    slow_bp: 1_000,
                },
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Aurumaton(
            Ai::AurumatonGatekeeper,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["2012010".into(), "2012010".into()],
        passive: EnemyPassiveKind::SanctionRate { speed_bonus_micros },
        skills,
    }))
}
fn build_2013020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "201302001")?; // 剖判 params=[3], spHit=10
    let s2 = find_skill(raw, "201302002")?; // 镇魂 params=[3.6, 0.7, 2], spHit=10
    let s3 = find_skill(raw, "201302003")?; // 转阴阳 params=[3, 0.35, 2], spHit=10
    let s4 = find_skill(raw, "201302004")?; // 天坠 params=[4, 2], spHit=20
    let s6 = find_skill(raw, "201302006")?; // 天坠(无震荡) params=[4], spHit=10
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::SingleAttackPreferNonStrongReverberation {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: Some(EnemyOnHit::Reverberation {
                    base_chance_bp: param_bp(raw, s2, 1)?,
                    turns: param_turns(raw, s2, 2)?,
                    shake_delay_bp: 7_000,
                }),
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: Some(EnemyOnHit::Reverberation {
                    base_chance_bp: param_bp(raw, s3, 1)?,
                    turns: param_turns(raw, s3, 2)?,
                    shake_delay_bp: 7_000,
                }),
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: family_action(Skill::EnvoySkyfall {
                element: Element::Physical,
                base_multiplier_bp: param_bp(raw, s4, 0)?,
                bonus_multiplier_bp: param_bp(raw, s4, 1)?,
                base_sp_hit_milli: sp_milli(raw, s6)?,
                bonus_sp_hit_milli: sp_milli(raw, s4)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Aurumaton(
            Ai::AurumatonSpectralEnvoy,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::EnvoySoulLock,
        skills,
    }))
}
fn build_2012010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "201201001")?; // 宵明 params=[1.5, 0.8, 0.3, 2], spHit=5
    let sp = find_skill(raw, "201201002")?; // 烛花 params=[0.4, 1, 0.3, 2, 30]
    let stance_raw = sp.params.get(4).copied().ok_or_else(|| {
        BattleError::InvalidInput(format!("enemy {} skill {} missing param[4]", raw.id, sp.id))
    })?;
    let toughness = u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id)))?;
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::AllAttackRandomDebuff {
            element: Element::Fire,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            debuff: EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::DefenseDown,
                base_chance_bp: param_bp(raw, s1, 1)?,
                magnitude_bp: param_bp(raw, s1, 2)?,
                turns: param_turns(raw, s1, 3)?,
            },
            max_targets_gt2: 2,
            max_targets_le2: 1,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DeathrattleExplodeAllTeammates {
            element: Element::Fire,
            caster_max_hp_ratio_bp: param_bp(raw, sp, 0)?,
            toughness,
            def_down_chance_bp: param_bp(raw, sp, 1)?,
            def_down_bp: param_bp(raw, sp, 2)?,
            def_down_turns: param_turns(raw, sp, 3)?,
        },
        skills,
    }))
}
fn build_2002010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "200201001")?; // 云刃 params=[2.5, 1, 2, 0.25], spHit=15
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SingleAttack {
            element: Element::Wind,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            on_hit: Some(EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::Vulnerability,
                base_chance_bp: param_bp(raw, s1, 1)?,
                magnitude_bp: param_bp(raw, s1, 3)?,
                turns: param_turns(raw, s1, 2)?,
            }),
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    }))
}

impl Battle<'_> {
    pub(in crate::battle::enemy::luofu) fn resolve_aurumaton_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::SanctionDread {
                element,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
            } => {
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
                        element,
                        Some(on_hit),
                    );
                }
                self.advance_sanction_rate(actor);
                EnemyTurnFlow::Continue
            }
            Skill::SanctionEnchainment {
                element,
                hit_ratios_bp,
                total_multiplier_bp,
                total_sp_hit_milli,
                on_hit,
            } => {
                let preferred = self
                    .party_units()
                    .find(|&unit| self.can_enemy_target(unit) && !self.has_any_imprisonment(unit));
                if let Some(target) = preferred.or_else(|| self.select_official_enemy_target(actor))
                {
                    self.resolve_official_enemy_ratio_split_single(
                        actor,
                        target,
                        element,
                        &hit_ratios_bp,
                        total_multiplier_bp,
                        total_sp_hit_milli,
                        Some(on_hit),
                    );
                }
                if self.units[actor].enemy_state.enhanced_state {
                    let remaining_turns = self.units[actor].enemy_state.ai_phase.saturating_sub(1);
                    self.units[actor].enemy_state.ai_phase = remaining_turns;
                    if remaining_turns == 0 {
                        self.exit_sanction_mode(actor);
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::EnvoySkyfall {
                element,
                base_multiplier_bp,
                bonus_multiplier_bp,
                base_sp_hit_milli,
                bonus_sp_hit_milli,
            } => {
                let target = self.units[actor]
                    .enemy_state
                    .locked_target
                    .take()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .or_else(|| self.select_official_enemy_target(actor));
                self.units[actor].enemy_state.aux_flag = false;
                self.units[actor].enemy_state.extra_action_enabled = true;
                if let Some(target) = target {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(target),
                    );
                    let had_strong = self.has_strong_reverberation(target);
                    let multiplier_bp = if had_strong {
                        base_multiplier_bp.saturating_add(bonus_multiplier_bp)
                    } else {
                        base_multiplier_bp
                    };
                    let sp_hit_milli = if had_strong {
                        bonus_sp_hit_milli
                    } else {
                        base_sp_hit_milli
                    };
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    if had_strong && self.units[target].hp > 0 {
                        self.clear_strong_reverberation(target);
                    }
                }
                EnemyTurnFlow::Continue
            }
        }
    }
}
