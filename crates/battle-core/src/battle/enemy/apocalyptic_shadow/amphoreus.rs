//! Apocalyptic Shadow Amphoreus bosses (Nikador, Pollux, Flame Reaver, Judge of Oblivion):
//! passive definitions, kit construction, AI and skill dispatch.

mod helpers;
mod resolve;
mod select;

pub(super) use select::select_skill;

use crate::{BattleError, fixture::Element};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
    catalog::RawEnemy,
    kit::{EliteKitSpec, find_skill, param_bp, param_u16_bp, param_u32, sp_milli},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Nikador,
    Pollux,
    FlameReaver,
    JudgeOfOblivion,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Passive {
    NikadorBoss {
        steadfast_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u16,
        p1_armor_layers: u8,
        p2_armor_layers: u8,
        armor_dr_bp: u32,
        armor_break_hp_bp: u32,
        p1_armor_break_toughness: u16,
        p2_armor_break_toughness: u16,
    },
    NikadorConquered {
        death_boss_hp_bp: u32,
        death_boss_toughness: u16,
    },
    PolluxBoss {
        steadfast_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u16,
        dream_threshold: u8,
        locked_extra_dr_bp: u32,
    },
    PolluxArm {
        break_boss_toughness: u16,
        break_boss_hp_bp: u32,
        fragrance_heal_bp: u32,
    },
    FlameReaverBoss {
        steadfast_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u16,
        vessel_death_toughness: u16,
        vessel_death_hp_bp: u32,
    },
    FlameReaverVessel,
    JudgeBoss {
        steadfast_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u16,
        backlash_vuln_bp: u32,
        summon_death_toughness: u16,
    },
    JudgePheasant,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    NikadorBounce {
        multiplier_bp: u32,
        hits: u8,
        delay_bp: u16,
        sp_hit_milli: u32,
    },
    NikadorEnhanceArmor {
        multiplier_bp: u32,
        bonus_layers: u8,
        sp_hit_milli: u32,
    },
    NikadorSharedUltimate {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxSingle {
        multiplier_bp: u32,
        decay_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxSharedAoe {
        multiplier_bp: u32,
        decay_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxDecayAoe {
        decay_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxRecoverArms,
    PolluxArmStrike {
        single_bp: u32,
        blast_main_bp: u32,
        blast_adj_bp: u32,
        sp_hit_milli: u32,
    },
    FlameReaverSummonAttack {
        aoe: bool,
        main_bp: u32,
        adj_bp: u32,
        sp_hit_milli: u32,
    },
    FlameReaverEnhanceVessels,
    FlameReaverCoAttackAbsorb {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    FlameReaverShackleBreak,
    FlameReaverChargeCalamity {
        stacks: u8,
    },
    FlameReaverCalamityUltimate {
        base_bp: u32,
        per_stack_bp: u32,
        sp_hit_milli: u32,
    },
    JudgeShieldCheckStrike {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    JudgeSummonPheasants,
    JudgeTargetLock,
    JudgeChargeBehead,
    JudgeBeheadUltimate {
        locked_bp: u32,
        other_bp: u32,
        sp_hit_milli: u32,
    },
}

pub(in crate::battle::enemy) fn skill_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::ApocalypticShadow(super::Skill::Amphoreus(skill))
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "4014013" => build_4014013(raw),
        "4014036" => build_4014036(raw),
        "4034013" => build_4034013(raw),
        "4064012" => build_4064012(raw),
        _ => Ok(None),
    }
}

fn build_4014013(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "401401301")?; // [2.4]
    let s2 = find_skill(raw, "401401303")?; // [3.6]
    let s3 = find_skill(raw, "401401305")?; // [2.8]
    let s4 = find_skill(raw, "401401307")?; // [1.2, 5]
    let s5 = find_skill(raw, "401401309")?; // [0.8, 25, 0.5, 0.5]
    let s6 = find_skill(raw, "401401310")?; // [22]
    let sp1 = find_skill(raw, "401401311")?; // [12, 0.1, 0.03, 1, 0.25, 0.003, 240]
    let sp2 = find_skill(raw, "401401312")?; // [49, 1, 1, 0.5, 960]
    let ex1 = find_skill(raw, "401401316")?; // [0.5, 1, 1.5]
    let p1_layers = u8::try_from(param_u32(raw, sp1, 0)?)
        .map_err(|_| BattleError::InvalidInput("4014013 p1 layers overflow".into()))?;
    let p2_layers = u8::try_from(param_u32(raw, sp2, 0)?)
        .map_err(|_| BattleError::InvalidInput("4014013 p2 layers overflow".into()))?;
    let p1_break_t = u16::try_from(param_u32(raw, sp1, 6)?)
        .map_err(|_| BattleError::InvalidInput("4014013 p1 toughness overflow".into()))?;
    let p2_break_t = u16::try_from(param_u32(raw, sp2, 4)?)
        .map_err(|_| BattleError::InvalidInput("4014013 p2 toughness overflow".into()))?;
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
            action: EnemySkillAction::SingleAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: skill_action(Skill::NikadorBounce {
                multiplier_bp: param_bp(raw, s4, 0)?,
                hits: u8::try_from(param_u32(raw, s4, 1)?).unwrap_or(5),
                delay_bp: 1_000,
                sp_hit_milli: sp_milli(raw, s4)?,
            }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: skill_action(Skill::NikadorEnhanceArmor {
                multiplier_bp: param_bp(raw, s5, 0)?,
                bonus_layers: u8::try_from(param_u32(raw, s5, 1)?).unwrap_or(12),
                sp_hit_milli: sp_milli(raw, s5)?,
            }),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: skill_action(Skill::NikadorSharedUltimate {
                multiplier_bp: param_bp(raw, s6, 0)?,
                sp_hit_milli: sp_milli(raw, s6)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::Amphoreus(
            Ai::Nikador,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "4012061".into(),
            "4012061".into(),
            "4012061".into(),
            "4012061".into(),
        ],
        passive: EnemyPassiveKind::AsAmphoreus(Passive::NikadorBoss {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp: param_u16_bp(raw, ex1, 2)?,
            p1_armor_layers: p1_layers,
            p2_armor_layers: p2_layers,
            armor_dr_bp: param_bp(raw, sp1, 1)?,
            armor_break_hp_bp: param_bp(raw, sp1, 2)?,
            p1_armor_break_toughness: p1_break_t,
            p2_armor_break_toughness: p2_break_t,
        }),
        skills,
    }))
}

fn build_4014036(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "401403601")?; // [4, 0.15]
    let s2 = find_skill(raw, "401403602")?; // [12, 0.15]
    let s3 = find_skill(raw, "401403603")?; // [0.3]
    let s4 = find_skill(raw, "401403604")?; // []
    let s6 = find_skill(raw, "401403606")?; // [0.8]
    let sp2 = find_skill(raw, "401403607")?; // [1, 0.8, 0.2, 1, 0, 5]
    let ex1 = find_skill(raw, "401403609")?; // [0.5, 1, 1.5]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: skill_action(Skill::PolluxSingle {
                multiplier_bp: param_bp(raw, s1, 0)?,
                decay_bp: param_bp(raw, s1, 1)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: skill_action(Skill::PolluxSharedAoe {
                multiplier_bp: param_bp(raw, s2, 0)?,
                decay_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: sp_milli(raw, s2)?,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: skill_action(Skill::PolluxDecayAoe {
                decay_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
            }),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: skill_action(Skill::PolluxRecoverArms),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: skill_action(Skill::PolluxDecayAoe {
                decay_bp: param_bp(raw, s6, 0)?,
                sp_hit_milli: sp_milli(raw, s6)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::Amphoreus(
            Ai::Pollux,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["4012076".into(), "4012077".into()],
        passive: EnemyPassiveKind::AsAmphoreus(Passive::PolluxBoss {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp: param_u16_bp(raw, ex1, 2)?,
            dream_threshold: u8::try_from(param_u32(raw, sp2, 5)?).unwrap_or(5),
            locked_extra_dr_bp: 3_000,
        }),
        skills,
    }))
}

fn build_4034013(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "403401301")?; // [3, 1]
    let s2 = find_skill(raw, "403401302")?; // [2]
    let s3 = find_skill(raw, "403401303")?; // [1.5]
    let s6 = find_skill(raw, "403401304")?; // []
    let s31 = find_skill(raw, "403401305")?; // []
    let s4 = find_skill(raw, "403401306")?; // [8, 0.003, 2.5]
    let s5 = find_skill(raw, "403401307")?; // [2, 0.2, 2]
    let s7 = find_skill(raw, "403401308")?; // [1, 0.4, 2.5]
    let sp1 = find_skill(raw, "403401309")?; // [135, 16, 0.003]
    let ex1 = find_skill(raw, "403401311")?; // [0.5, 1, 1.5]
    let s8 = find_skill(raw, "403401316")?; // []
    let vessel_t = u16::try_from(param_u32(raw, sp1, 0)?)
        .map_err(|_| BattleError::InvalidInput("4034013 vessel toughness overflow".into()))?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: skill_action(Skill::FlameReaverSummonAttack {
                aoe: false,
                main_bp: param_bp(raw, s1, 0)?,
                adj_bp: param_bp(raw, s1, 1)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: skill_action(Skill::FlameReaverSummonAttack {
                aoe: true,
                main_bp: param_bp(raw, s2, 0)?,
                adj_bp: 0,
                sp_hit_milli: sp_milli(raw, s2)?,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: skill_action(Skill::FlameReaverEnhanceVessels),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: skill_action(Skill::FlameReaverCoAttackAbsorb {
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s6)?,
            }),
        },
        EnemySkillPlan {
            id: s8.id.clone(),
            action: skill_action(Skill::FlameReaverShackleBreak),
        },
        EnemySkillPlan {
            id: s31.id.clone(),
            action: skill_action(Skill::FlameReaverChargeCalamity { stacks: 4 }),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: skill_action(Skill::FlameReaverChargeCalamity { stacks: 8 }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: skill_action(Skill::FlameReaverCalamityUltimate {
                base_bp: param_bp(raw, s5, 0)?,
                per_stack_bp: param_bp(raw, s5, 1)?,
                sp_hit_milli: sp_milli(raw, s5)?,
            }),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: skill_action(Skill::FlameReaverCalamityUltimate {
                base_bp: param_bp(raw, s7, 0)?,
                per_stack_bp: param_bp(raw, s7, 1)?,
                sp_hit_milli: sp_milli(raw, s7)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::Amphoreus(
            Ai::FlameReaver,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "403202111".into(),
            "403202111".into(),
            "403202111".into(),
            "403202111".into(),
        ],
        passive: EnemyPassiveKind::AsAmphoreus(Passive::FlameReaverBoss {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp: param_u16_bp(raw, ex1, 2)?,
            vessel_death_toughness: vessel_t,
            vessel_death_hp_bp: 300,
        }),
        skills,
    }))
}

fn build_4064012(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "406401201")?; // [4, 180, 0]
    let s2 = find_skill(raw, "406401202")?; // [0, 0, 120, 0.5]
    let s3 = find_skill(raw, "406401203")?; // [0.5, 0, 3]
    let s4 = find_skill(raw, "406401204")?; // [6, 180]
    let s5 = find_skill(raw, "406401205")?; // [3.5, 0.5, 0.2, 0.5]
    let s6 = find_skill(raw, "406401206")?; // [1]
    let s7 = find_skill(raw, "406401207")?; // [12, 4, 0.5]
    let sp2 = find_skill(raw, "406401209")?; // [0.25]
    let ex1 = find_skill(raw, "406401213")?; // [0.5, 1, 1.5]
    let summon_t = u16::try_from(param_u32(raw, s2, 2)?)
        .map_err(|_| BattleError::InvalidInput("4064012 summon toughness overflow".into()))?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: skill_action(Skill::JudgeShieldCheckStrike {
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: skill_action(Skill::JudgeSummonPheasants),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: skill_action(Skill::JudgeTargetLock),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: skill_action(Skill::JudgeShieldCheckStrike {
                multiplier_bp: param_bp(raw, s4, 0)?,
                sp_hit_milli: sp_milli(raw, s4)?,
            }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: skill_action(Skill::JudgeChargeBehead),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: skill_action(Skill::JudgeBeheadUltimate {
                locked_bp: param_bp(raw, s7, 0)?,
                other_bp: param_bp(raw, s7, 1)?,
                sp_hit_milli: sp_milli(raw, s7)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::Amphoreus(
            Ai::JudgeOfOblivion,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["406201002".into(), "406201002".into()],
        passive: EnemyPassiveKind::AsAmphoreus(Passive::JudgeBoss {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp: param_u16_bp(raw, ex1, 2)?,
            backlash_vuln_bp: param_bp(raw, sp2, 0)?,
            summon_death_toughness: summon_t,
        }),
        skills,
    }))
}
