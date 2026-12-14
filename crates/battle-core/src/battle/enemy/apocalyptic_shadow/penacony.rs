//! Apocalyptic Shadow Penacony bosses (Banacademic, Argenti, Sunday, Aventurine):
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
    Banacademic,
    Argenti,
    Sunday,
    Aventurine,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Passive {
    BanacademicBoss {
        steadfast_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u16,
        channel_flip_toughness: u16,
        all_broken_hit_toughness: u16,
    },
    BanacademicStaff {
        staff_kind: u8,
        hit_threshold: u8,
        reward_param_bp: u32,
    },
    ArgentiBoss {
        steadfast_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u16,
        crowd_dr_per_ally_bp: u32,
        crowd_dmg_per_ally_bp: u32,
        soul_reinforce_bp: u32,
    },
    ArgentiStatue {
        statue_kind: u8,
        death_param_bp: u32,
        death_toughness: u16,
    },
    SundayBoss {
        steadfast_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u16,
        stance_layers: u8,
    },
    SundayEcho {
        break_boss_toughness: u16,
    },
    AventurineBoss {
        steadfast_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u16,
        points_dr_bp: u32,
        points_vuln_bp: u32,
        p1_points: u16,
        p2_points: u16,
        p1_dice_pool: u8,
        p2_dice_pool: u8,
    },
    AventurineDice {
        double_luck: bool,
        death_boss_toughness: u16,
        death_boss_hp_bp: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    BanacademicPerformance {
        multiplier_bp: u32,
        burn_chance_bp: u32,
        burn_mult_bp: u16,
        burn_turns: u32,
        atk_buff_bp: u32,
    },
    BanacademicStaffAction {
        staff_kind: u8,
        multiplier_bp: u32,
        adjacent_bp: u32,
        sp_hit_milli: u32,
        param_bp: u32,
    },
    ArgentiSummonStance {
        stance: u8,
        statue_id: &'static str,
    },
    ArgentiSpearSweep {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ArgentiShieldReturn {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ArgentiAwardCharge,
    ArgentiUnstoppableFate {
        base_mult_bp: u32,
        per_laurel_bp: u32,
        sp_hit_milli: u32,
    },
    ArgentiSoulReclaim {
        per_statue_dmg_bp: u32,
    },
    ArgentiStatueAction {
        statue_kind: u8,
        normal_bp: u32,
        soulfreed_bp: u32,
        sp_hit_milli: u32,
    },
    SundayCharge {
        recover_echoes: bool,
    },
    SundayChorusAttack {
        aoe: bool,
        boss_mult_bp: u32,
        echo_mult_bp: u32,
        fail_toughness: u16,
        sp_hit_milli: u32,
    },
    SundayInTheLight {
        shield_hp_bp: u32,
        dmg_bonus_bp: u32,
    },
    SundayAlienDream,
    SundayWordCharge,
    SundayWordUnleash {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    AventurineBounce {
        multiplier_bp: u32,
        p1_hits: u8,
        p2_hits: u8,
        sp_hit_milli: u32,
    },
    AventurineCommission {
        multiplier_bp: u32,
        energy_drain_milli: u32,
    },
    AventurineActivateDice {
        all: bool,
    },
    AventurineAllInAttack {
        aoe: bool,
        multiplier_bp: u32,
        imprison_chance_bp: u32,
        imprison_delay_bp: u16,
        sp_hit_milli: u32,
    },
    AventurineDoubleLuckDepart,
}

pub(in crate::battle::enemy) fn skill_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::ApocalypticShadow(super::Skill::Penacony(skill))
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "3004021" => build_3004021(raw),
        "3024013" => build_3024013(raw),
        "3025013" => build_3025013(raw),
        "8034012" => build_8034012(raw),
        _ => Ok(None),
    }
}

fn build_3004021(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s8 = find_skill(raw, "300402103")?; // params=[1.5, 0, 1, 0.5, 2, 0.15]
    let ex1 = find_skill(raw, "300402105")?; // params=[0.5, 1, 1.5, 1]
    let sp1 = find_skill(raw, "300402110")?; // params=[56, 56, 56, 56, 6, 0]
    let break_delay_bp = param_u16_bp(raw, ex1, 2)?;
    let channel_flip_toughness = u16::try_from(param_u32(raw, sp1, 0)?)
        .map_err(|_| BattleError::InvalidInput("3004021 toughness overflow".into()))?;
    let all_broken_hit_toughness = u16::try_from(param_u32(raw, sp1, 4)?)
        .map_err(|_| BattleError::InvalidInput("3004021 hit toughness overflow".into()))?;
    let burn_mult_bp = param_u16_bp(raw, s8, 3)?;
    let skills = vec![EnemySkillPlan {
        id: s8.id.clone(),
        action: skill_action(Skill::BanacademicPerformance {
            multiplier_bp: param_bp(raw, s8, 0)?,
            burn_chance_bp: param_bp(raw, s8, 2)?,
            burn_mult_bp,
            burn_turns: param_u32(raw, s8, 4)?,
            atk_buff_bp: param_bp(raw, s8, 5)?,
        }),
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::Penacony(
            Ai::Banacademic,
        ))),
        actions_per_turn: 1,
        summon_specs: vec![
            "3002022".into(),
            "3002012".into(),
            "3003015".into(),
            "3002042".into(),
        ],
        passive: EnemyPassiveKind::AsPenacony(Passive::BanacademicBoss {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp,
            channel_flip_toughness,
            all_broken_hit_toughness,
        }),
        skills,
    }))
}

fn build_3024013(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let ex1 = find_skill(raw, "302401322")?; // 破竹之势 [0.5, 1, 1.5]
    let ex2 = find_skill(raw, "302401323")?; // 攻守易型 [0.05, 0.1, 0.1]
    let ex4 = find_skill(raw, "302401325")?; // 众星拱卫 [0.05, 0.03]
    let skills = build_3024013_skills(raw)?;
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::Penacony(
            Ai::Argenti,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "3021032".into(),
            "3021032".into(),
            "3021032".into(),
            "3021032".into(),
            "3021042".into(),
            "3021042".into(),
            "3021042".into(),
            "3021042".into(),
            "3021022".into(),
            "3021022".into(),
            "3021022".into(),
            "3021022".into(),
        ],
        passive: EnemyPassiveKind::AsPenacony(Passive::ArgentiBoss {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp: param_u16_bp(raw, ex1, 2)?,
            crowd_dr_per_ally_bp: param_bp(raw, ex4, 0)?,
            crowd_dmg_per_ally_bp: param_bp(raw, ex4, 1)?,
            soul_reinforce_bp: param_bp(raw, ex2, 0)?,
        }),
        skills,
    }))
}

fn build_3024013_skills(raw: &RawEnemy) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s1 = find_skill(raw, "302401301")?;
    let s2 = find_skill(raw, "302401302")?;
    let s5 = find_skill(raw, "302401305")?;
    let s11 = find_skill(raw, "302401311")?;
    let s12 = find_skill(raw, "302401312")?;
    let s13 = find_skill(raw, "302401313")?;
    let s14 = find_skill(raw, "302401314")?;
    let s15 = find_skill(raw, "302401315")?;
    let s09 = find_skill(raw, "302401316")?;
    let s16 = find_skill(raw, "302401317")?;
    let s10 = find_skill(raw, "302401319")?;
    Ok(vec![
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
            action: EnemySkillAction::BlastAttack {
                element: Element::Physical,
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                adjacent_sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s11.id.clone(),
            action: skill_action(Skill::ArgentiSummonStance {
                stance: 1,
                statue_id: "3021032",
            }),
        },
        EnemySkillPlan {
            id: s12.id.clone(),
            action: skill_action(Skill::ArgentiSummonStance {
                stance: 2,
                statue_id: "3021042",
            }),
        },
        EnemySkillPlan {
            id: s13.id.clone(),
            action: skill_action(Skill::ArgentiSummonStance {
                stance: 3,
                statue_id: "3021022",
            }),
        },
        EnemySkillPlan {
            id: s14.id.clone(),
            action: skill_action(Skill::ArgentiSpearSweep {
                multiplier_bp: param_bp(raw, s14, 0)?,
                sp_hit_milli: sp_milli(raw, s14)?,
            }),
        },
        EnemySkillPlan {
            id: s15.id.clone(),
            action: skill_action(Skill::ArgentiShieldReturn {
                multiplier_bp: param_bp(raw, s15, 0)?,
                sp_hit_milli: sp_milli(raw, s15)?,
            }),
        },
        EnemySkillPlan {
            id: s09.id.clone(),
            action: skill_action(Skill::ArgentiAwardCharge),
        },
        EnemySkillPlan {
            id: s10.id.clone(),
            action: skill_action(Skill::ArgentiUnstoppableFate {
                base_mult_bp: param_bp(raw, s10, 0)?,
                per_laurel_bp: param_bp(raw, s10, 1)?,
                sp_hit_milli: sp_milli(raw, s10)?,
            }),
        },
        EnemySkillPlan {
            id: s16.id.clone(),
            action: skill_action(Skill::ArgentiSoulReclaim {
                per_statue_dmg_bp: param_bp(raw, s16, 0)?,
            }),
        },
    ])
}

fn build_3025013(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "302501301")?; // 幽雅的 [3], sp=10
    let s2 = find_skill(raw, "302501302")?; // 庄严的 [4], sp=10
    let s3 = find_skill(raw, "302501303")?; // 在梦中的 [2, 2]
    let s4 = find_skill(raw, "302501304")?; // 变奏
    let s42 = find_skill(raw, "302501305")?; // 转音
    let s5 = find_skill(raw, "302501306")?; // 于梦中起舞 [2, 240], sp=15
    let s6 = find_skill(raw, "302501308")?; // 在雨中高歌 [3.5, 3, 0.5, 240], sp=15
    let s7 = find_skill(raw, "302501309")?; // 音域无垠 [0.09, 0.2]
    let s9 = find_skill(raw, "302501311")?; // 太初有道
    let s10 = find_skill(raw, "302501312")?; // 太初有为 [4], sp=20
    let ex1 = find_skill(raw, "302501316")?; // [0.5, 1, 1.5]
    let fail_t5 = u16::try_from(param_u32(raw, s5, 1)?)
        .map_err(|_| BattleError::InvalidInput("3025013 fail toughness overflow".into()))?;
    let fail_t6 = u16::try_from(param_u32(raw, s6, 3)?)
        .map_err(|_| BattleError::InvalidInput("3025013 fail toughness overflow".into()))?;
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
            action: EnemySkillAction::AllAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: skill_action(Skill::SundayAlienDream),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: skill_action(Skill::SundayCharge {
                recover_echoes: false,
            }),
        },
        EnemySkillPlan {
            id: s42.id.clone(),
            action: skill_action(Skill::SundayCharge {
                recover_echoes: true,
            }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: skill_action(Skill::SundayChorusAttack {
                aoe: false,
                boss_mult_bp: 0,
                echo_mult_bp: param_bp(raw, s5, 0)?,
                fail_toughness: fail_t5,
                sp_hit_milli: sp_milli(raw, s5)?,
            }),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: skill_action(Skill::SundayChorusAttack {
                aoe: true,
                boss_mult_bp: param_bp(raw, s6, 0)?,
                echo_mult_bp: param_bp(raw, s6, 1)?,
                fail_toughness: fail_t6,
                sp_hit_milli: sp_milli(raw, s6)?,
            }),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: skill_action(Skill::SundayInTheLight {
                shield_hp_bp: param_bp(raw, s7, 0)?,
                dmg_bonus_bp: param_bp(raw, s7, 1)?,
            }),
        },
        EnemySkillPlan {
            id: s9.id.clone(),
            action: skill_action(Skill::SundayWordCharge),
        },
        EnemySkillPlan {
            id: s10.id.clone(),
            action: skill_action(Skill::SundayWordUnleash {
                multiplier_bp: param_bp(raw, s10, 0)?,
                sp_hit_milli: sp_milli(raw, s10)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::Penacony(
            Ai::Sunday,
        ))),
        actions_per_turn: 1,
        summon_specs: vec![
            "3022011".into(),
            "3022011".into(),
            "3022011".into(),
            "3022011".into(),
        ],
        passive: EnemyPassiveKind::AsPenacony(Passive::SundayBoss {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp: param_u16_bp(raw, ex1, 2)?,
            stance_layers: 3,
        }),
        skills,
    }))
}

fn build_8034012(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "803401201")?; // 押以重注 [3.5], sp=10
    let s2 = find_skill(raw, "803401202")?; // 分散投资 [1.1, 5, 8], sp=5
    let s3 = find_skill(raw, "803401203")?; // 收益抽成 [2.5, 10]
    let s11 = find_skill(raw, "803401210")?; // 开牌下注
    let s12 = find_skill(raw, "803401211")?; // 全部押进
    let s13 = find_skill(raw, "803401212")?; // 孤注一掷 [3, 0.5, 0.2], sp=20
    let s14 = find_skill(raw, "803401213")?; // 逢赌必输 [1.5, 0.25, 0.2], sp=20
    let sp1 = find_skill(raw, "803401214")?; // [0.3, 0.95, 0.01, 49, 99, 1.1]
    let ex1 = find_skill(raw, "803401215")?; // [0.5, 1, 1.5]
    let ex3 = find_skill(raw, "803401217")?; // [0.5, 0.45]
    let sp3 = find_skill(raw, "803401220")?; // 跟注 [6]
    let sp4 = find_skill(raw, "803401221")?; // 盲注 [11]
    let p1_hits = u8::try_from(param_u32(raw, s2, 1)?)
        .map_err(|_| BattleError::InvalidInput("8034012 p1 hits overflow".into()))?;
    let p2_hits = u8::try_from(param_u32(raw, s2, 2)?)
        .map_err(|_| BattleError::InvalidInput("8034012 p2 hits overflow".into()))?;
    let p1_points = u16::try_from(param_u32(raw, sp1, 3)?)
        .map_err(|_| BattleError::InvalidInput("8034012 p1 points overflow".into()))?;
    let p2_points = u16::try_from(param_u32(raw, sp1, 4)?)
        .map_err(|_| BattleError::InvalidInput("8034012 p2 points overflow".into()))?;
    let p1_dice_pool = u8::try_from(param_u32(raw, sp3, 0)?)
        .map_err(|_| BattleError::InvalidInput("8034012 p1 dice overflow".into()))?;
    let p2_dice_pool = u8::try_from(param_u32(raw, sp4, 0)?)
        .map_err(|_| BattleError::InvalidInput("8034012 p2 dice overflow".into()))?;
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
            action: skill_action(Skill::AventurineBounce {
                multiplier_bp: param_bp(raw, s2, 0)?,
                p1_hits,
                p2_hits,
                sp_hit_milli: sp_milli(raw, s2)?,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: skill_action(Skill::AventurineCommission {
                multiplier_bp: param_bp(raw, s3, 0)?,
                energy_drain_milli: param_u32(raw, s3, 1)?.saturating_mul(1_000),
            }),
        },
        EnemySkillPlan {
            id: s11.id.clone(),
            action: skill_action(Skill::AventurineActivateDice { all: false }),
        },
        EnemySkillPlan {
            id: s12.id.clone(),
            action: skill_action(Skill::AventurineActivateDice { all: true }),
        },
        EnemySkillPlan {
            id: s13.id.clone(),
            action: skill_action(Skill::AventurineAllInAttack {
                aoe: false,
                multiplier_bp: param_bp(raw, s13, 0)?,
                imprison_chance_bp: param_bp(raw, s13, 1)?,
                imprison_delay_bp: param_u16_bp(raw, s13, 2)?,
                sp_hit_milli: sp_milli(raw, s13)?,
            }),
        },
        EnemySkillPlan {
            id: s14.id.clone(),
            action: skill_action(Skill::AventurineAllInAttack {
                aoe: true,
                multiplier_bp: param_bp(raw, s14, 0)?,
                imprison_chance_bp: param_bp(raw, s14, 1)?,
                imprison_delay_bp: param_u16_bp(raw, s14, 2)?,
                sp_hit_milli: sp_milli(raw, s14)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::Penacony(
            Ai::Aventurine,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "8032033".into(),
            "8032033".into(),
            "8032033".into(),
            "8032033".into(),
            "8032034".into(),
            "8032034".into(),
        ],
        passive: EnemyPassiveKind::AsPenacony(Passive::AventurineBoss {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp: param_u16_bp(raw, ex1, 2)?,
            points_dr_bp: param_bp(raw, ex3, 0)?,
            points_vuln_bp: param_bp(raw, sp1, 0)?,
            p1_points,
            p2_points,
            p1_dice_pool,
            p2_dice_pool,
        }),
        skills,
    }))
}
