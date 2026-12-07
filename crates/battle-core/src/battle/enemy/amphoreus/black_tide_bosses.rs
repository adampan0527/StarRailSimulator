//! Amphoreus black-tide bosses: Flame Reaver, Anti-Creator, Irontomb, and Zandar kits and AI.

mod resolve;
mod select;

pub(super) use select::select_skill;

use crate::{BattleError, fixture::Element};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
    catalog::{RawEnemy, scaled_u32},
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    FlameReaver,
    AntiCreatorCore,
    IrontombPhantom,
    Zandar,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    FlameReaverSummonBlast {
        main_bp: u32,
        adj_bp: u32,
        hp_cost_bp: u32,
        sp_hit_milli: u32,
    },
    FlameReaverSummonAoe {
        multiplier_bp: u32,
        hp_cost_bp: u32,
        sp_hit_milli: u32,
    },
    FlameReaverPrepareCoSacrifice,
    FlameReaverCoSacrificeAbsorb {
        sp_hit_milli: u32,
    },
    FlameReaverP1Finisher {
        final_bp: u32,
        per_stack_bp: u32,
        sp_hit_milli: u32,
    },
    FlameReaverP2Charge {
        calamity_gain: u8,
        hp_cost_bp: u32,
    },
    FlameReaverP2Finisher {
        base_bp: u32,
        per_stack_bp: u32,
        sp_hit_milli: u32,
    },
    AntiCreatorAttack {
        element: Element,
        aoe: bool,
        use_part_locked: bool,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hate_gain_bp: u32,
        energy_drain_ratio_bp: u32,
        time_lock_value: u8,
        time_lock_advance_step: u8,
        clear_part_charge: u8,
    },
    AntiCreatorSkill07Charge,
    AntiCreatorSkill08Unleash {
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hate_gain_bp: u32,
        energy_drain_ratio_bp: u32,
        time_lock_value: u8,
        time_lock_advance_step: u8,
    },
    IrontombFallOfErudition,
    ZandarPotentialRealize {
        damage_bp: u32,
        heal_bp: u32,
    },
    ZandarAntinomy {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        target_count: u8,
        duration_turns: u8,
        ult_hp_loss_bp: u32,
    },
    ZandarSwitchToPhase2,
    ZandarDefragOptimize {
        law_hp_loss_bp: u32,
    },
    ZandarFirstCause {
        element: Element,
        base_total_multiplier_bp: u32,
        per_stack_bonus_bp: u32,
        sp_hit_milli: u32,
        entangle_chance_bp: u32,
        entangle_delay_bp: u16,
        entangle_dmg_bp: u32,
        entangle_turns: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "4034010" => build_4034010(raw),
        "4035010" => build_4035010(raw),
        "4035020" => build_4035020(raw),
        "4044010" => build_4044010(raw),
        _ => Ok(None),
    }
}

fn build_4034010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "403401001")?;
    let s2 = find_skill(raw, "403401002")?;
    let s3 = find_skill(raw, "403401003")?;
    let s6 = find_skill(raw, "403401004")?;
    let s4 = find_skill(raw, "403401005")?;
    let s5 = find_skill(raw, "403401006")?;
    let s7 = find_skill(raw, "403401007")?;
    let sp1 = find_skill(raw, "403401008")?;
    let hp_cost_bp = param_bp(raw, s1, 2)?; // 0.05 = 500 bp
    let max_calamity = u8::try_from(param_turns(raw, sp1, 1)?).unwrap_or(16);
    let skills = vec![
        // [0] Skill01 亡死的黑云
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::FlameReaverSummonBlast {
                    main_bp: param_bp(raw, s1, 0)?,
                    adj_bp: param_bp(raw, s1, 1)?,
                    hp_cost_bp,
                    sp_hit_milli: sp_milli(raw, s1)?,
                },
            )),
        },
        // [1] Skill02 将尽的命数
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::FlameReaverSummonAoe {
                    multiplier_bp: param_bp(raw, s2, 0)?,
                    hp_cost_bp,
                    sp_hit_milli: sp_milli(raw, s2)?,
                },
            )),
        },
        // [2] Skill03 相混的道途
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::FlameReaverPrepareCoSacrifice,
            )),
        },
        // [3] Skill06 幽冥的悼念
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::FlameReaverCoSacrificeAbsorb {
                    sp_hit_milli: sp_milli(raw, s6)?,
                },
            )),
        },
        // [4] Skill05 却是必要的苦难
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::FlameReaverP1Finisher {
                    final_bp: param_bp(raw, s5, 0)?,
                    per_stack_bp: param_bp(raw, s5, 1)?,
                    sp_hit_milli: sp_milli(raw, s5)?,
                },
            )),
        },
        // [5] Skill04 沉默的悲叹
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::FlameReaverP2Charge {
                    calamity_gain: u8::try_from(param_turns(raw, s4, 0)?).unwrap_or(8),
                    hp_cost_bp: param_bp(raw, s4, 1)?,
                },
            )),
        },
        // [6] Skill07 莫因舍弃而哭泣
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::FlameReaverP2Finisher {
                    base_bp: param_bp(raw, s7, 1)?,
                    per_stack_bp: param_bp(raw, s7, 0)?,
                    sp_hit_milli: sp_milli(raw, s7)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::BlackTideBosses(
            Ai::FlameReaver,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "4032020".into(),
            "4032020".into(),
            "4032020".into(),
            "4032020".into(),
        ],
        passive: EnemyPassiveKind::FlameReaverBoss {
            max_calamity,
            dr_per_stack_bp: 1_000,
            initial_dr_stacks: 4,
            hp_cost_bp,
        },
        skills,
    }))
}

fn build_4035010_skills(raw: &RawEnemy) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let mut skills = build_4035010_skills_a(raw)?;
    skills.extend(build_4035010_skills_b(raw)?);
    Ok(skills)
}

fn build_4035010_skills_a(raw: &RawEnemy) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s1 = find_skill(raw, "403501001")?;
    let s2 = find_skill(raw, "403501002")?;
    let s3 = find_skill(raw, "403501003")?;
    let s4 = find_skill(raw, "403501004")?;
    let s4_lock_val = u8::try_from(param_turns(raw, s4, 2)?).unwrap_or(3);
    let s4_lock_step = u8::try_from(param_turns(raw, s4, 3)?).unwrap_or(2);
    Ok(vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::AntiCreatorAttack {
                    element: Element::Physical,
                    aoe: false,
                    use_part_locked: false,
                    multiplier_bp: param_bp(raw, s1, 0)?,
                    sp_hit_milli: sp_milli(raw, s1)?,
                    hate_gain_bp: param_bp(raw, s1, 1)?,
                    energy_drain_ratio_bp: 0,
                    time_lock_value: 0,
                    time_lock_advance_step: 0,
                    clear_part_charge: 0,
                },
            )),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::AntiCreatorAttack {
                    element: Element::Physical,
                    aoe: true,
                    use_part_locked: false,
                    multiplier_bp: param_bp(raw, s2, 0)?,
                    sp_hit_milli: sp_milli(raw, s2)?,
                    hate_gain_bp: param_bp(raw, s2, 1)?,
                    energy_drain_ratio_bp: 0,
                    time_lock_value: 0,
                    time_lock_advance_step: 0,
                    clear_part_charge: 0,
                },
            )),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::AntiCreatorAttack {
                    element: Element::Quantum,
                    aoe: false,
                    use_part_locked: true,
                    multiplier_bp: param_bp(raw, s3, 0)?,
                    sp_hit_milli: 0,
                    hate_gain_bp: param_bp(raw, s3, 2)?,
                    energy_drain_ratio_bp: param_bp(raw, s3, 1)?,
                    time_lock_value: 0,
                    time_lock_advance_step: 0,
                    clear_part_charge: 2,
                },
            )),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::AntiCreatorAttack {
                    element: Element::Imaginary,
                    aoe: false,
                    use_part_locked: true,
                    multiplier_bp: param_bp(raw, s4, 0)?,
                    sp_hit_milli: sp_milli(raw, s4)?,
                    hate_gain_bp: param_bp(raw, s4, 1)?,
                    energy_drain_ratio_bp: 0,
                    time_lock_value: s4_lock_val,
                    time_lock_advance_step: s4_lock_step,
                    clear_part_charge: 1,
                },
            )),
        },
    ])
}

fn build_4035010_skills_b(raw: &RawEnemy) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s4 = find_skill(raw, "403501004")?;
    let s5 = find_skill(raw, "403501005")?;
    let s6 = find_skill(raw, "403501006")?;
    let s7 = find_skill(raw, "403501007")?;
    let s8 = find_skill(raw, "403501008")?;
    let s4_lock_val = u8::try_from(param_turns(raw, s4, 2)?).unwrap_or(3);
    let s4_lock_step = u8::try_from(param_turns(raw, s4, 3)?).unwrap_or(2);
    let s6_lock_val = u8::try_from(param_turns(raw, s6, 2)?).unwrap_or(3);
    let s6_lock_step = u8::try_from(param_turns(raw, s6, 3)?).unwrap_or(2);
    Ok(vec![
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::AntiCreatorAttack {
                    element: Element::Quantum,
                    aoe: true,
                    use_part_locked: false,
                    multiplier_bp: param_bp(raw, s5, 0)?,
                    sp_hit_milli: 0,
                    hate_gain_bp: param_bp(raw, s5, 2)?,
                    energy_drain_ratio_bp: param_bp(raw, s5, 1)?,
                    time_lock_value: 0,
                    time_lock_advance_step: 0,
                    clear_part_charge: 2,
                },
            )),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::AntiCreatorAttack {
                    element: Element::Imaginary,
                    aoe: false,
                    use_part_locked: true,
                    multiplier_bp: param_bp(raw, s6, 0)?,
                    sp_hit_milli: sp_milli(raw, s6)?,
                    hate_gain_bp: param_bp(raw, s6, 1)?,
                    energy_drain_ratio_bp: 0,
                    time_lock_value: s6_lock_val,
                    time_lock_advance_step: s6_lock_step,
                    clear_part_charge: 1,
                },
            )),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::AntiCreatorSkill07Charge,
            )),
        },
        EnemySkillPlan {
            id: s8.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::AntiCreatorSkill08Unleash {
                    multiplier_bp: param_bp(raw, s8, 0)?,
                    sp_hit_milli: sp_milli(raw, s8)?,
                    hate_gain_bp: param_bp(raw, s8, 1)?,
                    energy_drain_ratio_bp: param_bp(raw, s8, 2)?,
                    time_lock_value: s4_lock_val,
                    time_lock_advance_step: s4_lock_step,
                },
            )),
        },
    ])
}

fn build_4035010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let sp1 = find_skill(raw, "403501009")?;
    let sp2 = find_skill(raw, "403501010")?;
    let sp3 = find_skill(raw, "403501012")?;
    let break_hate_reduce_bp = scaled_u32(
        sp3.params.get(1).copied().unwrap_or(20.0) * 100.0,
        "breakHateReduce",
        &raw.id,
    )?;
    let skills = build_4035010_skills(raw)?;
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::BlackTideBosses(
            Ai::AntiCreatorCore,
        ))),
        actions_per_turn: 1,
        summon_specs: vec!["4035020".into(), "4032060".into(), "4032070".into()],
        passive: EnemyPassiveKind::AntiCreatorCore {
            dr_none_broken_bp: param_bp(raw, sp2, 0)?,
            dr_one_broken_bp: param_bp(raw, sp2, 1)?,
            phase1_hp_ratio_bp: param_bp(raw, sp2, 2)?,
            phase2_hp_ratio_bp: param_bp(raw, sp2, 3)?,
            phase3_hp_ratio_bp: param_bp(raw, sp2, 4)?,
            hate_tier_thresholds_bp: [
                param_bp(raw, sp1, 4)?,
                param_bp(raw, sp1, 0)?,
                param_bp(raw, sp1, 1)?,
                param_bp(raw, sp1, 2)?,
            ],
            break_hate_reduce_bp,
        },
        skills,
    }))
}

fn build_4035020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let sp1 = find_skill(raw, "403502001")?; // 「智识」的陨落
    let skills = vec![EnemySkillPlan {
        id: sp1.id.clone(),
        action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
            Skill::IrontombFallOfErudition,
        )),
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::BlackTideBosses(
            Ai::IrontombPhantom,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::IrontombPhantom,
        skills,
    }))
}

fn build_4044010_skills(raw: &RawEnemy) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s3 = find_skill(raw, "404401003")?;
    let s3_duration = u8::try_from(param_turns(raw, s3, 1)?).unwrap_or(1);
    let s3_hp_loss_bp = param_bp(raw, s3, 2)?;
    let mut skills = build_4044010_p1_skills(raw, s3_duration, s3_hp_loss_bp)?;
    skills.extend(build_4044010_p2_skills(raw, s3_duration, s3_hp_loss_bp)?);
    Ok(skills)
}

fn build_4044010_p1_skills(
    raw: &RawEnemy,
    s3_duration: u8,
    s3_hp_loss_bp: u32,
) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s1 = find_skill(raw, "404401001")?;
    let s2 = find_skill(raw, "404401002")?;
    let s3 = find_skill(raw, "404401003")?;
    let s4 = find_skill(raw, "404401004")?;
    let s5 = find_skill(raw, "404401005")?;
    Ok(vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Quantum,
                main_multiplier_bp: param_bp(raw, s1, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s1, 1)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                adjacent_sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::ZandarPotentialRealize {
                    damage_bp: param_bp(raw, s2, 0)?,
                    heal_bp: param_bp(raw, s2, 1)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::ZandarAntinomy {
                    element: Element::Quantum,
                    multiplier_bp: param_bp(raw, s3, 0)?,
                    sp_hit_milli: sp_milli(raw, s3)?,
                    target_count: 1,
                    duration_turns: s3_duration,
                    ult_hp_loss_bp: s3_hp_loss_bp,
                },
            )),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::BounceAttack {
                element: Element::Quantum,
                primary_multiplier_bp: param_bp(raw, s4, 0)?,
                primary_sp_hit_milli: sp_milli(raw, s4)?,
                bounce_count: 5,
                bounce_multiplier_bp: param_bp(raw, s4, 0)?,
                bounce_sp_hit_milli: sp_milli(raw, s4)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::ZandarSwitchToPhase2,
            )),
        },
    ])
}

fn build_4044010_p2_skills(
    raw: &RawEnemy,
    s3_duration: u8,
    s3_hp_loss_bp: u32,
) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s11 = find_skill(raw, "404401006")?;
    let s12 = find_skill(raw, "404401007")?;
    let s13 = find_skill(raw, "404401008")?;
    let s14 = find_skill(raw, "404401009")?;
    let s16 = find_skill(raw, "404401010")?;
    Ok(vec![
        EnemySkillPlan {
            id: s11.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Quantum,
                main_multiplier_bp: param_bp(raw, s11, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s11, 1)?,
                sp_hit_milli: sp_milli(raw, s11)?,
                adjacent_sp_hit_milli: sp_milli(raw, s11)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s12.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::ZandarDefragOptimize {
                    law_hp_loss_bp: param_bp(raw, s12, 0)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s13.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::ZandarAntinomy {
                    element: Element::Quantum,
                    multiplier_bp: param_bp(raw, s13, 0)?,
                    sp_hit_milli: sp_milli(raw, s13)?,
                    target_count: 2,
                    duration_turns: s3_duration,
                    ult_hp_loss_bp: s3_hp_loss_bp,
                },
            )),
        },
        EnemySkillPlan {
            id: s14.id.clone(),
            action: EnemySkillAction::BounceAttack {
                element: Element::Quantum,
                primary_multiplier_bp: param_bp(raw, s14, 0)?,
                primary_sp_hit_milli: sp_milli(raw, s14)?,
                bounce_count: 5,
                bounce_multiplier_bp: param_bp(raw, s14, 0)?,
                bounce_sp_hit_milli: sp_milli(raw, s14)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s16.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::BlackTideBosses(
                Skill::ZandarFirstCause {
                    element: Element::Quantum,
                    base_total_multiplier_bp: param_bp(raw, s16, 0)?,
                    per_stack_bonus_bp: param_bp(raw, s16, 1)?,
                    sp_hit_milli: sp_milli(raw, s16)?,
                    entangle_chance_bp: param_bp(raw, s16, 2)?,
                    entangle_delay_bp: param_u16_bp(raw, s16, 3)?,
                    entangle_dmg_bp: param_bp(raw, s16, 4)?,
                    entangle_turns: param_turns(raw, s16, 5)?,
                },
            )),
        },
    ])
}

fn build_4044010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let p1 = find_skill(raw, "404401011")?;
    let p2 = find_skill(raw, "404401012")?;
    let p3 = find_skill(raw, "404401013")?;
    let phase1_threshold = u8::try_from(param_turns(raw, p1, 0)?).unwrap_or(4);
    let phase2_threshold = u8::try_from(param_turns(raw, p2, 1)?).unwrap_or(10);
    let form_switch_vuln_bp = param_bp(raw, p3, 2)?;
    let form_switch_max_stacks = u8::try_from(param_turns(raw, p3, 5)?).unwrap_or(5);
    let skills = build_4044010_skills(raw)?;
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::BlackTideBosses(
            Ai::Zandar,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "4012010".into(),
            "4012010".into(),
            "4012010".into(),
            "4012010".into(),
            "4032010".into(),
            "4032010".into(),
            "4032030".into(),
            "4032030".into(),
        ],
        passive: EnemyPassiveKind::ZandarEntelechy {
            phase1_spawn_threshold: phase1_threshold,
            phase2_defeat_threshold: phase2_threshold,
            form_switch_vuln_bp,
            form_switch_max_stacks,
        },
        skills,
    }))
}
