//! Amphoreus minions: kit construction and AI selection.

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
    GoldenBloodPheasant,
    BlackTideAxe,
    BlackTideScholar,
    MirageChild,
    Scholar,
    Choir,
    Harpy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    GoldenBloodPheasantPeck {
        element: Element,
        main_multiplier_bp: u32,
        main_sp_hit_milli: u32,
        assist_multiplier_bp: u32,
        assist_sp_hit_milli: u32,
    },
    GoldenBloodPheasantResonance,
    SharedSplitAllAttack {
        element: Element,
        total_multiplier_bp: u32,
        sp_hit_milli: u32,
        reset_revenge: bool,
    },
    EnterStealth {
        vulnerability_bp: u32,
    },
    SingleAttackClearStealth {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    MirageChildBite {
        element: Element,
        base_multiplier_bp: u32,
        bonus_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    MirageChildCharge,
    StrongmanCharge {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        unstable_chance_bp: u32,
        unstable_turns: u32,
        shake_delay_bp: u16,
    },
    ScholarPreach {
        speed_ratio_bp: u32,
        damage_bonus_bp: u32,
    },
    ShooterVolley {
        element: Element,
        hit_multiplier_bp: u32,
        repeat_bonus_multiplier_bp: u32,
        shielded_shots: u8,
        sp_hit_milli: u32,
    },
    ChoirHymn {
        bonus_layers: u8,
    },
    HarpyFastAction,
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "4062010" => build_4062010(raw),
        "4062020" => build_4062020(raw),
        "4032010" => build_4032010(raw),
        "4032030" => build_4032030(raw),
        "4032040" => build_4032040(raw),
        "4032050" => build_4032050(raw),
        "4052010" => build_4052010(raw),
        "4052020" => build_4052020(raw),
        "4012010" => build_4012010(raw),
        "4012020" => build_4012020(raw),
        "4012030" => build_4012030(raw),
        "4012040" => build_4012040(raw),
        "4022010" => build_4022010(raw),
        _ => Ok(None),
    }
}

fn build_4062010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "406201001")?;
    let s2 = find_skill(raw, "406201002")?;
    let main_sp = sp_milli(raw, s1)?;
    let assist_sp = scaled_u32(f64::from(main_sp) * 0.4, "assistSpHit", &raw.id)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Minions(
                Skill::GoldenBloodPheasantPeck {
                    element: Element::Imaginary,
                    main_multiplier_bp: param_bp(raw, s1, 0)?,
                    main_sp_hit_milli: main_sp,
                    assist_multiplier_bp: param_bp(raw, s1, 1)?,
                    assist_sp_hit_milli: assist_sp,
                },
            )),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Minions(
                Skill::GoldenBloodPheasantResonance,
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::Minions(
            Ai::GoldenBloodPheasant,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::GoldenBloodResonance,
        skills,
    }))
}

fn build_4062020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "406202001")?;
    let p1 = find_skill(raw, "406202002")?;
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
        passive: EnemyPassiveKind::GoldenBloodHound {
            dot_ratio_bp: param_bp(raw, p1, 0)?,
        },
        skills,
    }))
}

fn build_4032010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "403201001")?; // 破灭的锋芒 params=[3.5, 2.4], spHit=10
    let sp = find_skill(raw, "403201002")?; // 末路既定 params=[0.5, 0.2, 0, 0.5]
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(
            super::elites_a::Skill::SplitBlastWithCorrosion {
                element: Element::Physical,
                hit_ratios_bp: [2_000, 2_000, 2_000, 4_000],
                main_multiplier_bp: param_bp(raw, s1, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s1, 1)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            },
        )),
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::BlackTideCorrosion {
            transfer_ratio_bp: param_bp(raw, sp, 0)?,
            heal_per_target_bp: param_bp(raw, sp, 1)?,
            strongth_damage_bonus_bp: param_bp(raw, sp, 3)?,
        },
        skills,
    }))
}

fn build_4032030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "403203001")?; // 怒潮炽斧 params=[3], spHit=10
    let s2 = find_skill(raw, "403203002")?; // 仇心忿火 params=[14], spHit=10
    let _sp = find_skill(raw, "403203003")?; // 仇隙 params=[]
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
            action: EnemySkillAction::Amphoreus(super::Skill::Minions(
                Skill::SharedSplitAllAttack {
                    element: Element::Fire,
                    total_multiplier_bp: param_bp(raw, s2, 0)?,
                    sp_hit_milli: sp_milli(raw, s2)?,
                    reset_revenge: true,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::Minions(
            Ai::BlackTideAxe,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::BlackTideRevenge,
        skills,
    }))
}

fn build_4032040(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "403204001")?; // 潜伏 params=[]
    let s2 = find_skill(raw, "403204002")?; // 破灭的理性 params=[2.5], spHit=10
    let s3 = find_skill(raw, "403204003")?; // 阴谋的躁动 params=[4.5], spHit=10
    let sp = find_skill(raw, "403204004")?; // 破绽 params=[0.5, 0.5]
    let break_delay_bp = param_u16_bp(raw, sp, 0)?;
    let vulnerability_bp = param_bp(raw, sp, 1)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Minions(Skill::EnterStealth {
                vulnerability_bp,
            })),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Minions(
                Skill::SingleAttackClearStealth {
                    element: Element::Physical,
                    multiplier_bp: param_bp(raw, s3, 0)?,
                    sp_hit_milli: sp_milli(raw, s3)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::Minions(
            Ai::BlackTideScholar,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::BlackTideStealth {
            break_delay_bp,
            vulnerability_bp,
        },
        skills,
    }))
}

fn build_4032050(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "403205001")?; // 恶潮飞矢 params=[2.5], spHit=10
    let sp = find_skill(raw, "403205002")?; // 末路既定 params=[0.5, 0.2, 0, 0.5]
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(
            super::elites_a::Skill::AllAttackWithCorrosion {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            },
        )),
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::BlackTideCorrosion {
            transfer_ratio_bp: param_bp(raw, sp, 0)?,
            heal_per_target_bp: param_bp(raw, sp, 1)?,
            strongth_damage_bonus_bp: param_bp(raw, sp, 3)?,
        },
        skills,
    }))
}

fn build_4052010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "405201001")?; // 海的裙摆飘荡 params=[1.8, 0.7], spHit=10
    let s2 = find_skill(raw, "405201002")?; // 冥河的孤独难耐 params=[0.15, 30]
    let p1 = find_skill(raw, "405201003")?; // 请泊舟暂歇 params=[5]
    let stance_raw = s2.params.get(1).copied().ok_or_else(|| {
        BattleError::InvalidInput(format!("enemy {} skill {} missing param[1]", raw.id, s2.id))
    })?;
    let toughness = u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id)))?;
    let hit_threshold = u8::try_from(param_turns(raw, p1, 0)?).unwrap_or(5);
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::AllAttack {
            element: Element::Ice,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            on_hit: None,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::WaveBerthAndDeathrattleAll {
            hit_threshold,
            element: Element::Ice,
            caster_max_hp_ratio_bp: param_bp(raw, s2, 0)?,
            toughness,
        },
        skills,
    }))
}

fn build_4052020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "405202001")?; // 反刍腐烂的梦 params=[2, 2], spHit=10
    let _s2 = find_skill(raw, "405202002")?; // 向蜃楼冲锋 params=[1]
    let p1 = find_skill(raw, "405202003")?; // 泡沫的宿命如此 params=[0.2, 30]
    let p2 = find_skill(raw, "405202004")?; // 请泊舟暂歇 params=[4]
    let stance_raw = p1.params.get(1).copied().ok_or_else(|| {
        BattleError::InvalidInput(format!("enemy {} skill {} missing param[1]", raw.id, p1.id))
    })?;
    let toughness = u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id)))?;
    let hit_threshold = u8::try_from(param_turns(raw, p2, 0)?).unwrap_or(4);
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Minions(Skill::MirageChildBite {
                element: Element::Quantum,
                base_multiplier_bp: param_bp(raw, s1, 0)?,
                bonus_multiplier_bp: param_bp(raw, s1, 1)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            })),
        },
        EnemySkillPlan {
            id: _s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Minions(Skill::MirageChildCharge)),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::Minions(
            Ai::MirageChild,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::WaveBerthAndDeathrattleAdjacent {
            hit_threshold,
            element: Element::Quantum,
            caster_max_hp_ratio_bp: param_bp(raw, p1, 0)?,
            toughness,
        },
        skills,
    }))
}

fn build_4012010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "401201001")?; // 第三轨道的冲撞 params=[3, 0.4, 1, 0.4], spHit=15
    let sp = find_skill(raw, "401201002")?; // 城邦守护者 params=[3, 0.3, 0.1, 0.1, 0.06, 0.3]
    let max_layers = u8::try_from(param_turns(raw, sp, 0)?).unwrap_or(3);
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::Amphoreus(super::Skill::Minions(Skill::StrongmanCharge {
            element: Element::Physical,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            unstable_chance_bp: param_bp(raw, s1, 1)?,
            unstable_turns: param_turns(raw, s1, 2)?,
            shake_delay_bp: param_u16_bp(raw, s1, 3)?,
        })),
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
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

fn build_4012020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "401202001")?; // 「斗争即正义」 params=[0.3, 0.3]
    let s2 = find_skill(raw, "401202002")?; // 「战是万物父」 params=[3], spHit=15
    let sp2 = find_skill(raw, "401202003")?; // 「永恒的活火」 params=[0.3, 0.3, 2]
    let sp = find_skill(raw, "401202004")?; // 城邦守护者 params=[3, 0.3, 0.1, 0.1, 0.06, 0.3]
    let max_layers = u8::try_from(param_turns(raw, sp, 0)?).unwrap_or(3);
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Minions(Skill::ScholarPreach {
                speed_ratio_bp: param_bp(raw, s1, 0)?,
                damage_bonus_bp: param_bp(raw, s1, 1)?,
            })),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::Minions(
            Ai::Scholar,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::WarArmor {
            max_layers,
            dr_bp: param_bp(raw, sp, 2)?,
            break_damage_max_hp_bp: param_bp(raw, sp, 5)?,
            break_delay_bp: param_u16_bp(raw, sp, 1)?,
            break_energy_ratio_bp: param_bp(raw, sp, 4)?,
            post_break_damage_max_hp_bp: param_bp(raw, sp, 3)?,
            scholar_death_buff: Some((
                param_bp(raw, sp2, 0)?,
                param_bp(raw, sp2, 1)?,
                param_turns(raw, sp2, 2)?,
            )),
            choir_halo_bonus_layers: 0,
        },
        skills,
    }))
}

fn build_4012030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "401203001")?; // 送出哀泣的飞矢 params=[1, 5, 2], spHit=8
    let sp = find_skill(raw, "401203002")?; // 城邦守护者 params=[3, 0.3, 0.1, 0.1, 0.06, 0.3]
    let max_layers = u8::try_from(param_turns(raw, sp, 0)?).unwrap_or(3);
    let shielded_shots = u8::try_from(param_turns(raw, s1, 1)?).unwrap_or(5);
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::Amphoreus(super::Skill::Minions(Skill::ShooterVolley {
            element: Element::Thunder,
            hit_multiplier_bp: param_bp(raw, s1, 0)?,
            repeat_bonus_multiplier_bp: param_bp(raw, s1, 2)?,
            shielded_shots,
            sp_hit_milli: sp_milli(raw, s1)?,
        })),
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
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

fn build_4012040(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s3 = find_skill(raw, "401204001")?; // 礼赞尼卡多利 params=[0.05, 2, 2]
    let s2 = find_skill(raw, "401204002")?; // 投进柔软的火焰 params=[3, 2], spHit=10
    let sp = find_skill(raw, "401204003")?; // 城邦守护者 params=[2, 0.3, 0.1, 0.1, 0.06, 0.3]
    let max_layers = u8::try_from(param_turns(raw, sp, 0)?).unwrap_or(2);
    let bonus_layers = u8::try_from(param_turns(raw, s3, 1)?).unwrap_or(2);
    let s2_sp = sp_milli(raw, s2)?;
    let skills = vec![
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Minions(Skill::ChoirHymn {
                bonus_layers,
            })),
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
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::Minions(Ai::Choir))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::WarArmor {
            max_layers,
            dr_bp: param_bp(raw, sp, 2)?,
            break_damage_max_hp_bp: param_bp(raw, sp, 5)?,
            break_delay_bp: param_u16_bp(raw, sp, 1)?,
            break_energy_ratio_bp: param_bp(raw, sp, 4)?,
            post_break_damage_max_hp_bp: param_bp(raw, sp, 3)?,
            scholar_death_buff: None,
            choir_halo_bonus_layers: bonus_layers,
        },
        skills,
    }))
}

fn build_4022010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "402201001")?; // 划破夜空 params=[2], spHit=5
    let s2 = find_skill(raw, "402201002")?; // 如流星闪耀 params=[]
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
            action: EnemySkillAction::Amphoreus(super::Skill::Minions(Skill::HarpyFastAction)),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::Minions(Ai::Harpy))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::HarpySwiftMonitor,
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
        Ai::GoldenBloodPheasant => select_golden_blood_pheasant(state, ctx, rng),
        Ai::BlackTideAxe => select_black_tide_axe(state, ctx, rng),
        Ai::BlackTideScholar => select_black_tide_scholar(state, ctx, rng),
        Ai::MirageChild => select_mirage_child(state, ctx, rng),
        Ai::Scholar => select_scholar(state, ctx, rng),
        Ai::Choir => select_choir(state, ctx, rng),
        Ai::Harpy => select_harpy(state, ctx, rng),
    }
}

fn select_golden_blood_pheasant(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.enhanced_state {
        Some(0) // Skill01 罪血啄食
    } else {
        Some(1) // Skill02 罪血共鸣
    }
}

fn select_black_tide_axe(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        2 => {
            state.ai_flag = 1;
            Some(1) // Skill02 仇心忿火
        }
        _ => Some(0), // Skill01 怒潮炽斧
    }
}

fn select_black_tide_scholar(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        2 => {
            state.ai_flag = 1;
            if state.stealth {
                Some(2) // Skill03 阴谋的躁动
            } else {
                Some(1) // Skill02 破灭的理性
            }
        }
        _ => {
            let stealth_limit = ctx.living_dark_team_count / 2;
            if stealth_limit > ctx.living_dark_team_stealth_count {
                state.ai_flag = 2;
                Some(0) // Skill01 潜伏
            } else {
                Some(1) // Skill02 破灭的理性
            }
        }
    }
}

fn select_mirage_child(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if !ctx.any_mirage_command_active
        && !ctx.any_mirage_command_cd
        && state.command_mark_cd == 0
        && ctx.living_mirage_children >= 2
    {
        Some(1) // Skill02 向蜃楼冲锋
    } else {
        Some(0) // Skill01 反刍腐烂的梦
    }
}

fn select_scholar(
    _state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if ctx.has_scholar_preach_target {
        Some(0) // Skill01 「斗争即正义」
    } else {
        Some(1) // Skill02 「战是万物父」
    }
}

fn select_choir(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if !state.war_armor_halo_active && state.war_armor_halo_bonus == 0 && ctx.living_teammates >= 1
    {
        Some(0) // Skill03 礼赞尼卡多利
    } else {
        Some(1) // Skill02 投进柔软的火焰
    }
}

fn select_harpy(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.harpy_skill_used && ctx.has_harpy_fast_action_target {
        Some(1) // Skill02 如流星闪耀
    } else {
        Some(0) // Skill01 划破夜空
    }
}
