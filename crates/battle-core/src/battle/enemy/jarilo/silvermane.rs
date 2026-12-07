//! Jarilo-VI Silvermane enemy family: kit construction, AI selection, and skill resolution.
//! Does not contain non-Jarilo enemies or shared combat formulas.

use crate::{
    BattleError,
    battle::{
        Battle,
        enemy::{
            EliteAiKind, EnemyActionSelector, EnemyCounterSpec, EnemyPassiveKind, EnemySkillAction,
            EnemySkillPlan, EnemyTurnFlow,
            catalog::RawEnemy,
            kit::{EliteKitSpec, find_skill, param_bp, param_turns, sp_milli},
            runtime::{EnemyRuntimeState, EnemySelectContext},
        },
    },
    fixture::Element,
    rng::Rng,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    SilvermaneLieutenant,
    Vagrant,
    SilvermaneCannoneer,
    SeniorStaffTeamLeader,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    TeamLeaderSummon {
        grunt_a_delay_bp: u32,
        grunt_b_delay_bp: u32,
        damage_per_stack_bp: u32,
    },
    TeamLeaderAppraisal,
}

fn family_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Jarilo(super::Skill::Silvermane(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::SilvermaneLieutenant => select_silvermane_lieutenant(state, ctx),
        Ai::Vagrant => select_vagrant(state, ctx),
        Ai::SilvermaneCannoneer => select_silvermane_cannoneer(state, ctx),
        Ai::SeniorStaffTeamLeader => select_senior_staff_team_leader(state, ctx),
    }
}

fn select_silvermane_lieutenant(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 突击
        }
        2 => {
            if ctx.living_teammates <= 3 {
                state.ai_flag = 3;
                Some(3) // Skill08 增援 (summon + extra action)
            } else {
                state.ai_flag = 4;
                Some(2) // Skill07 盾反 (field full at 5 enemies)
            }
        }
        3 => {
            state.ai_flag = 4;
            Some(2) // Skill07 盾反
        }
        _ => {
            state.ai_flag = 1;
            Some(1) // Skill06 穿刺 (clears counter stance)
        }
    }
}

fn select_vagrant(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    {
        let ready = state.skill_cooldowns.first().copied().unwrap_or(0) == 0;
        if let Some(cd) = state.skill_cooldowns.first_mut() {
            *cd = cd.saturating_sub(1);
        }
        if ready && ctx.has_vagrant_inspire_target {
            if let Some(cd) = state.skill_cooldowns.first_mut() {
                *cd = 1;
            }
            Some(1) // Skill02 鼓舞
        } else {
            Some(0) // Skill01 铲击
        }
    }
}

fn select_silvermane_cannoneer(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    {
        let ready = state.skill_cooldowns.first().copied().unwrap_or(1) == 0;
        if let Some(cd) = state.skill_cooldowns.first_mut() {
            *cd = cd.saturating_sub(1);
        }
        if state.supported_by.is_empty() && ready && ctx.has_unsupported_teammate {
            if let Some(cd) = state.skill_cooldowns.first_mut() {
                *cd = 1;
            }
            Some(1) // Skill02 掩护支援
        } else {
            Some(0) // Skill01 炮击
        }
    }
}

fn select_senior_staff_team_leader(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 处分
        }
        2 => {
            if ctx.has_more_actions {
                Some(0) // Skill01 处分
            } else {
                state.ai_flag = 3;
                if ctx.living_teammates <= 3 {
                    Some(4) // Skill05 团建
                } else {
                    Some(5) // Skill06 降本增效
                }
            }
        }
        3 => {
            state.ai_flag = 4;
            Some(3) // Skill04 720度考核
        }
        4 => {
            if ctx.has_more_actions {
                Some(0) // Skill01 处分
            } else {
                state.ai_flag = 5;
                Some(1) // Skill02 培训中…
            }
        }
        5 => {
            state.ai_flag = 6;
            Some(2) // Skill03 企业文化冲击
        }
        6 => {
            if ctx.has_more_actions {
                Some(0) // Skill01 处分
            } else {
                state.ai_flag = 7;
                if ctx.living_teammates <= 3 {
                    Some(4) // Skill05 团建
                } else {
                    Some(5) // Skill06 降本增效
                }
            }
        }
        7 => {
            state.ai_flag = 8;
            Some(3) // Skill04 720度考核
        }
        8 => {
            if ctx.has_more_actions {
                Some(0) // Skill01 处分
            } else {
                state.ai_flag = 1;
                Some(5) // Skill06 降本增效
            }
        }
        9 => {
            state.ai_flag = 4;
            if ctx.living_teammates <= 3 {
                Some(4) // Skill05 团建
            } else {
                Some(5) // Skill06 降本增效
            }
        }
        10 => {
            state.ai_flag = 6;
            Some(0) // Skill01 处分
        }
        _ => {
            state.ai_flag = 2;
            Some(0)
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "1003010" => build_1003010(raw),
        "1002020" => build_1002020(raw),
        "1002030" => build_1002030(raw),
        "8033010" => build_8033010(raw),
        "8032010" => build_8032010(raw),
        "8032020" => build_8032020(raw),
        _ => Ok(None),
    }
}

fn build_1003010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "100301001")?;
    let s6 = find_skill(raw, "100301002")?;
    let s7 = find_skill(raw, "100301003")?;
    let s8 = find_skill(raw, "100301004")?;
    let counter = EnemyCounterSpec {
        element: Element::Physical,
        multiplier_bp: param_bp(raw, s6, 0)?,
        sp_hit_milli: sp_milli(raw, s6)?,
    };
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
            id: s6.id.clone(),
            action: EnemySkillAction::ClearCounterAndSingleAttack {
                element: counter.element,
                multiplier_bp: counter.multiplier_bp,
                sp_hit_milli: counter.sp_hit_milli,
            },
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::EnterCounterStance { counter },
        },
        EnemySkillPlan {
            id: s8.id.clone(),
            action: EnemySkillAction::SummonAllies {
                count: 2,
                grant_extra_action: true,
                inherit_current_hp: false,
                delay_ratios_bp: [0, 0],
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Silvermane(
            Ai::SilvermaneLieutenant,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["1002040".into(), "1002040".into()],
        passive: EnemyPassiveKind::None,
        skills,
    }))
}
fn build_1002020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "100202001")?; // 铲击 params=[2.5], spHit=10
    let s2 = find_skill(raw, "100202002")?; // 鼓舞 params=[0.3, 0, 2]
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
            action: EnemySkillAction::InspireTeammate {
                attack_bonus_bp: param_bp(raw, s2, 0)?,
                turns: param_turns(raw, s2, 2)?,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Silvermane(
            Ai::Vagrant,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    }))
}
fn build_1002030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "100203001")?; // 炮击 params=[1.3, 1], spHit=10
    let s2 = find_skill(raw, "100203002")?; // 掩护支援 params=[]
    let sp = find_skill(raw, "100203003")?; // 掩护支援(天赋) params=[2.2, 1.5], spHit=12
    let s1_sp = sp_milli(raw, s1)?;
    let sp_sp = sp_milli(raw, sp)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Physical,
                main_multiplier_bp: param_bp(raw, s1, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s1, 1)?,
                sp_hit_milli: s1_sp,
                adjacent_sp_hit_milli: s1_sp,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::LinkSupportingFire,
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Silvermane(
            Ai::SilvermaneCannoneer,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::SupportingFire {
            element: Element::Physical,
            main_multiplier_bp: param_bp(raw, sp, 0)?,
            adjacent_multiplier_bp: param_bp(raw, sp, 1)?,
            sp_hit_milli: sp_sp,
            adjacent_sp_hit_milli: sp_sp,
        },
        skills,
    }))
}
fn build_8033010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "803301001")?; // 处分 params=[3.2], spHit=10
    let s2 = find_skill(raw, "803301003")?; // 培训中… params=[]
    let s3 = find_skill(raw, "803301004")?; // 企业文化冲击 params=[3.6], spHit=20 (8x0.125)
    let s4 = find_skill(raw, "803301005")?; // 720度考核 params=[]
    let s5 = find_skill(raw, "803301006")?; // 团建 params=[1, 0.5]
    let s6 = find_skill(raw, "803301002")?; // 降本增效 params=[3.8], spHit=15 (0.3/0.3/0.4)
    let sp = find_skill(raw, "803301007")?; // 提升业绩 params=[0.5]
    let pp_dmg_bp = param_bp(raw, sp, 0)?;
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
            action: EnemySkillAction::ChargeSkill,
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::SplitAllAttack {
                element: Element::Physical,
                hit_count: 8,
                per_hit_split_bp: 1_250,
                final_hit_split_bp: 1_250,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                end_turn: false,
                clear_enhanced_after: true,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: family_action(Skill::TeamLeaderAppraisal),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: family_action(Skill::TeamLeaderSummon {
                grunt_a_delay_bp: param_bp(raw, s5, 1)?,
                grunt_b_delay_bp: param_bp(raw, s5, 0)?,
                damage_per_stack_bp: pp_dmg_bp,
            }),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::SplitSingleAttack {
                element: Element::Physical,
                splits_bp: [3_000, 3_000, 4_000],
                multiplier_bp: param_bp(raw, s6, 0)?,
                sp_hit_milli: sp_milli(raw, s6)?,
                clear_enhanced_after: false,
                set_overheat_after: false,
                on_final_hit: None,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Silvermane(
            Ai::SeniorStaffTeamLeader,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "8032010".into(),
            "8032020".into(),
            "8032010".into(),
            "8032020".into(),
        ],
        passive: EnemyPassiveKind::PerformancePoint {
            damage_per_stack_bp: pp_dmg_bp,
            max_stacks: 3,
        },
        skills,
    }))
}
fn build_8032010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "803201001")?; // 打卡 params=[2.8], spHit=10
    let sp = find_skill(raw, "803201002")?; // 提升业绩 params=[0.5]
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SingleAttack {
            element: Element::Physical,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            on_hit: None,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::PerformancePoint {
            damage_per_stack_bp: param_bp(raw, sp, 0)?,
            max_stacks: 1,
        },
        skills,
    }))
}
fn build_8032020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "803202001")?; // 申诉 params=[2, 1.6], spHit=10
    let sp = find_skill(raw, "803202002")?; // 提升业绩 params=[0.5]
    let s1_sp = sp_milli(raw, s1)?;
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::BlastAttack {
            element: Element::Physical,
            main_multiplier_bp: param_bp(raw, s1, 0)?,
            adjacent_multiplier_bp: param_bp(raw, s1, 1)?,
            sp_hit_milli: s1_sp,
            adjacent_sp_hit_milli: s1_sp,
            on_hit: None,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::PerformancePoint {
            damage_per_stack_bp: param_bp(raw, sp, 0)?,
            max_stacks: 1,
        },
        skills,
    }))
}

impl Battle<'_> {
    pub(in crate::battle::enemy::jarilo) fn resolve_silvermane_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::TeamLeaderSummon {
                grunt_a_delay_bp,
                grunt_b_delay_bp,
                damage_per_stack_bp,
            } => {
                self.notify_active_ability(actor);
                self.summon_team_leader_grunts(
                    actor,
                    grunt_a_delay_bp,
                    grunt_b_delay_bp,
                    damage_per_stack_bp,
                );
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::TeamLeaderAppraisal => {
                self.notify_active_ability(actor);
                self.resolve_team_leader_appraisal(actor);
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
        }
    }
}
