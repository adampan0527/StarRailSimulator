//! Erxiang elites (RockRebel, PalettePeacock, DawnRanger): kit construction and AI.

mod resolve;

use crate::{BattleError, fixture::Element, rng::Rng};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
    catalog::RawEnemy,
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    RockRebel,
    PalettePeacock,
    DawnRanger,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    RockRebelSweep {
        from_right: bool,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    RockRebelCharge,
    RockRebelFinale {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    RockRebelHypeUp {
        speed_ratio_bp: u32,
        speed_turns: u32,
        friendly_fire_max_hp_bp: u32,
        friendly_fire_toughness: u16,
        stun_chance_bp: u32,
        stun_max_targets: usize,
        stun_turns: u32,
        punchline_gain: u32,
    },
    PeacockSweepColor {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    PeacockWaveColor {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    PeacockOverflowColor {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    SplitBlastFiveAttack {
        element: Element,
        splits_bp: [u16; 5],
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
    },
    DawnRangerShield,
    DawnRangerRetreat {
        own_element: Element,
        vuln_bp: u32,
        res_down_bp: i16,
        turns: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "5013010" => build_5013010(raw),
        "5013030" => build_5013030(raw),
        "5013040" | "5013050" | "5013060" | "5013070" => build_5013040(raw),
        _ => Ok(None),
    }
}

fn build_5013010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501301001")?; // 左扫弦！: params=[2.8], sp=10
    let s2 = find_skill(raw, "501301002")?; // 右扫弦！: params=[2.8], sp=10
    let s3 = find_skill(raw, "501301003")?; // 演出彩排: params=[6, 10, 0.4, 2]
    let s4 = find_skill(raw, "501301004")?; // 摇滚时刻！: params=[5], sp=20
    let s5 = find_skill(raw, "501301005")?; // 燥起来吧！: params=[0.5, 0.5, 2, 1, 1, 0.1, 120, 10]
    let ff_toughness = u16::try_from(param_turns(raw, s5, 6)? / 3).map_err(|_| {
        BattleError::InvalidInput("enemy 5013010 friendly fire toughness overflow".into())
    })?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesA(Skill::RockRebelSweep {
                from_right: false,
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            })),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesA(Skill::RockRebelSweep {
                from_right: true,
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesA(Skill::RockRebelCharge)),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesA(Skill::RockRebelFinale {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s4, 0)?,
                sp_hit_milli: sp_milli(raw, s4)?,
            })),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesA(Skill::RockRebelHypeUp {
                speed_ratio_bp: param_bp(raw, s5, 0)?,
                speed_turns: param_turns(raw, s5, 4)?,
                friendly_fire_max_hp_bp: param_bp(raw, s5, 5)?,
                friendly_fire_toughness: ff_toughness,
                stun_chance_bp: param_bp(raw, s5, 1)?,
                stun_max_targets: param_turns(raw, s5, 2)? as usize,
                stun_turns: param_turns(raw, s5, 3)?,
                punchline_gain: param_turns(raw, s5, 7)?,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::ElitesA(
            Ai::RockRebel,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::RockRebelElation {
            charge_punchline: param_turns(raw, s3, 1)?,
            charge_vuln_bp: param_bp(raw, s3, 2)?,
            charge_vuln_turns: param_turns(raw, s3, 3)?,
        },
        skills,
    }))
}

fn build_5013030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501303001")?; // 妙手: params=[2], sp=15
    let s3 = find_skill(raw, "501303002")?; // 扫色: params=[2], sp=15
    let s4 = find_skill(raw, "501303003")?; // 挥舞斑斓: params=[2.5], sp=10
    let s5 = find_skill(raw, "501303004")?; // 调色盘溃流: params=[2], sp=10
    let sp = find_skill(raw, "501303005")?; // 色相溢出: params=[0.4, 0.6, 1, 0.03, 0.5, 1, 2, 5]
    let all_res_bonus_bp = i16::try_from(param_bp(raw, sp, 0)?)
        .map_err(|_| BattleError::InvalidInput("enemy 5013030 all_res_bonus overflow".into()))?;
    let color_res_down_bp = i16::try_from(param_bp(raw, sp, 1)?)
        .map_err(|_| BattleError::InvalidInput("enemy 5013030 color_res_down overflow".into()))?;
    let elation_extra_pigments = u8::try_from(param_turns(raw, sp, 6)?).map_err(|_| {
        BattleError::InvalidInput("enemy 5013030 elation_extra_pigments overflow".into())
    })?;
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
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesA(Skill::PeacockSweepColor {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
            })),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesA(Skill::PeacockWaveColor {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s4, 0)?,
                sp_hit_milli: sp_milli(raw, s4)?,
            })),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesA(Skill::PeacockOverflowColor {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::ElitesA(
            Ai::PalettePeacock,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::PalettePeacock {
            all_res_bonus_bp,
            color_res_down_bp,
            color_extra_multiplier_bp: param_bp(raw, sp, 2)?,
            color_break_max_hp_bp: param_bp(raw, sp, 3)?,
            color_diff_dmg_bonus_bp: param_bp(raw, sp, 4)?,
            elation_extra_pigments,
            punchline_per_max_color: param_turns(raw, sp, 7)?,
        },
        skills,
    }))
}

fn build_5013040(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let own_element = match raw.id.as_str() {
        "5013040" => Element::Quantum,
        "5013050" => Element::Fire,
        "5013060" => Element::Imaginary,
        _ => Element::Physical,
    };
    let s1_id = format!("{}01", raw.id);
    let s2_id = format!("{}02", raw.id);
    let s3_id = format!("{}03", raw.id);
    let s4_id = format!("{}04", raw.id);
    let s5_id = format!("{}05", raw.id);
    let s1 = find_skill(raw, &s1_id)?; // 破晓战刃: params=[4], sp=10
    let s2 = find_skill(raw, &s2_id)?; // 破晓飞轮: params=[6, 3, ...], sp=5, 5 hits (17.5%x4 + 30%)
    let s3 = find_skill(raw, &s3_id)?; // 破晓意志: params=[7, 1]
    let s4 = find_skill(raw, &s4_id)?; // 破晓剑影舞: params=[8], sp=10, 10 hits (5%x9 + 55%)
    let s5 = find_skill(raw, &s5_id)?; // 破晓退散: params=[0.3, 0.4, 2]
    let max_charge = u8::try_from(param_turns(raw, s3, 0)?)
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} max_charge overflow", raw.id)))?;
    let hit_charge = u8::try_from(param_turns(raw, s3, 1)?)
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} hit_charge overflow", raw.id)))?;
    let res_down_bp = i16::try_from(param_bp(raw, s5, 1)?)
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} res_down_bp overflow", raw.id)))?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: own_element,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesA(Skill::SplitBlastFiveAttack {
                element: own_element,
                splits_bp: [1_750, 1_750, 1_750, 1_750, 3_000],
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                adjacent_sp_hit_milli: sp_milli(raw, s2)?,
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesA(Skill::DawnRangerShield)),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::SplitSingleTailAttack {
                element: own_element,
                hit_count: 10,
                per_hit_split_bp: 500,
                final_hit_split_bp: 5_500,
                multiplier_bp: param_bp(raw, s4, 0)?,
                sp_hit_milli: sp_milli(raw, s4)?,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::ElitesA(Skill::DawnRangerRetreat {
                own_element,
                vuln_bp: param_bp(raw, s5, 0)?,
                res_down_bp,
                turns: param_turns(raw, s5, 2)?,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::ElitesA(
            Ai::DawnRanger,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DawnRanger {
            own_element,
            max_charge,
            hit_charge,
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
        Ai::RockRebel => select_rock_rebel(state, ctx, rng),
        Ai::PalettePeacock => select_palette_peacock(state, ctx, rng),
        Ai::DawnRanger => select_dawn_ranger(state, ctx, rng),
    }
}

fn select_rock_rebel(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        3 => {
            if ctx.has_more_actions || ctx.any_rock_rebel_charging {
                if ctx.any_rock_rebel_charging {
                    state.ai_flag = 5;
                }
                Some(1) // Skill02 右扫弦！
            } else {
                state.ai_flag = 4;
                Some(2) // Skill03 演出彩排
            }
        }
        4 => {
            state.ai_flag = 2;
            Some(3) // Skill04 摇滚时刻！
        }
        2 => {
            state.ai_flag = 5;
            Some(1) // Skill02 右扫弦！
        }
        5 => {
            state.ai_flag = 1;
            Some(4) // Skill05 燥起来吧！
        }
        _ => {
            state.ai_flag = 3;
            Some(0) // Skill01 左扫弦！
        }
    }
}

fn select_palette_peacock(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if !state.peacock_colorful {
        Some(0) // Skill01 妙手
    } else if ctx.has_more_actions {
        Some(1) // Skill03 扫色
    } else if state.ai_flag == 2 {
        state.ai_flag = 1;
        Some(3) // Skill05 调色盘溃流
    } else {
        state.ai_flag = 2;
        Some(2) // Skill04 挥舞斑斓
    }
}

fn select_dawn_ranger(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 破晓飞轮
        }
        3 => {
            state.ai_flag = 4;
            Some(1) // Skill02 破晓飞轮
        }
        4 => {
            state.ai_flag = 5;
            Some(2) // Skill03 破晓意志
        }
        5 => Some(3), // Skill04 破晓剑影舞
        6 => {
            state.ai_flag = 1;
            Some(4) // Skill05 破晓退散
        }
        _ => {
            state.ai_flag = 2;
            Some(0) // Skill01 破晓战刃
        }
    }
}
