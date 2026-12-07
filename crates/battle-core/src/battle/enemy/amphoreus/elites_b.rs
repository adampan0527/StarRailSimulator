//! Amphoreus elites (Strife, Sky & Golden Blood): kit construction and AI selection.

mod resolve;

use crate::{BattleError, fixture::Element, rng::Rng};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
    catalog::{RawEnemy, scaled_u32},
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    StrifeClaymore,
    SunGriffin,
    MoonUnicorn,
    GoldenBloodSerpent,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    FormationBlast {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        from_right: bool,
    },
    ClaymoreEnterCharge,
    ClaymoreSharedBloodbath {
        element: Element,
        base_total_multiplier_bp: u32,
        per_summon_multiplier_bp: u32,
        max_sacrificed_summons: u8,
        vuln_total_bp: u32,
        vuln_turns: u32,
        sp_hit_milli: u32,
    },
    SummonClaymoreSoldiers,
    GriffinDawnSweep {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        summon_delays_bp: [u32; 4],
    },
    GriffinLockTarget,
    GriffinPraiseAquila {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    UnicornCrescentSweep {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    UnicornLockTargets,
    UnicornFullMoon {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    SerpentCoiledCharge {
        stacks: u8,
        delay_ratio_bp: u32,
    },
    SerpentSinbloodVortex {
        element: Element,
        base_multiplier_bp: u32,
        per_stack_multiplier_bp: u32,
        sp_hit_milli: u32,
        corrosion_transfer_bp: u32,
        corrosion_heal_bp: u32,
        corrosion_strongth_bp: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "4013010" => build_4013010(raw),
        "4023010" => build_4023010(raw),
        "4023020" => build_4023020(raw),
        "4063010" => build_4063010(raw),
        _ => Ok(None),
    }
}

fn build_4013010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "401301001")?; // 从天帷斩向黎明 params=[2.8], spHit=10
    let s2 = find_skill(raw, "401301002")?; // 从黎明杀往天帷 params=[2.8], spHit=10
    let s3 = find_skill(raw, "401301003")?; // 像威猛暴怒的雄狮 params=[]
    let s4 = find_skill(raw, "401301004")?; // 在滔滔血海中沉溺 params=[12, 1.2, 4, 2], spHit=20
    let s5 = find_skill(raw, "401301005")?; // 快从坟墓中苏生 params=[]
    let sp = find_skill(raw, "401301006")?; // 城邦守护者 params=[6, 0.2, 0.1, 0.03, 0.15, 0.15]
    let max_layers = u8::try_from(param_turns(raw, sp, 0)?).unwrap_or(6);
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(Skill::FormationBlast {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                from_right: false,
            })),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(Skill::FormationBlast {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                from_right: true,
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(Skill::ClaymoreEnterCharge)),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(
                Skill::ClaymoreSharedBloodbath {
                    element: Element::Imaginary,
                    base_total_multiplier_bp: param_bp(raw, s4, 0)?,
                    per_summon_multiplier_bp: param_bp(raw, s4, 2)?,
                    max_sacrificed_summons: 2,
                    vuln_total_bp: param_bp(raw, s4, 1)?,
                    vuln_turns: param_turns(raw, s4, 3)?,
                    sp_hit_milli: sp_milli(raw, s4)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(
                Skill::SummonClaymoreSoldiers,
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::ElitesB(
            Ai::StrifeClaymore,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["4012010".into(), "4012010".into()],
        passive: EnemyPassiveKind::WarArmor {
            max_layers,
            dr_bp: param_bp(raw, sp, 2)?,
            break_damage_max_hp_bp: param_bp(raw, sp, 5)?,
            break_delay_bp: param_u16_bp(raw, sp, 1)?,
            break_energy_ratio_bp: param_bp(raw, sp, 4)?,
            post_break_damage_max_hp_bp: param_bp(raw, sp, 3)?,
            scholar_death_buff: None,
            choir_halo_bonus_layers: 0,
        },
        skills,
    }))
}

fn build_4023010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "402301001")?; // 穿透黑暗 params=[3], spHit=5
    let s2 = find_skill(raw, "402301002")?; // 降示黎明 params=[2.6, 0.5, 0.8, 1.1, 1.5], spHit=10
    let s3 = find_skill(raw, "402301003")?; // 点亮未来 params=[]
    let s4 = find_skill(raw, "402301004")?; // 赞美艾格勒 params=[4, 3], spHit=20
    let p1 = find_skill(raw, "402301005")?; // PassiveSkill01 params=[40, 1.5, 0.25]
    let p2 = find_skill(raw, "402301006")?; // PassiveSkill02 params=[1.2, 1, 0.4, 1, 1.5]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(Skill::GriffinDawnSweep {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                summon_delays_bp: [
                    param_bp(raw, s2, 1)?,
                    param_bp(raw, s2, 2)?,
                    param_bp(raw, s2, 3)?,
                    param_bp(raw, s2, 4)?,
                ],
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(Skill::GriffinLockTarget)),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(
                Skill::GriffinPraiseAquila {
                    element: Element::Fire,
                    main_multiplier_bp: param_bp(raw, s4, 0)?,
                    adjacent_multiplier_bp: param_bp(raw, s4, 1)?,
                    sp_hit_milli: sp_milli(raw, s4)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::ElitesB(
            Ai::SunGriffin,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "4022010".into(),
            "4022010".into(),
            "4022010".into(),
            "4022010".into(),
        ],
        passive: EnemyPassiveKind::SunGriffinMark {
            sp_cost_milli: param_turns(raw, p1, 0)? * 1_000,
            sun_detonate_bp: param_bp(raw, p1, 1)?,
            mix_lose_hp_bp: param_bp(raw, p1, 2)?,
            entangle_chance_bp: param_bp(raw, p2, 0)?,
            entangle_turns: param_turns(raw, p2, 1)?,
            entangle_delay_bp: param_u16_bp(raw, p2, 2)?,
            entangle_dot_bp: param_u16_bp(raw, p2, 3)?,
        },
        skills,
    }))
}

fn build_4023020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "402302001")?; // 创造月光 params=[3], spHit=5
    let s2 = find_skill(raw, "402302002")?; // 三倍下弦月 params=[2.6], spHit=10
    let s3 = find_skill(raw, "402302003")?; // 两倍上弦月 params=[]
    let s4 = find_skill(raw, "402302004")?; // 六倍满月 params=[4.5], spHit=20
    let p1 = find_skill(raw, "402302005")?; // PassiveSkill01 params=[40, 1.5, 0.25]
    let p2 = find_skill(raw, "402302006")?; // PassiveSkill02 params=[1.2, 1, 0.4, 1, 1.5]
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
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(
                Skill::UnicornCrescentSweep {
                    element: Element::Quantum,
                    multiplier_bp: param_bp(raw, s2, 0)?,
                    sp_hit_milli: sp_milli(raw, s2)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(Skill::UnicornLockTargets)),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(Skill::UnicornFullMoon {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s4, 0)?,
                sp_hit_milli: sp_milli(raw, s4)?,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::ElitesB(
            Ai::MoonUnicorn,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::MoonUnicornMark {
            sp_cost_milli: param_turns(raw, p1, 0)? * 1_000,
            mix_lose_hp_bp: param_bp(raw, p1, 2)?,
            entangle_chance_bp: param_bp(raw, p2, 0)?,
            entangle_turns: param_turns(raw, p2, 1)?,
            entangle_delay_bp: param_u16_bp(raw, p2, 2)?,
            entangle_dot_bp: param_u16_bp(raw, p2, 3)?,
            moon_detonate_bp: param_bp(raw, p2, 4)?,
        },
        skills,
    }))
}

fn build_4063010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "406301001")?; // 罪血鞭笞 params=[3.5], spHit=10
    let s2 = find_skill(raw, "406301002")?; // 罪血呛吐 params=[3, 2.5], spHit=10
    let s3 = find_skill(raw, "406301003")?; // 威慑警戒 params=[5], delayRatio=1.5
    let s4 = find_skill(raw, "406301004")?; // 罪血涡旋 params=[3.5, 0.5, 0.2, 0.5, 2], spHit=10
    let s5 = find_skill(raw, "406301005")?; // 扭矩反打 params=[1.5, 0.5, 0.2, 0.5], spHit=5
    let s2_sp = sp_milli(raw, s2)?;
    let charge_stacks = u8::try_from(param_turns(raw, s3, 0)?).unwrap_or(5);
    let charge_delay_bp = scaled_u32(
        s3.delay_ratio.unwrap_or(1.5) * 10_000.0,
        "delay_ratio",
        &raw.id,
    )?;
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
            action: EnemySkillAction::BlastAttack {
                element: Element::Imaginary,
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: s2_sp,
                adjacent_sp_hit_milli: s2_sp,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(
                Skill::SerpentCoiledCharge {
                    stacks: charge_stacks,
                    delay_ratio_bp: charge_delay_bp,
                },
            )),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesB(
                Skill::SerpentSinbloodVortex {
                    element: Element::Imaginary,
                    base_multiplier_bp: param_bp(raw, s4, 0)?,
                    per_stack_multiplier_bp: param_bp(raw, s4, 4)?,
                    sp_hit_milli: sp_milli(raw, s4)?,
                    corrosion_transfer_bp: param_bp(raw, s4, 1)?,
                    corrosion_heal_bp: param_bp(raw, s4, 2)?,
                    corrosion_strongth_bp: param_bp(raw, s4, 3)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::ElitesB(
            Ai::GoldenBloodSerpent,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::GoldenBloodSerpent {
            counter_multiplier_bp: param_bp(raw, s5, 0)?,
            counter_sp_hit_milli: sp_milli(raw, s5)?,
            corrosion_transfer_bp: param_bp(raw, s5, 1)?,
            corrosion_heal_bp: param_bp(raw, s5, 2)?,
            corrosion_strongth_bp: param_bp(raw, s5, 3)?,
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
        Ai::StrifeClaymore => select_strife_claymore(state, ctx, rng),
        Ai::SunGriffin => select_sun_griffin(state, ctx, rng),
        Ai::MoonUnicorn => select_moon_unicorn(state, ctx, rng),
        Ai::GoldenBloodSerpent => select_golden_blood_serpent(state, ctx, rng),
    }
}

fn select_strife_claymore(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 5;
            Some(if ctx.has_left_three_ally { 0 } else { 1 })
        }
        5 => {
            state.ai_flag = 2;
            Some(4) // Skill05 快从坟墓中苏生
        }
        2 => {
            state.ai_flag = 3;
            Some(if ctx.has_right_three_ally { 1 } else { 0 })
        }
        3 => {
            if ctx.has_more_actions {
                Some(if ctx.has_left_three_ally { 0 } else { 1 })
            } else {
                state.ai_flag = 4;
                state.extra_action_enabled = false;
                Some(2) // Skill03 像威猛暴怒的雄狮
            }
        }
        _ => {
            state.ai_flag = 1;
            Some(3) // Skill04 在滔滔血海中沉溺
        }
    }
}

fn select_sun_griffin(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 穿透黑暗
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 降示黎明
        }
        3 => {
            state.ai_flag = 4;
            Some(0) // Skill01 穿透黑暗
        }
        4 => {
            state.ai_flag = 5;
            state.extra_action_enabled = false;
            Some(2) // Skill03 点亮未来
        }
        _ => {
            state.ai_flag = 1;
            Some(3) // Skill04 赞美艾格勒
        }
    }
}

fn select_moon_unicorn(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 创造月光
        }
        2 => {
            state.ai_flag = 3;
            state.extra_action_enabled = false;
            Some(2) // Skill03 两倍上弦月
        }
        3 => {
            state.ai_flag = 4;
            Some(3) // Skill04 六倍满月
        }
        4 => {
            state.ai_flag = 5;
            Some(0) // Skill01 创造月光
        }
        _ => {
            state.ai_flag = 1;
            Some(1) // Skill02 三倍下弦月
        }
    }
}

fn select_golden_blood_serpent(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(1) // Skill02 罪血呛吐
        }
        2 => {
            if ctx.has_more_actions {
                Some(0) // Skill01 罪血鞭笞
            } else {
                state.ai_flag = 3;
                state.extra_action_enabled = false;
                Some(2) // Skill03 威慑警戒
            }
        }
        3 => {
            state.ai_flag = 4;
            Some(3) // Skill04 罪血涡旋
        }
        4 => {
            state.ai_flag = 5;
            Some(0) // Skill01 罪血鞭笞
        }
        5 => {
            if ctx.has_more_actions {
                Some(1) // Skill02 罪血呛吐
            } else {
                state.ai_flag = 6;
                state.extra_action_enabled = false;
                Some(2) // Skill03 威慑警戒
            }
        }
        _ => {
            state.ai_flag = 1;
            Some(3) // Skill04 罪血涡旋
        }
    }
}
