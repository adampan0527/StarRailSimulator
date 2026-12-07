//! Erxiang minions: kit construction and AI.

mod resolve;

use crate::{BattleError, fixture::Element, rng::Rng};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyDebuffKind, EnemyDotScale, EnemyOnHit, EnemyPassiveKind,
    EnemySkillAction, EnemySkillPlan,
    catalog::RawEnemy,
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    LoyalHound,
    CivilianMech,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    LoyalGuard {
        punchline_gain: u32,
    },
    CivilianMechCharge,
    CivilianMechWindmillPunch {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        shake_chance_bp: u32,
        shake_delay_bp: u16,
        normal_punchline: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "5012010" => build_5012010(raw),
        "5012020" => build_5012020(raw),
        "5012030" => build_5012030(raw),
        "5012040" => build_5012040(raw),
        "5012050" => build_5012050(raw),
        "5012090" => build_5012090(raw),
        "5012100" => build_5012100(raw),
        "5012110" => build_5012110(raw),
        _ => Ok(None),
    }
}

fn build_5012010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501201001")?; // 噼啪魔弹 params=[2], spHit=10
    let s2 = find_skill(raw, "501201002")?; // 幸福魔咒 params=[0.5, 0.5, 0.25, 0.33, 0.33, 0.34]
    let sp = find_skill(raw, "501201003")?; // 微笑魔法 params=[3]
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SingleAttack {
            element: Element::Quantum,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            on_hit: None,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::SmileMagic {
            punchline_gain: param_turns(raw, sp, 0)?,
            attack_bonus_bp: param_bp(raw, s2, 0)?,
            advance_bp: param_u16_bp(raw, s2, 1)?,
            shake_delay_bp: param_u16_bp(raw, s2, 2)?,
            weight_attack_bp: param_bp(raw, s2, 3)?,
            weight_advance_bp: param_bp(raw, s2, 4)?,
            weight_shake_bp: param_bp(raw, s2, 5)?,
        },
        skills,
    }))
}

fn build_5012020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501202001")?; // 缉拿 params=[2.5], spHit=10
    let s2 = find_skill(raw, "501202002")?; // 护卫 params=[3]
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
            action: EnemySkillAction::Erxiang(super::Skill::Minions(Skill::LoyalGuard {
                punchline_gain: param_turns(raw, s2, 0)?,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::Minions(
            Ai::LoyalHound,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    }))
}

fn build_5012030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501203001")?; // 读或死！ params=[2.5], spHit=10
    let sp = find_skill(raw, "501203002")?; // 知识的诅咒 params=[0.5, 0.5, 20]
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
        passive: EnemyPassiveKind::CurseOfKnowledge {
            damage_bonus_bp: param_bp(raw, sp, 0)?,
            damage_reduction_bp: param_bp(raw, sp, 1)?,
            punchline_threshold: param_turns(raw, sp, 2)?,
        },
        skills,
    }))
}

fn build_5012040(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501204001")?; // 拖？再拖啊！ params=[2, 1, 0.3, 2], spHit=10
    let _sp = find_skill(raw, "501204002")?; // 热情创作中…
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SingleAttack {
            element: Element::Ice,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            on_hit: Some(EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::Vulnerability,
                base_chance_bp: param_bp(raw, s1, 1)?,
                magnitude_bp: param_bp(raw, s1, 2)?,
                turns: param_turns(raw, s1, 3)?,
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

fn build_5012050(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501205001")?; // 快！再快点！ params=[2, 1, 2, 0.5, 5], spHit=10
    let _sp = find_skill(raw, "501205002")?; // 不怕耳旁风
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SingleAttack {
            element: Element::Wind,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            on_hit: Some(EnemyOnHit::Dot {
                element: Element::Wind,
                scale: EnemyDotScale::Attack(param_u16_bp(raw, s1, 3)?),
                base_chance_bp: param_bp(raw, s1, 1)?,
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

fn build_5012090(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501209001")?;
    let s2 = find_skill(raw, "501209002")?;
    let p1 = find_skill(raw, "501209003")?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::Minions(Skill::CivilianMechCharge)),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::Minions(
                Skill::CivilianMechWindmillPunch {
                    element: Element::Physical,
                    multiplier_bp: param_bp(raw, s2, 0)?,
                    sp_hit_milli: sp_milli(raw, s2)?,
                    shake_chance_bp: param_bp(raw, s2, 1)?,
                    shake_delay_bp: param_u16_bp(raw, s2, 3)?,
                    normal_punchline: param_turns(raw, s2, 2)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::Minions(
            Ai::CivilianMech,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::CivilianMechFoeMalfunction {
            friendly_fire_max_hp_bp: param_bp(raw, p1, 0)?,
            friendly_fire_toughness: 30,
            friendly_fire_punchline: param_turns(raw, p1, 1)?,
            normal_hit_traitor_chance_bp: param_bp(raw, p1, 2)?,
        },
        skills,
    }))
}

fn build_5012100(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501210001")?;
    let s2 = find_skill(raw, "501210002")?;
    let s3 = find_skill(raw, "501210003")?;
    let p1 = find_skill(raw, "501210004")?;
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SplitSingleTailAttack {
            element: Element::Thunder,
            hit_count: 7,
            per_hit_split_bp: 1_000,
            final_hit_split_bp: 4_000,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::MagicalTroupeWeather {
            sun_punchline: param_turns(raw, p1, 1)?,
            sun_self_delay_bp: param_u16_bp(raw, p1, 2)?,
            rain_bounce_count: 5,
            rain_bounce_multiplier_bp: param_bp(raw, s2, 3)?,
            rain_bounce_sp_hit_milli: sp_milli(raw, s2)?,
            rain_shock_chance_bp: param_bp(raw, s2, 2)?,
            rain_shock_multiplier_bp: param_u16_bp(raw, s2, 0)?,
            rain_shock_turns: param_turns(raw, s2, 1)?,
            sun_crit_damage_bp: param_bp(raw, s3, 0)?,
            sun_crit_damage_turns: param_turns(raw, s3, 1)?,
        },
        skills,
    }))
}

fn build_5012110(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501211001")?;
    let p1 = find_skill(raw, "501211002")?;
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SingleAttack {
            element: Element::Imaginary,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            on_hit: None,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::LimaoReporterPhoto {
            rank_s_ratio_bp: param_bp(raw, p1, 0)?,
            rank_a_ratio_bp: param_bp(raw, p1, 1)?,
            rank_s_punchline: param_turns(raw, p1, 2)?,
            rank_a_punchline: param_turns(raw, p1, 3)?,
            rank_b_punchline: param_turns(raw, p1, 4)?,
            rank_s_elation_bp: param_bp(raw, p1, 5)?,
            rank_a_elation_bp: param_bp(raw, p1, 6)?,
            rank_b_elation_bp: param_bp(raw, p1, 7)?,
            elation_turns: param_turns(raw, p1, 8)?,
        },
        skills,
    }))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::LoyalHound => select_loyal_hound(state, ctx, rng),
        Ai::CivilianMech => select_civilian_mech(state, ctx, rng),
    }
}

fn select_loyal_hound(
    _state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if ctx.has_loyal_guard_target {
        Some(1) // Skill02 护卫
    } else {
        Some(0) // Skill01 缉拿
    }
}

fn select_civilian_mech(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        2 => {
            state.ai_flag = 1;
            Some(1) // Skill02 风车破颜拳
        }
        _ => {
            state.ai_flag = 2;
            Some(0) // Skill01 力量强化中
        }
    }
}
