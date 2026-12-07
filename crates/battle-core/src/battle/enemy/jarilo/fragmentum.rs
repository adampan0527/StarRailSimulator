//! Jarilo-VI Fragmentum enemy family: kit construction, AI selection, and skill resolution.
//! Does not contain non-Jarilo enemies or shared combat formulas.

use crate::{
    BattleError, EventKind, StatusKind,
    battle::{
        Battle,
        combat_status::EdictRule,
        enemy::{
            EliteAiKind, EnemyActionSelector, EnemyCounterSpec, EnemyDotScale, EnemyOnHit,
            EnemyPassiveKind, EnemySkillAction, EnemySkillPlan, EnemyTurnFlow,
            catalog::{RawEnemy, scaled_u32, scaled_u64},
            kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
            runtime::{EnemyRuntimeState, EnemySelectContext},
        },
    },
    fixture::Element,
    rng::Rng,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    SearingProwler,
    FrigidProwler,
    GuardianShadow,
    DecayingShadow,
    Stormbringer,
    MaskOfNoThought,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    SearingOverheat {
        attack_bonus_bp: u32,
        speed_bonus_micros: u64,
    },
    ChargeRecollection {
        layers: u8,
    },
    LiberationOfTheGoldenAge {
        element: Element,
        per_hit_multiplier_bp: u32,
        per_hit_sp_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
}

fn family_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Jarilo(super::Skill::Fragmentum(skill))
}

fn choose_guardian_edict(
    ctx: EnemySelectContext,
    rng: &mut Rng,
    ban_attack_chance_bp: u64,
    ban_basic_chance_bp: u64,
) -> usize {
    if ctx.living_teammates > 0 && rng.below(10_000) < ban_attack_chance_bp {
        return 2; // Skill03 宁静禁令 (BanAttackCaster)
    }
    if ctx.skill_points <= 2 {
        return 4; // Skill05 缄默禁令 (BanSkill)
    }
    if rng.below(10_000) < ban_basic_chance_bp {
        3 // Skill04 缴械禁令 (BanBasic)
    } else {
        4 // Skill05 缄默禁令 (BanSkill)
    }
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::SearingProwler => select_searing_prowler(state),
        Ai::FrigidProwler => select_frigid_prowler(state, ctx),
        Ai::GuardianShadow => select_guardian_shadow(state, ctx, rng),
        Ai::DecayingShadow => select_decaying_shadow(state),
        Ai::Stormbringer => select_stormbringer(state, ctx),
        Ai::MaskOfNoThought => select_mask_of_no_thought(state, ctx),
    }
}

fn select_searing_prowler(state: &mut EnemyRuntimeState) -> Option<usize> {
    {
        if matches!(state.ai_flag, 3 | 4) && !state.enhanced_state && !state.aux_flag {
            return Some(2); // Skill01 高温运转 (+20% ATK, +100 SPD)
        }
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill06 赤红刀锋
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill07 燃焰斩击 (prefers Burned)
            }
            3 => {
                state.ai_flag = 4;
                if state.enhanced_state {
                    Some(3) // Skill02 飞舞烬火 (AoE + Burn detonation)
                } else {
                    Some(1) // Skill07 fallback while Burning_CD active
                }
            }
            _ => {
                state.ai_flag = 3;
                Some(0) // Skill06 赤红刀锋
            }
        }
    }
}

fn select_frigid_prowler(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            if ctx.living_teammates <= 3 && ctx.living_own_summons == 0 {
                state.aux_flag = true; // Monster_SummonFlag = 1
                Some(1) // Skill05 召来衍生物
            } else {
                Some(0) // Skill01 冰轮铁拳
            }
        }
        2 => {
            state.ai_flag = 3;
            Some(2) // Skill06 冻结风暴
        }
        3 => {
            if state.aux_flag {
                state.aux_flag = false;
                state.ai_flag = 4;
            } else {
                state.ai_flag = 8;
            }
            Some(0) // Skill01 冰轮铁拳
        }
        4 => {
            if ctx.has_more_actions {
                state.ai_flag = 8;
                Some(2) // Skill06 冻结风暴
            } else if ctx.living_own_summons < 1 {
                state.ai_flag = 9;
                Some(4) // Skill08 吞噬衍生物 (失败, 自身减防50%)
            } else {
                state.ai_flag = 7;
                Some(3) // Skill07 吞噬衍生物 (成功, 击杀1只召唤物, +50%攻击, 锁定目标)
            }
        }
        7 => {
            state.ai_flag = 8;
            Some(5) // Skill09 冰轮碎碾
        }
        9 => {
            state.ai_flag = 8;
            Some(0) // Skill01 冰轮铁拳
        }
        _ => {
            state.ai_flag = 3;
            if ctx.living_teammates <= 3 && ctx.living_own_summons == 0 {
                state.aux_flag = true;
                Some(1) // Skill05 召来衍生物
            } else {
                Some(2) // Skill06 冻结风暴
            }
        }
    }
}

fn select_guardian_shadow(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 追忆闪电
        }
        2 => {
            if ctx.has_active_edict {
                state.ai_flag = 3;
                Some(1) // Skill02 谴罚闪电
            } else if ctx.has_more_actions {
                state.ai_flag = 4;
                Some(choose_guardian_edict(ctx, rng, 6_000, 7_000))
            } else {
                state.ai_flag = 3;
                Some(choose_guardian_edict(ctx, rng, 6_000, 6_000))
            }
        }
        3 => {
            state.ai_flag = 4;
            if ctx.has_active_edict {
                Some(0) // Skill01 追忆闪电
            } else {
                Some(choose_guardian_edict(ctx, rng, 3_000, 7_000))
            }
        }
        4 => {
            if !state.aux_flag {
                if ctx.has_more_actions {
                    state.ai_flag = 6;
                    Some(0) // Skill01
                } else {
                    state.ai_flag = 5;
                    Some(1) // Skill02
                }
            } else if ctx.has_more_actions {
                state.ai_flag = 6;
                Some(1) // Skill02
            } else {
                state.ai_flag = 5;
                Some(5) // Skill06
            }
        }
        5 => {
            state.ai_flag = 6;
            if !state.aux_flag {
                Some(0) // Skill01
            } else {
                Some(1) // Skill02
            }
        }
        _ => {
            state.ai_flag = 1;
            Some(5) // Skill06 谴罚雷暴
        }
    }
}

fn select_decaying_shadow(state: &mut EnemyRuntimeState) -> Option<usize> {
    match state.ai_flag {
        1 | 2 => {
            state.ai_flag = 3;
            Some(0) // Skill02 流年金刺
        }
        3 => {
            state.ai_flag = 4;
            Some(1) // Skill03 流年谴罚 (2 hits)
        }
        4 => {
            state.ai_flag = 5;
            Some(2) // Skill05 黄金年代的绸缪 (9 layers)
        }
        5 => {
            state.ai_flag = 6;
            Some(3) // Skill04/Skill06 黄金年代的解放
        }
        _ => {
            state.ai_flag = 1;
            Some(1) // Skill03 流年谴罚
        }
    }
}

fn select_stormbringer(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match (state.ai_phase, state.ai_flag) {
        (3, 1) => {
            state.ai_phase = 4;
            state.ai_flag = 1;
            Some(1) // Skill03 踏风而行 (Blast + Wind Shear)
        }
        (4, 1) => {
            if ctx.has_more_actions {
                Some(1) // Skill03 踏风而行
            } else {
                state.ai_phase = 5;
                state.ai_flag = 2;
                Some(2) // Skill04 拈风张弩 (Lock Wind Sheared + disable OneMore)
            }
        }
        (5, 2) => {
            state.ai_phase = 1;
            state.ai_flag = 3;
            Some(3) // Skill05/06 风落暴矢 (AoE locked Wind Shear targets, restore OneMore)
        }
        (1, 3) => {
            state.ai_phase = 11;
            state.ai_flag = 3;
            Some(0) // Skill01 巡风光陨
        }
        (11, 3) => {
            state.ai_phase = 4;
            state.ai_flag = 1;
            if ctx.has_more_actions {
                Some(1) // Skill03 踏风而行
            } else {
                Some(0) // Skill01 巡风光陨
            }
        }
        _ => {
            state.ai_phase = 4;
            state.ai_flag = 1;
            Some(1)
        }
    }
}

fn select_mask_of_no_thought(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    {
        if state.ai_flag == 1 {
            state.ai_flag = 2;
            if ctx.living_teammates == 0 {
                Some(0) // Skill01 虹彩光束
            } else {
                Some(1) // Skill02 聚焦充能
            }
        } else {
            state.ai_flag = 1;
            Some(0) // Skill01 虹彩光束
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "1023010" => build_1023010(raw),
        "1023020" => build_1023020(raw),
        "8003030" => build_8003030(raw),
        "8003040" => build_8003040(raw),
        "8003050" => build_8003050(raw),
        "8001030" => build_8001030(raw),
        _ => Ok(None),
    }
}

fn build_1023010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s6 = find_skill(raw, "102301001")?; // 赤红刀锋 params=[3, 0.5, 3], spHit=10
    let s7 = find_skill(raw, "102301002")?; // 燃焰斩击 params=[4, 2.5], spHit=15
    let sp = find_skill(raw, "102301003")?; // 熔解 params=[0.06, 3]
    let s1 = find_skill(raw, "102301004")?; // 高温运转 params=[0.2, 100]
    let s2 = find_skill(raw, "102301005")?; // 飞舞烬火 params=[3, 2], spHit=10
    let speed_delta = s1.params.get(1).copied().ok_or_else(|| {
        BattleError::InvalidInput(format!("enemy {} skill {} missing speed", raw.id, s1.id))
    })?;
    let speed_bonus_micros = scaled_u64(speed_delta * 1_000_000.0, "speedDelta", &raw.id)?;
    let skills = vec![
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s6, 0)?,
                sp_hit_milli: sp_milli(raw, s6)?,
                on_hit: Some(EnemyOnHit::Dot {
                    element: Element::Fire,
                    scale: EnemyDotScale::Attack(param_u16_bp(raw, s6, 1)?),
                    base_chance_bp: 10_000,
                    turns: param_turns(raw, s6, 2)?,
                }),
            },
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::BlastAttackPreferDot {
                element: Element::Fire,
                preferred_dot: Element::Fire,
                main_multiplier_bp: param_bp(raw, s7, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s7, 1)?,
                sp_hit_milli: sp_milli(raw, s7)?,
                on_hit: None,
                clear_aux_flag: true,
            },
        },
        EnemySkillPlan {
            id: s1.id.clone(),
            action: family_action(Skill::SearingOverheat {
                attack_bonus_bp: param_bp(raw, s1, 0)?,
                speed_bonus_micros,
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::AllAttackDetonateDot {
                element: Element::Fire,
                dot_element: Element::Fire,
                multiplier_bp: param_bp(raw, s2, 0)?,
                bonus_multiplier_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                bonus_sp_hit_milli: sp_milli(raw, s2)?,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Fragmentum(
            Ai::SearingProwler,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::SearingMelt {
            damage_per_stack_bp: param_bp(raw, sp, 0)?,
            max_stacks: 5,
            turns: param_turns(raw, sp, 1)?,
        },
        skills,
    }))
}
fn build_1023020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "102302001")?; // 冰轮铁拳 params=[3], spHit=10 (5 hits * 0.2)
    let s5 = find_skill(raw, "102302005")?; // 召来衍生物 params=[]
    let s6 = find_skill(raw, "102302006")?; // 冻结风暴 params=[0.12, 0.2, 1, 3], spHit=5 (4*0.15 + 0.4)
    let s7 = find_skill(raw, "102302007")?; // 吞噬衍生物(成功) params=[0.5]
    let s8 = find_skill(raw, "102302008")?; // 吞噬衍生物(失败) params=[0.5]
    let s9 = find_skill(raw, "102302009")?; // 冰轮碎碾 params=[5], spHit=20 (10 hits * 0.1)
    let deep_freeze = EnemyOnHit::DeepFreeze {
        base_chance_bp: 10_000,
        slow_per_stack_bp: param_u16_bp(raw, s6, 0)?,
        ice_res_down_per_stack_bp: param_u16_bp(raw, s6, 1)?,
        max_stacks: u8::try_from(param_turns(raw, s6, 3)?).unwrap_or(3),
    };
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::RepeatedSingleAttack {
                element: Element::Ice,
                hit_count: 5,
                per_hit_multiplier_bp: param_bp(raw, s1, 0)? / 5,
                per_hit_sp_milli: sp_milli(raw, s1)? / 5,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::SummonAllies {
                count: 2,
                grant_extra_action: false,
                inherit_current_hp: false,
                delay_ratios_bp: [5_000, 5_000],
            },
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::FrigidStorm {
                element: Element::Ice,
                hit_ratios_bp: [1_500, 1_500, 1_500, 1_500, 4_000],
                total_multiplier_bp: param_bp(raw, s6, 2)?,
                total_sp_hit_milli: sp_milli(raw, s6)?,
                on_hit: deep_freeze,
            },
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::DevourSummonAndLock {
                attack_bonus_bp: param_bp(raw, s7, 0)?,
            },
        },
        EnemySkillPlan {
            id: s8.id.clone(),
            action: EnemySkillAction::DevourFailedSelfDefDown {
                defense_down_bp: param_bp(raw, s8, 0)?,
            },
        },
        EnemySkillPlan {
            id: s9.id.clone(),
            action: EnemySkillAction::FrigidCrush {
                element: Element::Ice,
                hit_count: 10,
                per_hit_multiplier_bp: param_bp(raw, s9, 0)? / 10,
                per_hit_sp_milli: sp_milli(raw, s9)? / 10,
                on_hit: deep_freeze,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Fragmentum(
            Ai::FrigidProwler,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["1022010".into(), "1022010".into()],
        passive: EnemyPassiveKind::None,
        skills,
    }))
}
fn build_8003030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "800303001")?; // 追忆闪电 params=[3], spHit=10
    let s2 = find_skill(raw, "800303002")?; // 谴罚闪电 params=[2, 1.5], spHit=15 (adj spRatio=0.5)
    let s3 = find_skill(raw, "800303003")?; // 宁静禁令 (BanAttackCaster)
    let s4 = find_skill(raw, "800303004")?; // 缴械禁令 (BanBasic)
    let s5 = find_skill(raw, "800303005")?; // 缄默禁令 (BanSkill)
    let s6 = find_skill(raw, "800303006")?; // 谴罚雷暴 params=[1, 8, 0.5, 0.5, 2], spHit=5
    let s7 = find_skill(raw, "800303007")?; // 不可违逆之责罚 params=[3.5], spHit=10
    let total_hits = param_turns(raw, s6, 1)?;
    let bounce_count = u8::try_from(total_hits.saturating_sub(1))
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} invalid bounce count", raw.id)))?;
    let counter = EnemyCounterSpec {
        element: Element::Thunder,
        multiplier_bp: param_bp(raw, s7, 0)?,
        sp_hit_milli: sp_milli(raw, s7)?,
    };
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Thunder,
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                adjacent_sp_hit_milli: sp_milli(raw, s2)? / 2,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::ApplyEdict {
                rule: EdictRule::AttackCaster,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::ApplyEdict {
                rule: EdictRule::Basic,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::ApplyEdict {
                rule: EdictRule::Skill,
            },
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::BounceAttack {
                element: Element::Thunder,
                primary_multiplier_bp: param_bp(raw, s6, 0)?,
                primary_sp_hit_milli: sp_milli(raw, s6)?,
                bounce_count,
                bounce_multiplier_bp: param_bp(raw, s6, 0)?,
                bounce_sp_hit_milli: sp_milli(raw, s6)?,
                on_hit: Some(EnemyOnHit::Dot {
                    element: Element::Thunder,
                    scale: EnemyDotScale::Attack(param_u16_bp(raw, s6, 3)?),
                    base_chance_bp: param_bp(raw, s6, 2)?,
                    turns: param_turns(raw, s6, 4)?,
                }),
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Fragmentum(
            Ai::GuardianShadow,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::GuardianShadowEdicts {
            counter,
            hp_threshold_bp: 3_500,
        },
        skills,
    }))
}
fn build_8003040(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s2 = find_skill(raw, "800304002")?; // 流年金刺 params=[3], spHit=10
    let s3 = find_skill(raw, "800304003")?; // 流年谴罚 params=[5], spHit=15 (2 hits * 0.5)
    let s5 = find_skill(raw, "800304004")?; // 黄金年代的绸缪 (charge 9 layers)
    let s4 = find_skill(raw, "800304005")?; // 黄金年代的解放 params=[2.25], spHit=5
    let sp = find_skill(raw, "800304006")?; // 流年盾纱 params=[0.1, 0.2, 0.5]
    let imprisonment = EnemyOnHit::Imprisonment {
        base_chance_bp: param_bp(raw, sp, 1)?,
        delay_bp: param_u16_bp(raw, sp, 2)?,
        slow_bp: 1_000,
    };
    let skills = vec![
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: Some(imprisonment),
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::RepeatedSingleAttack {
                element: Element::Imaginary,
                hit_count: 2,
                per_hit_multiplier_bp: param_bp(raw, s3, 0)? / 2,
                per_hit_sp_milli: sp_milli(raw, s3)? / 2,
                on_hit: Some(imprisonment),
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: family_action(Skill::ChargeRecollection { layers: 9 }),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: family_action(Skill::LiberationOfTheGoldenAge {
                element: Element::Imaginary,
                per_hit_multiplier_bp: param_bp(raw, s4, 0)?,
                per_hit_sp_milli: sp_milli(raw, s4)?,
                on_hit: Some(imprisonment),
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Fragmentum(
            Ai::DecayingShadow,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DecayingShadowVeil {
            direct_damage_reduction_bp: param_bp(raw, sp, 0)?,
        },
        skills,
    }))
}
fn build_8003050(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "800305001")?; // 巡风光陨 params=[3], spHit=10
    let s3 = find_skill(raw, "800305002")?; // 踏风而行 params=[2.2], spHit=10
    let s4 = find_skill(raw, "800305003")?; // 拈风张弩
    let s5 = find_skill(raw, "800305004")?; // 风落暴矢 params=[4.5], spHit=15
    let sp = find_skill(raw, "800305005")?; // 风浪急旋 params=[0.08, 2, 5, 0.75, 2, 5]
    let wind_shear = EnemyOnHit::Dot {
        element: Element::Wind,
        scale: EnemyDotScale::Attack(param_u16_bp(raw, sp, 3)?),
        base_chance_bp: 10_000,
        turns: param_turns(raw, sp, 4)?,
    };
    let max_atk_stacks = u8::try_from(param_turns(raw, sp, 2)?).unwrap_or(5);
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: Some(wind_shear),
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Wind,
                main_multiplier_bp: param_bp(raw, s3, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                adjacent_sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: Some(wind_shear),
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::LockAllWithDot {
                dot_element: Element::Wind,
                disable_extra_action: true,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::AttackMultiLocked {
                element: Element::Wind,
                dot_element: Element::Wind,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
                restore_extra_action: true,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Fragmentum(
            Ai::Stormbringer,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::StormbringerWindBuff {
            attack_per_stack_bp: param_bp(raw, sp, 0)?,
            max_stacks: max_atk_stacks,
            turns: param_turns(raw, sp, 1)?,
        },
        skills,
    }))
}
fn build_8001030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "800103001")?; // 虹彩光束 params=[2.5], spHit=10
    let s2 = find_skill(raw, "800103002")?; // 聚焦充能 params=[0.3, 2]
    let sp = find_skill(raw, "800103003")?; // 能量涌泄 params=[15]
    let energy_raw = sp.params.first().copied().ok_or_else(|| {
        BattleError::InvalidInput(format!("enemy {} skill {} missing param[0]", raw.id, sp.id))
    })?;
    let energy_milli = scaled_u32(energy_raw * 1_000.0, "energy", &raw.id)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::BuffAllEnemiesAttack {
                attack_bonus_bp: param_bp(raw, s2, 0)?,
                turns: param_turns(raw, s2, 1)?,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Fragmentum(
            Ai::MaskOfNoThought,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DeathrattleGrantPartyEnergy { energy_milli },
        skills,
    }))
}

impl Battle<'_> {
    pub(in crate::battle::enemy::jarilo) fn resolve_fragmentum_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::SearingOverheat {
                attack_bonus_bp,
                speed_bonus_micros,
            } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.attack_bonus_bp = attack_bonus_bp;
                state.speed_bonus_micros = speed_bonus_micros;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::ChargeRecollection { layers } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.aux_counter = layers;
                if !state.enhanced_state {
                    state.enhanced_state = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::LiberationOfTheGoldenAge {
                element,
                per_hit_multiplier_bp,
                per_hit_sp_milli,
                on_hit,
            } => {
                let hits = std::mem::take(&mut self.units[actor].enemy_state.aux_counter);
                if self.units[actor].enemy_state.enhanced_state {
                    self.units[actor].enemy_state.enhanced_state = false;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                if hits == 0 {
                    // All 9 Gauge Recollection stacks were stripped: Liberation fizzles.
                    self.notify_active_ability(actor);
                    self.finish_enemy_action();
                } else {
                    self.resolve_official_enemy_liberation_bounce(
                        actor,
                        element,
                        hits,
                        per_hit_multiplier_bp,
                        per_hit_sp_milli,
                        on_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }
        }
    }
}
