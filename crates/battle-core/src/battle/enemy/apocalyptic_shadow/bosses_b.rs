//! Apocalyptic Shadow bosses (Immortal, Hoolay, Feixiao, Instigator): kit and AI.

mod resolve;
mod select;

pub(super) use select::select_skill;

use crate::{BattleError, fixture::Element};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
    catalog::{RawEnemy, ratio_to_bp, scaled_u32},
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u32, sp_milli},
    luofu,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Immortal,
    Hoolay,
    Feixiao,
    Instigator,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    ImmortalRejuvenate {
        heal_boss_max_hp_bp: u32,
    },
    HoolaySoloDuel {
        element: Element,
        multiplier_bp: u32,
    },
    FeixiaoSingleStrike {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        weaken_chance_bp: u32,
        weaken_bp: u32,
        weaken_turns: u32,
    },
    FeixiaoEnhanceResonate {
        delay_ratio_bp: u32,
    },
    FeixiaoChargeAllParts {
        delay_ratio_bp: u32,
    },
    FeixiaoTempestUltimate {
        element: Element,
        base_multiplier_bp: u32,
        per_part_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    FeixiaoWolfCurse {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    InstigatorSingleDelayTrigger {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        delay_bp: u16,
        trigger_destruction: bool,
    },
    InstigatorFormShiftAoe {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        next_form: u8,
    },
    InstigatorSummonLotuses {
        phase2: bool,
    },
    InstigatorPhase2AllDelayTrigger {
        element: Element,
        multiplier_bp: u32,
        delay_bp: u16,
    },
    InstigatorLockAllies,
    InstigatorCalamityUltimate {
        element: Element,
        low_mult_bp: u32,
        high_mult_bp: u32,
        sp_hit_milli: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "2024016" => build_2024016(raw),
        "2034014" => build_2034014(raw),
        "2035012" => build_2035012(raw),
        "8015022" => build_8015022(raw),
        _ => Ok(None),
    }
}

fn build_2024016(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s5 = find_skill(raw, "202401605")?; // params=[3.5], spHit=20
    let s6 = find_skill(raw, "202401606")?; // params=[2.8], spHit=15
    let s7 = find_skill(raw, "202401607")?; // params=[2, 1]
    let s8 = find_skill(raw, "202401608")?; // params=[4, 0.2, 3], spHit=20
    let s9 = find_skill(raw, "202401609")?; // params=[0.015]
    let sp1 = find_skill(raw, "202401610")?; // params=[..., 60, 0.008, 480, 0.08, 0.5]
    let sp2 = find_skill(raw, "202401611")?; // params=[0.45]
    let sp3 = find_skill(raw, "202401612")?; // params=[0.7, 0.06, 0.05]
    let sp4 = find_skill(raw, "202401613")?; // params=[0.1]
    let ex1 = find_skill(raw, "202401614")?; // params=[0.5, 1, 1.5]
    let steadfast_break_delay_bp = u16::try_from(param_bp(raw, ex1, 2)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2024016 break delay overflow".into()))?;
    let minion_death_toughness_dmg = u16::try_from(param_u32(raw, sp1, 8)?).map_err(|_| {
        BattleError::InvalidInput("enemy 2024016 minion toughness dmg overflow".into())
    })?;
    let lieutenant_death_toughness_dmg = u16::try_from(param_u32(raw, sp1, 10)?).map_err(|_| {
        BattleError::InvalidInput("enemy 2024016 lieutenant toughness dmg overflow".into())
    })?;
    let aura_advance_bp = u16::try_from(param_bp(raw, sp3, 1)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2024016 aura advance overflow".into()))?;
    let ultra_charge_max = u8::try_from(param_u32(raw, s8, 2)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2024016 ultra charge max overflow".into()))?;
    let skills = vec![
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s6, 0)?,
                sp_hit_milli: sp_milli(raw, s6)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: luofu::bosses::boss_action(luofu::bosses::Skill::XuanluDefenseLock {
                def_bonus_bp: param_bp(raw, s7, 0)?,
                turns: param_u32(raw, s7, 1)?,
            }),
        },
        EnemySkillPlan {
            id: s8.id.clone(),
            action: luofu::bosses::boss_action(luofu::bosses::Skill::XuanluFlamboyantGore {
                base_multiplier_bp: param_bp(raw, s8, 0)?,
                per_minion_bonus_bp: param_bp(raw, s8, 1)?,
                sp_hit_milli: sp_milli(raw, s8)?,
            }),
        },
        EnemySkillPlan {
            id: s9.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::ImmortalRejuvenate {
                    heal_boss_max_hp_bp: param_bp(raw, s9, 0)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::BossesB(
            Ai::Immortal,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "2022010".into(),
            "2022060".into(),
            "2022070".into(),
            "2022080".into(),
            "2022090".into(),
            "2022100".into(),
            "2023010".into(),
            "2023030".into(),
        ],
        passive: EnemyPassiveKind::AsImmortalDeer {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            steadfast_broken_vuln_bp: param_bp(raw, ex1, 1)?,
            steadfast_break_delay_bp,
            stance_layers: 3,
            p2_lieutenant_dr_bp: param_bp(raw, sp2, 0)?,
            minion_death_toughness_dmg,
            minion_death_hp_bp: param_bp(raw, sp1, 9)?,
            lieutenant_death_toughness_dmg,
            lieutenant_death_hp_bp: param_bp(raw, sp1, 11)?,
            nourish_dmg_bp: param_bp(raw, sp4, 0)?,
            aura_outrage_dr_bp: param_bp(raw, sp3, 0)?,
            aura_advance_bp,
            aura_heal_bp: param_bp(raw, sp3, 2)?,
            ultra_charge_max,
        },
        skills,
    }))
}

fn build_2034014(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "203401401")?; // params=[3.2], spHit=10
    let s2 = find_skill(raw, "203401402")?; // params=[2.4, 1.6], spHit=10
    let s3 = find_skill(raw, "203401404")?; // params=[2.6], spHit=10
    let s4 = find_skill(raw, "203401403")?; // params=[0.2, 0.3, 2.2, 30], spHit=10
    let s5 = find_skill(raw, "203401405")?; // params=[6, 2], spHit=15
    let s8 = find_skill(raw, "203401409")?; // params=[2, 0.15, 5, 5, 0.05, 0.05]
    let sp1 = find_skill(raw, "203401406")?; // params=[4, 4, 5, 4]
    let sp2 = find_skill(raw, "203401407")?; // params=[4, 4, 3, 0.06, 2, 0.6]
    let sp3 = find_skill(raw, "203401408")?; // params=[0, 1.15, 1.33, 90, 0.03]
    let ex1 = find_skill(raw, "203401410")?; // params=[0.5, 1, 1.5]
    let steadfast_break_delay_bp = u16::try_from(param_bp(raw, ex1, 2)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2034014 break delay overflow".into()))?;
    let p1_bloodthirst_threshold = u8::try_from(param_u32(raw, sp1, 0)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2034014 p1 bloodthirst overflow".into()))?;
    let p2_bloodthirst_threshold = u8::try_from(param_u32(raw, sp1, 2)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2034014 p2 bloodthirst overflow".into()))?;
    let max_fury = u8::try_from(param_u32(raw, sp2, 0)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2034014 max fury overflow".into()))?;
    let wolf_death_toughness_dmg = u16::try_from(param_u32(raw, sp3, 3)?).map_err(|_| {
        BattleError::InvalidInput("enemy 2034014 wolf toughness dmg overflow".into())
    })?;
    let duel_toughness_per_surge = u16::try_from(param_u32(raw, s8, 2)?)
        .map_err(|_| BattleError::InvalidInput("enemy 2034014 duel toughness overflow".into()))?;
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
                adjacent_sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: luofu::bosses::boss_action(luofu::bosses::Skill::HoolayDevastation {
                ally_delay_bp: param_bp(raw, s4, 0)?,
                enemy_delay_bp: param_bp(raw, s4, 1)?,
                ally_multiplier_bp: param_bp(raw, s4, 2)?,
                enemy_multiplier_bp: param_bp(raw, s4, 3)?,
            }),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s8.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::HoolaySoloDuel {
                    element: Element::Thunder,
                    multiplier_bp: param_bp(raw, s8, 0)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::BossesB(
            Ai::Hoolay,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "2032010".into(),
            "2032020".into(),
            "2032010".into(),
            "2032020".into(),
        ],
        passive: EnemyPassiveKind::AsHoolayAlpha {
            steadfast_dr_bp: param_bp(raw, ex1, 0)?,
            steadfast_broken_vuln_bp: param_bp(raw, ex1, 1)?,
            steadfast_break_delay_bp,
            p1_bloodthirst_threshold,
            p2_bloodthirst_threshold,
            max_fury,
            rage_dr_bp: param_bp(raw, sp2, 5)?,
            wolf_death_toughness_dmg,
            wolf_death_hp_bp: param_bp(raw, sp3, 4)?,
            duel_damage_bonus_bp: param_bp(raw, s8, 1)?,
            duel_toughness_per_surge,
            duel_heal_bp_per_surge: param_bp(raw, s8, 4)?,
            fervor_dmg_bp_per_surge: param_bp(raw, s8, 4)?,
            fervor_be_bp_per_surge: param_bp(raw, s8, 5)?,
        },
        skills,
    }))
}

fn build_2035012(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    // 2035012 业火焚心的影将军 (Monster_W2_Feixiao_00_IF): 2-phase AS Boss with 3 shared-HP parts (2032042/2032052/2032062).
    let s1 = find_skill(raw, "203501201")?; // 枪刃•剑牙 params=[3], spHit=10
    let s2 = find_skill(raw, "203501202")?; // 巨钺•铁爪 params=[4, 0.2, 1, 2], spHit=10
    let s3 = find_skill(raw, "203501203")?; // 束身天除 delay=0.5
    let s7 = find_skill(raw, "203501204")?; // 风胄雷鞮 delay=2
    let s8 = find_skill(raw, "203501205")?; // 席卷乾圜，气吞坤矩 params=[3.5, 1.5, 1], spHit=20
    let s9 = find_skill(raw, "203501206")?; // 蚀心厉咒 params=[3], spHit=10
    let p1 = find_skill(raw, "203501207")?; // 心念合一 params=[120, 0.1]
    let p2 = find_skill(raw, "203501208")?; // StanceBreak_Action params=[0, 0, 0, 1.3, 1, 0.35]
    let ex1 = find_skill(raw, "203501211")?; // 坚防守备 params=[0.5, 1]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::FeixiaoSingleStrike {
                    element: Element::Wind,
                    multiplier_bp: param_bp(raw, s1, 0)?,
                    sp_hit_milli: sp_milli(raw, s1)?,
                    weaken_chance_bp: 0,
                    weaken_bp: 0,
                    weaken_turns: 0,
                },
            )),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::FeixiaoSingleStrike {
                    element: Element::Wind,
                    multiplier_bp: param_bp(raw, s2, 0)?,
                    sp_hit_milli: sp_milli(raw, s2)?,
                    weaken_chance_bp: param_bp(raw, s2, 2)?,
                    weaken_bp: param_bp(raw, s2, 1)?,
                    weaken_turns: param_turns(raw, s2, 3)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::FeixiaoEnhanceResonate {
                    delay_ratio_bp: ratio_to_bp(
                        s3.delay_ratio.unwrap_or(0.5),
                        "delayRatio",
                        &raw.id,
                    )?,
                },
            )),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::FeixiaoChargeAllParts {
                    delay_ratio_bp: ratio_to_bp(
                        s7.delay_ratio.unwrap_or(2.0),
                        "delayRatio",
                        &raw.id,
                    )?,
                },
            )),
        },
        EnemySkillPlan {
            id: s8.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::FeixiaoTempestUltimate {
                    element: Element::Wind,
                    base_multiplier_bp: param_bp(raw, s8, 0)?,
                    per_part_multiplier_bp: param_bp(raw, s8, 1)?,
                    sp_hit_milli: sp_milli(raw, s8)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s9.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::FeixiaoWolfCurse {
                    element: Element::Wind,
                    multiplier_bp: param_bp(raw, s9, 0)?,
                    sp_hit_milli: sp_milli(raw, s9)?,
                },
            )),
        },
    ];
    let part_break_toughness = u16::try_from(scaled_u32(
        p1.params.first().copied().unwrap_or(120.0) / 3.0,
        "partBreakToughness",
        &raw.id,
    )?)
    .map_err(|_| BattleError::InvalidInput("enemy 2035012 toughness overflow".into()))?;
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::BossesB(
            Ai::Feixiao,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["2032042".into(), "2032052".into(), "2032062".into()],
        passive: EnemyPassiveKind::AsFeixiaoShadowGeneral {
            unbroken_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp: param_bp(raw, p2, 5)?,
            part_break_toughness,
            resonance_break_advance_bp: param_bp(raw, p1, 1)?,
            break_heal_bp: 4_000,
        },
        skills,
    }))
}

fn build_8015022_p1_skills(raw: &RawEnemy) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s1 = find_skill(raw, "801502201")?;
    let s2 = find_skill(raw, "801502202")?;
    let s3 = find_skill(raw, "801502203")?;
    let s4 = find_skill(raw, "801502204")?;
    let s5 = find_skill(raw, "801502205")?;
    let s6 = find_skill(raw, "801502206")?;
    let s7 = find_skill(raw, "801502207")?;
    let s8 = find_skill(raw, "801502208")?;
    Ok(vec![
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
            action: EnemySkillAction::AllAttack {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::InstigatorSingleDelayTrigger {
                    element: Element::Wind,
                    multiplier_bp: param_bp(raw, s3, 0)?,
                    sp_hit_milli: 0,
                    delay_bp: u16::try_from(param_bp(raw, s3, 1)?).unwrap_or(1_000),
                    trigger_destruction: false,
                },
            )),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::InstigatorSingleDelayTrigger {
                    element: Element::Thunder,
                    multiplier_bp: param_bp(raw, s4, 0)?,
                    sp_hit_milli: sp_milli(raw, s4)?,
                    delay_bp: u16::try_from(param_bp(raw, s4, 1)?).unwrap_or(1_000),
                    trigger_destruction: true,
                },
            )),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::InstigatorFormShiftAoe {
                    element: Element::Wind,
                    multiplier_bp: param_bp(raw, s6, 0)?,
                    sp_hit_milli: sp_milli(raw, s6)?,
                    next_form: 1,
                },
            )),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::InstigatorFormShiftAoe {
                    element: Element::Thunder,
                    multiplier_bp: param_bp(raw, s7, 0)?,
                    sp_hit_milli: sp_milli(raw, s7)?,
                    next_form: 2,
                },
            )),
        },
        EnemySkillPlan {
            id: s8.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::InstigatorSummonLotuses { phase2: false },
            )),
        },
    ])
}

fn build_8015022_p2_skills(raw: &RawEnemy) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s9 = find_skill(raw, "801502209")?;
    let s10 = find_skill(raw, "801502210")?;
    let s11 = find_skill(raw, "801502211")?;
    let s12 = find_skill(raw, "801502212")?;
    let s13 = find_skill(raw, "801502213")?;
    let s14 = find_skill(raw, "801502214")?;
    Ok(vec![
        EnemySkillPlan {
            id: s9.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Imaginary,
                main_multiplier_bp: param_bp(raw, s9, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s9, 1)?,
                sp_hit_milli: sp_milli(raw, s9)?,
                adjacent_sp_hit_milli: sp_milli(raw, s9)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s10.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s10, 0)?,
                sp_hit_milli: sp_milli(raw, s10)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s11.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::InstigatorSummonLotuses { phase2: true },
            )),
        },
        EnemySkillPlan {
            id: s12.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::InstigatorPhase2AllDelayTrigger {
                    element: Element::Imaginary,
                    multiplier_bp: param_bp(raw, s12, 0)?,
                    delay_bp: u16::try_from(param_bp(raw, s12, 1)?).unwrap_or(1_000),
                },
            )),
        },
        EnemySkillPlan {
            id: s13.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::InstigatorLockAllies,
            )),
        },
        EnemySkillPlan {
            id: s14.id.clone(),
            action: EnemySkillAction::ApocalypticShadow(super::Skill::BossesB(
                Skill::InstigatorCalamityUltimate {
                    element: Element::Imaginary,
                    low_mult_bp: param_bp(raw, s14, 0)?,
                    high_mult_bp: param_bp(raw, s14, 2)?,
                    sp_hit_milli: sp_milli(raw, s14)?,
                },
            )),
        },
    ])
}

fn build_8015022(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let p2 = find_skill(raw, "801502216")?;
    let p3 = find_skill(raw, "801502217")?;
    let ex1 = find_skill(raw, "801502218")?;
    let ex5 = find_skill(raw, "801502222")?;
    let mut skills = build_8015022_p1_skills(raw)?;
    skills.extend(build_8015022_p2_skills(raw)?);
    let max_lotus_dr_count = u8::try_from(param_turns(raw, ex5, 2)?).unwrap_or(4);
    let abundance_max_stacks = u8::try_from(param_turns(raw, p3, 1)?).unwrap_or(8);
    let destruction_max_stacks = u8::try_from(param_turns(raw, p2, 1)?).unwrap_or(8);
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::ApocalypticShadow(super::Ai::BossesB(
            Ai::Instigator,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "8012204".into(),
            "8012204".into(),
            "8012214".into(),
            "8012214".into(),
            "8012205".into(),
            "8012205".into(),
        ],
        passive: EnemyPassiveKind::AsInstigatorPhantylia {
            unbroken_dr_bp: param_bp(raw, ex1, 0)?,
            broken_vuln_bp: param_bp(raw, ex1, 1)?,
            break_delay_bp: 5_000,
            lotus_dr_per_unit_bp: param_bp(raw, ex5, 3)?,
            max_lotus_dr_count,
            break_heal_bp: 4_000,
            abundance_max_stacks,
            destruction_max_stacks,
        },
        skills,
    }))
}
