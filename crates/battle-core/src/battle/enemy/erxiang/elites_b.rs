//! Erxiang elites (XpElite0203, W5Eater, W5Snakeman, W4Claymore04): kit construction and AI.

mod resolve;

use crate::{BattleError, fixture::Element, rng::Rng};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyDebuffKind, EnemyOnHit, EnemyPassiveKind,
    EnemySkillAction, EnemySkillPlan,
    catalog::RawEnemy,
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    XpElite0203,
    W5Eater,
    W5Snakeman,
    W4Claymore04,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    XpEliteBounce {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        elation_chance_bp: u32,
        assist_ratio_bp: u32,
        basic_sp_chance_bp: u32,
    },
    XpEliteCharge,
    XpEliteSpiral {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        elation_delay_bp: u16,
        sp_drain: u8,
    },
    W5EaterBite {
        element: Element,
        multiplier_bp: u32,
        hit_splits_bp: [u32; 2],
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    W5EaterDevour {
        dirty_hp_ratio_bp: u32,
        steal_atk_ratio_bp: u32,
        steal_atk_cap: u32,
        max_count: u8,
        self_atk_buff_bp: u32,
        return_atk_ratio_bp: u32,
        return_atk_turns: u32,
    },
    W5EaterFeast {
        element: Element,
        multiplier_bp: u32,
        hits: u8,
        sp_hit_milli: u32,
    },
    W5SnakemanBreath {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        hits: u8,
        sp_hit_milli: u32,
        fossil_chance_bp: u32,
        fatigue_bp: u32,
        fossil_turns: u32,
    },
    W5SnakemanCharge,
    W5SnakemanCommunion {
        element: Element,
        multiplier_bp: u32,
        hits: u8,
        sp_hit_milli: u32,
        paralyze_turns: u32,
        energy_drain_milli: u32,
    },
    W4ClaymoreSummon {
        delay_ratios_bp: [u32; 4],
    },
    W4ClaymoreCharge {
        honor_layers: u8,
    },
    W4ClaymoreAnnihilate {
        element: Element,
        base_multiplier_bp: u32,
        per_honor_bonus_bp: u32,
        hits: u8,
        sp_hit_milli: u32,
        delay_bp: u16,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "5023010" => build_5023010(raw),
        "5023020" => build_5023020(raw),
        "5033010" => build_5033010(raw),
        "8033020" => build_8033020(raw),
        _ => Ok(None),
    }
}

fn build_5023010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "502301001")?; // 狂喜吐息 params=[3.5], spHit=10
    let s2 = find_skill(raw, "502301002")?; // 欢乐笑语 params=[3, 0.5, 0.35, 0.7], spHit=5
    let s3 = find_skill(raw, "502301003")?; // 笑蕾 params=[]
    let s4 = find_skill(raw, "502301004")?; // 极乐螺旋 params=[5, 0.3, 1], spHit=10
    let sp = find_skill(raw, "502301005")?; // 邪愿裂变 params=[0.85, 0.4, 1.2, 0.66, 0.4, 1.2, 5, 0.857, 0.571]
    let sp_drain = u8::try_from(param_turns(raw, s4, 2)?)
        .map_err(|_| BattleError::InvalidInput("enemy 5023010 sp_drain overflow".into()))?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::XpEliteBounce {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                elation_chance_bp: param_bp(raw, s2, 1)?,
                assist_ratio_bp: param_bp(raw, s2, 2)?,
                basic_sp_chance_bp: param_bp(raw, s2, 3)?,
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::XpEliteCharge)),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::XpEliteSpiral {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s4, 0)?,
                sp_hit_milli: sp_milli(raw, s4)?,
                elation_delay_bp: param_u16_bp(raw, s4, 1)?,
                sp_drain,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::ElitesB(
            Ai::XpElite0203,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "5023011".into(),
            "5023011".into(),
            "5023012".into(),
            "5023012".into(),
            "5023012".into(),
            "5023012".into(),
        ],
        passive: EnemyPassiveKind::XpEliteSplit {
            lv1_hp_ratio_bp: param_bp(raw, sp, 0)?,
            lv1_delays_bp: [param_bp(raw, sp, 1)?, param_bp(raw, sp, 2)?],
            lv2_hp_ratio_bp: param_bp(raw, sp, 3)?,
            lv2_delays_bp: [param_bp(raw, sp, 4)?, param_bp(raw, sp, 5)?],
            punchline_gain: param_turns(raw, sp, 6)?,
            lv1_stance_ratio_bp: param_bp(raw, sp, 7)?,
            lv2_stance_ratio_bp: param_bp(raw, sp, 8)?,
            stage: 1,
        },
        skills,
    }))
}

fn build_5023020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "502302001")?; // 暴食祭 params=[2, 0.8, 0.2, 1], spHit=10
    let s2 = find_skill(raw, "502302002")?; // 生贽的饱食 params=[0.5, 1, 1000, 6, 0.5]
    let s3 = find_skill(raw, "502302003")?; // 赎愆祭 params=[0.5, 3]
    let s4 = find_skill(raw, "502302004")?; // 群兽的飨宴 params=[2.4], spHit=5
    let max_count = u8::try_from(param_turns(raw, s2, 3)?)
        .map_err(|_| BattleError::InvalidInput("enemy 5023020 max_count overflow".into()))?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::W5EaterBite {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s1, 0)?,
                hit_splits_bp: [3_000, 7_000],
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: Some(EnemyOnHit::Debuff {
                    kind: EnemyDebuffKind::DefenseDown,
                    base_chance_bp: param_bp(raw, s1, 1)?,
                    magnitude_bp: param_bp(raw, s1, 2)?,
                    turns: param_turns(raw, s1, 3)?,
                }),
            })),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::W5EaterDevour {
                dirty_hp_ratio_bp: param_bp(raw, s2, 0)?,
                steal_atk_ratio_bp: param_bp(raw, s2, 1)?,
                steal_atk_cap: param_turns(raw, s2, 2)?,
                max_count,
                self_atk_buff_bp: param_bp(raw, s2, 4)?,
                return_atk_ratio_bp: param_bp(raw, s3, 0)?,
                return_atk_turns: param_turns(raw, s3, 1)?,
            })),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::W5EaterFeast {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s4, 0)?,
                hits: 8,
                sp_hit_milli: sp_milli(raw, s4)?,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::ElitesB(Ai::W5Eater))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::W5EaterRumination,
        skills,
    }))
}

fn build_5033010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "503301001")?; // 截击捕食行为 params=[2.4], spHit=5
    let s2 = find_skill(raw, "503301002")?; // 饥饿的吐息 params=[3.5, 2, 0.75, 2], spHit=10
    let s3 = find_skill(raw, "503301003")?; // 拟态发光诱饵 params=[]
    let s4 = find_skill(raw, "503301004")?; // 原初的圣餐 params=[1, 4, 30], spHit=10
    let s2_mult = param_bp(raw, s2, 0)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::W5SnakemanBreath {
                element: Element::Wind,
                main_multiplier_bp: s2_mult,
                adjacent_multiplier_bp: s2_mult,
                hits: 8,
                sp_hit_milli: sp_milli(raw, s2)?,
                fossil_chance_bp: param_bp(raw, s2, 1)?,
                fatigue_bp: param_bp(raw, s2, 2)?,
                fossil_turns: param_turns(raw, s2, 3)?,
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::W5SnakemanCharge)),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::W5SnakemanCommunion {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s4, 1)?,
                hits: 5,
                sp_hit_milli: sp_milli(raw, s4)?,
                paralyze_turns: param_turns(raw, s4, 0)?,
                energy_drain_milli: param_turns(raw, s4, 2)?.saturating_mul(1_000),
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::ElitesB(
            Ai::W5Snakeman,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::W5SnakemanBreakCleanse,
        skills,
    }))
}

fn build_8033020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "803302001")?; // 光辉扫击 params=[2, 1], spHit=15
    let s2 = find_skill(raw, "803302002")?; // 正道战线 params=[0, 0.2, 0.6, 1]
    let s3 = find_skill(raw, "803302003")?; // 不屈正义 params=[12, 1]
    let s4 = find_skill(raw, "803302004")?; // 除恶务尽 params=[3.6, 0.2, 0.5], spHit=15
    let sp = find_skill(raw, "803302005")?; // 指引航向 params=[0.05, 0, 1, 2, 0.5]
    let honor_layers = u8::try_from(param_turns(raw, s3, 0)?)
        .map_err(|_| BattleError::InvalidInput("enemy 8033020 honor_layers overflow".into()))?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Physical,
                main_multiplier_bp: param_bp(raw, s1, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s1, 1)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                adjacent_sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::W4ClaymoreSummon {
                delay_ratios_bp: [
                    param_bp(raw, s2, 0)?,
                    param_bp(raw, s2, 1)?,
                    param_bp(raw, s2, 2)?,
                    param_bp(raw, s2, 3)?,
                ],
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::W4ClaymoreCharge {
                honor_layers,
            })),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesB(Skill::W4ClaymoreAnnihilate {
                element: Element::Physical,
                base_multiplier_bp: param_bp(raw, s4, 0)?,
                per_honor_bonus_bp: param_bp(raw, s4, 1)?,
                hits: 5,
                sp_hit_milli: sp_milli(raw, s4)?,
                delay_bp: param_u16_bp(raw, s4, 2)?,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::ElitesB(
            Ai::W4Claymore04,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "8032040".into(),
            "8032040".into(),
            "8032040".into(),
            "8032040".into(),
        ],
        passive: EnemyPassiveKind::W4ClaymoreBeacon {
            dr_per_layer_bp: param_bp(raw, sp, 0)?,
            defeated_vuln_bp: param_bp(raw, sp, 2)?,
            defeated_turns: param_turns(raw, sp, 3)?,
            self_delay_bp: param_u16_bp(raw, sp, 4)?,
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
        Ai::XpElite0203 => select_xp_elite0203(state, ctx, rng),
        Ai::W5Eater => select_w5_eater(state, ctx, rng),
        Ai::W5Snakeman => select_w5_snakeman(state, ctx, rng),
        Ai::W4Claymore04 => select_w4_claymore04(state, ctx, rng),
    }
}

fn select_xp_elite0203(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0)
        }
        2 => {
            if ctx.has_more_actions {
                state.ai_flag = 2;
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
                state.ai_flag = 4;
                Some(0)
            } else {
                state.ai_flag = 5;
                Some(2)
            }
        }
        5 => {
            state.ai_flag = 6;
            Some(3)
        }
        6 => {
            if ctx.has_more_actions {
                state.ai_flag = 8;
                Some(1)
            } else {
                state.ai_flag = 7;
                Some(0)
            }
        }
        7 => {
            state.ai_flag = 8;
            Some(1)
        }
        8 => {
            if ctx.has_more_actions {
                state.ai_flag = 8;
                Some(1)
            } else {
                state.ai_flag = 5;
                Some(2)
            }
        }
        _ => {
            state.ai_flag = 2;
            Some(0)
        }
    }
}

fn select_w5_eater(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        2 => {
            state.ai_flag = 1;
            if state.eater_devour.is_some() || !ctx.has_eater_devour_target {
                Some(2) // Skill04 群兽的飨宴
            } else {
                Some(1) // Skill02 生贽的饱食
            }
        }
        _ => {
            state.ai_flag = 2;
            Some(0) // Skill01 暴食祭
        }
    }
}

fn select_w5_snakeman(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        2 => {
            state.ai_flag = 3;
            Some(2) // Skill03 拟态发光诱饵
        }
        3 => {
            state.ai_flag = 4;
            Some(3) // Skill04 原初的圣餐
        }
        4 => {
            state.ai_flag = 1;
            Some(0) // Skill01 截击捕食行为
        }
        _ => {
            state.ai_flag = 2;
            Some(1) // Skill02 饥饿的吐息
        }
    }
}

fn select_w4_claymore04(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        5 => {
            if ctx.has_more_actions {
                state.ai_flag = 5;
                Some(0) // Skill01 光辉扫击
            } else {
                state.ai_flag = 6;
                Some(2) // Skill03 不屈正义
            }
        }
        6 => {
            state.ai_flag = 7;
            Some(3) // Skill04 除恶务尽
        }
        7 => {
            state.ai_flag = 1;
            Some(0) // Skill01 光辉扫击
        }
        _ => {
            state.ai_flag = 5;
            if ctx.living_dark_team_count < 5 {
                Some(1) // Skill02 正道战线
            } else {
                Some(0) // Skill01 光辉扫击
            }
        }
    }
}
