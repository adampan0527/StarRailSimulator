//! Amphoreus elites (Black Tide & Tempest): kit construction and AI selection.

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
    BlackTideDevourer,
    BlackTideClaymore,
    BlackSunGriffin,
    HurricaneMother,
    LadyOfCrashingWaves,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    SingleAttackWithCorrosion {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    BounceAttackWithCorrosion {
        element: Element,
        hit_multiplier_bp: u32,
        total_hits: u8,
        sp_hit_milli: u32,
    },
    DevourerAbsorbCorrosion {
        charge_max: u8,
    },
    DevourerCharge,
    DevourerSurge {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hp_loss_ratio_bp: u32,
    },
    DevourerSelfDefDown {
        def_down_bp: u32,
        turns: u32,
    },
    SplitBlastWithCorrosion {
        element: Element,
        hit_ratios_bp: [u16; 4],
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ClaymoreDeadLock {
        hp_ratio_bp: u32,
        dr_bp: u32,
        self_speed_bp: u32,
        target_speed_bp: u32,
        powerup_bp: u32,
        win_bonus_bp: u32,
    },
    ClaymoreDuelStrike {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ClaymoreFinisher {
        element: Element,
        multiplier_bp: u32,
        hit_splits_bp: &'static [u16],
        sp_hit_milli: u32,
    },
    AllAttackWithCorrosion {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    GriffinSummonShadows {
        count: u8,
        hp_ratio_bp: u32,
        atk_ratio_bp: u32,
        death_hp_loss_bp: u32,
    },
    GriffinEclipseCharge,
    GriffinHeatDeath {
        element: Element,
        multiplier_bp: u32,
        hit_splits_bp: &'static [u16],
        sp_hit_milli: u32,
        rally_detonate_ratio_bp: u32,
    },
    UnicornGestation {
        summon_count: u8,
        dr_bp: u32,
    },
    UnicornParturition {
        summon_per_cast: u8,
        weak_hp_ratio_bp: u32,
        weak_def_down_bp: u32,
        weak_delay_bp: u32,
        self_hp_loss_bp: u32,
    },
    MantaDefResDownAll {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        chance_bp: u32,
        def_down_bp: u32,
        all_res_down_bp: u32,
        turns: u32,
    },
    MantaSeaGift {
        threshold_reduction: u8,
        transfer_ratio_bp: u32,
        virus_turns: u32,
        virus_trigger_ratio_bp: u32,
    },
    MantaWaveEmbrace {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        transfer_ratio_bp: u32,
        virus_turns: u32,
        virus_trigger_ratio_bp: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "4033010" => build_4033010(raw),
        "4033020" => build_4033020(raw),
        "4033030" => build_4033030(raw),
        "4053020" => build_4053020(raw),
        "4053010" => build_4053010(raw),
        _ => Ok(None),
    }
}

fn build_4033010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "403301001")?; // 凋敝岩流 params=[3], spHit=10
    let s2 = find_skill(raw, "403301002")?; // 腐败骤陨 params=[2.4, 4], spHit=10
    let s3 = find_skill(raw, "403301003")?; // 吞浊纳污 params=[]
    let s4 = find_skill(raw, "403301004")?; // 堕化 params=[]
    let s5 = find_skill(raw, "403301005")?; // 浑流奔涌 params=[4.5, 0.2], spHit=15
    let sp = find_skill(raw, "403301006")?; // 浊染 params=[3, 0.5, 0.2, 0, 0.5]
    let s6 = find_skill(raw, "403301007")?; // 吞浊纳污(fail) params=[0.3, 1]
    let charge_max = u8::try_from(param_turns(raw, sp, 0)?).unwrap_or(3);
    let extra_bounces = u8::try_from(param_turns(raw, s2, 1)?).unwrap_or(4);
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(
                Skill::SingleAttackWithCorrosion {
                    element: Element::Physical,
                    multiplier_bp: param_bp(raw, s1, 0)?,
                    sp_hit_milli: sp_milli(raw, s1)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(
                Skill::BounceAttackWithCorrosion {
                    element: Element::Physical,
                    hit_multiplier_bp: param_bp(raw, s2, 0)?,
                    total_hits: extra_bounces.saturating_add(1),
                    sp_hit_milli: sp_milli(raw, s2)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(
                Skill::DevourerAbsorbCorrosion { charge_max },
            )),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::DevourerCharge)),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::DevourerSurge {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
                hp_loss_ratio_bp: param_bp(raw, s5, 1)?,
            })),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(
                Skill::DevourerSelfDefDown {
                    def_down_bp: param_bp(raw, s6, 0)?,
                    turns: param_turns(raw, s6, 1)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::ElitesA(
            Ai::BlackTideDevourer,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::BlackTideCorrosion {
            transfer_ratio_bp: param_bp(raw, sp, 1)?,
            heal_per_target_bp: param_bp(raw, sp, 2)?,
            strongth_damage_bonus_bp: param_bp(raw, sp, 4)?,
        },
        skills,
    }))
}

fn build_4033020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    const CLAYMORE_S4_SPLITS: [u16; 3] = [2_500, 2_500, 5_000];
    let s1 = find_skill(raw, "403302001")?; // 慑敌怖军 params=[3.5, 3], spHit=10
    let s2 = find_skill(raw, "403302002")?; // 死斗绝命 params=[0.3, 0.5, 0.5, 0.5, 0.2, 0.2]
    let s3 = find_skill(raw, "403302003")?; // 力拔云石 params=[4], spHit=10
    let s4 = find_skill(raw, "403302004")?; // 破心灭道 params=[5], spHit=10
    let sp = find_skill(raw, "403302005")?; // 末路既定 params=[0.5, 0.2, 0, 0.5]
    let s1_sp = sp_milli(raw, s1)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(
                Skill::SplitBlastWithCorrosion {
                    element: Element::Physical,
                    main_multiplier_bp: param_bp(raw, s1, 0)?,
                    adjacent_multiplier_bp: param_bp(raw, s1, 1)?,
                    hit_ratios_bp: [10_000, 0, 0, 0],
                    sp_hit_milli: s1_sp,
                },
            )),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::ClaymoreDeadLock {
                hp_ratio_bp: param_bp(raw, s2, 0)?,
                dr_bp: param_bp(raw, s2, 1)?,
                self_speed_bp: param_bp(raw, s2, 2)?,
                target_speed_bp: param_bp(raw, s2, 3)?,
                powerup_bp: param_bp(raw, s2, 4)?,
                win_bonus_bp: param_bp(raw, s2, 5)?,
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::ClaymoreDuelStrike {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
            })),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::ClaymoreFinisher {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s4, 0)?,
                hit_splits_bp: &CLAYMORE_S4_SPLITS,
                sp_hit_milli: sp_milli(raw, s4)?,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::ElitesA(
            Ai::BlackTideClaymore,
        ))),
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

fn build_4033030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    const GRIFFIN_S4_SPLITS: [u16; 4] = [5_500, 1_500, 1_500, 1_500];
    let s1 = find_skill(raw, "403303001")?; // 黑光透射 params=[3, 0.5, 0.2, 0, 0.5], spHit=10
    let s2 = find_skill(raw, "403303002")?; // 永夜颁示 params=[0.7, 0.8, 0.12]
    let s3 = find_skill(raw, "403303003")?; // 日蚀预言 params=[]
    let s4 = find_skill(raw, "403303004")?; // 热寂颂歌 params=[4.5, 1], spHit=10
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(
                Skill::AllAttackWithCorrosion {
                    element: Element::Wind,
                    multiplier_bp: param_bp(raw, s1, 0)?,
                    sp_hit_milli: sp_milli(raw, s1)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(
                Skill::GriffinSummonShadows {
                    count: 2,
                    hp_ratio_bp: param_bp(raw, s2, 0)?,
                    atk_ratio_bp: param_bp(raw, s2, 1)?,
                    death_hp_loss_bp: param_bp(raw, s2, 2)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::GriffinEclipseCharge)),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::GriffinHeatDeath {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s4, 0)?,
                hit_splits_bp: &GRIFFIN_S4_SPLITS,
                sp_hit_milli: sp_milli(raw, s4)?,
                rally_detonate_ratio_bp: param_bp(raw, s4, 1)?,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::ElitesA(
            Ai::BlackSunGriffin,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "4032050".to_string(),
            "4032050".to_string(),
            "4032050".to_string(),
            "4032050".to_string(),
        ],
        passive: EnemyPassiveKind::BlackTideCorrosion {
            transfer_ratio_bp: param_bp(raw, s1, 1)?,
            heal_per_target_bp: param_bp(raw, s1, 2)?,
            strongth_damage_bonus_bp: param_bp(raw, s1, 4)?,
        },
        skills,
    }))
}

fn build_4053020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "405302001")?; // 唾弃深渊的黑 params=[3.5], spHit=10
    let s2 = find_skill(raw, "405302002")?; // 啼哭落在岸上 params=[3], spHit=10
    let s3 = find_skill(raw, "405302003")?; // 风雨雷的妊娠 params=[0.25, 0.5, 0.1, 4, 0.05, 0.3, 0.3]
    let s4 = find_skill(raw, "405302004")?; // 雨自初生便落坠 params=[4.2], spHit=10
    let s5 = find_skill(raw, "405302005")?; // 洪潮浪的分娩 params=[]
    let p1 = find_skill(raw, "405302006")?; // 请泊舟暂歇 params=[4, 2]
    let hit_threshold = u8::try_from(param_turns(raw, p1, 0)?).unwrap_or(4);
    let summon_per_cast = u8::try_from(param_turns(raw, p1, 1)?).unwrap_or(2);
    let total_summon_count = u8::try_from(param_turns(raw, s3, 3)?).unwrap_or(4);
    let weak_delay_bp = param_bp(raw, s3, 0)?;
    let weak_hp_ratio_bp = param_bp(raw, s3, 1)?;
    let self_hp_loss_bp = param_bp(raw, s3, 4)?;
    let gestation_dr_bp = param_bp(raw, s3, 5)?;
    let weak_def_down_bp = param_bp(raw, s3, 6)?;
    let s2_mult = param_bp(raw, s2, 0)?;
    let s2_sp = sp_milli(raw, s2)?;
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
            action: EnemySkillAction::BlastAttack {
                element: Element::Quantum,
                main_multiplier_bp: s2_mult,
                adjacent_multiplier_bp: s2_mult,
                sp_hit_milli: s2_sp,
                adjacent_sp_hit_milli: s2_sp,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::UnicornGestation {
                summon_count: total_summon_count,
                dr_bp: gestation_dr_bp,
            })),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::SplitAllAttack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s4, 0)?,
                hit_count: 5,
                per_hit_split_bp: 2_000,
                final_hit_split_bp: 2_000,
                sp_hit_milli: sp_milli(raw, s4)?,
                end_turn: false,
                clear_enhanced_after: false,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::UnicornParturition {
                summon_per_cast,
                weak_hp_ratio_bp,
                weak_def_down_bp,
                weak_delay_bp,
                self_hp_loss_bp,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::ElitesA(
            Ai::HurricaneMother,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "4052020".to_string(),
            "4052020".to_string(),
            "4052020".to_string(),
            "4052020".to_string(),
        ],
        passive: EnemyPassiveKind::HurricaneMother {
            hit_threshold,
            weak_hp_ratio_bp,
            weak_def_down_bp,
            weak_delay_bp,
            self_hp_loss_bp,
        },
        skills,
    }))
}

fn build_4053010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "405301001")?; // 摆袖醉意袭人 params=[2.5, 1.5], spHit=10
    let s2 = find_skill(raw, "405301002")?; // 蜜酿泼洒如星 params=[2, 1, 0.15, 2, 0.15], spHit=10
    let s3 = find_skill(raw, "405301003")?; // 高歌邀客入席 params=[0.25]
    let s4 = find_skill(raw, "405301004")?; // 聆听海的礼赠 params=[1, 0.7]
    let s5 = find_skill(raw, "405301005")?; // 波涛与你相拥 params=[2.5, 0.5], spHit=10
    let p1 = find_skill(raw, "405301006")?; // 请泊舟暂歇 params=[5]
    let p2 = find_skill(raw, "405301007")?; // PassiveSkill02 params=[2, 0.5]
    let s1_sp = sp_milli(raw, s1)?;
    let summon_delay_bp = param_bp(raw, s3, 0)?;
    let threshold_reduction = u8::try_from(param_turns(raw, s4, 0)?).unwrap_or(1);
    let hit_threshold = u8::try_from(param_turns(raw, p1, 0)?).unwrap_or(5);
    let virus_turns = param_turns(raw, p2, 0)?;
    let virus_trigger_ratio_bp = param_bp(raw, p2, 1)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Ice,
                main_multiplier_bp: param_bp(raw, s1, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s1, 1)?,
                sp_hit_milli: s1_sp,
                adjacent_sp_hit_milli: s1_sp,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::MantaDefResDownAll {
                element: Element::Ice,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                chance_bp: param_bp(raw, s2, 1)?,
                def_down_bp: param_bp(raw, s2, 2)?,
                all_res_down_bp: param_bp(raw, s2, 4)?,
                turns: param_turns(raw, s2, 3)?,
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::SummonAllies {
                count: 2,
                grant_extra_action: false,
                inherit_current_hp: false,
                delay_ratios_bp: [summon_delay_bp, summon_delay_bp],
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::MantaSeaGift {
                threshold_reduction,
                transfer_ratio_bp: param_bp(raw, s4, 1)?,
                virus_turns,
                virus_trigger_ratio_bp,
            })),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::ElitesA(Skill::MantaWaveEmbrace {
                element: Element::Ice,
                multiplier_bp: param_bp(raw, s5, 0)?,
                sp_hit_milli: sp_milli(raw, s5)?,
                transfer_ratio_bp: param_bp(raw, s5, 1)?,
                virus_turns,
                virus_trigger_ratio_bp,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::ElitesA(
            Ai::LadyOfCrashingWaves,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["4052010".into(), "4052010".into()],
        passive: EnemyPassiveKind::LadyOfCrashingWaves {
            hit_threshold,
            enhanced_threshold_reduction: threshold_reduction,
            virus_turns,
            virus_trigger_ratio_bp,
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
        Ai::BlackTideDevourer => select_black_tide_devourer(state, ctx, rng),
        Ai::BlackTideClaymore => select_black_tide_claymore(state, ctx, rng),
        Ai::BlackSunGriffin => select_black_sun_griffin(state, ctx, rng),
        Ai::HurricaneMother => select_hurricane_mother(state, ctx, rng),
        Ai::LadyOfCrashingWaves => select_lady_of_crashing_waves(state, ctx, rng),
    }
}

fn select_black_tide_devourer(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 凋敝岩流
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 腐败骤陨
        }
        3 => {
            state.ai_flag = 4;
            if ctx.any_ally_corroded {
                Some(2) // Skill03 吞浊纳污 (Absorb Corrosion)
            } else {
                Some(5) // Skill06 吞浊纳污 (Fail -> -30% DEF 1t)
            }
        }
        4 => {
            if state.enhanced_state {
                if ctx.has_more_actions {
                    Some(0) // Skill01 凋敝岩流 (keeps AIFlag=4)
                } else {
                    state.ai_flag = 5;
                    Some(3) // Skill04 堕化
                }
            } else {
                state.ai_flag = 3;
                Some(1) // Skill02 腐败骤陨
            }
        }
        5 => {
            state.ai_flag = 3;
            Some(4) // Skill05 浑流奔涌
        }
        _ => {
            state.ai_flag = 2;
            Some(0)
        }
    }
}

fn select_black_tide_claymore(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 慑敌怖军
        }
        2 if !ctx.any_enemy_deadlock => {
            state.ai_flag = 3;
            Some(1) // Skill02 死斗绝命
        }
        2 => {
            state.ai_flag = 2;
            Some(0) // Skill01 慑敌怖军
        }
        3..=5 => {
            state.ai_flag = state.ai_flag.saturating_add(1);
            Some(2) // Skill03 力拔云石
        }
        6 => {
            state.ai_flag = 1;
            Some(3) // Skill04 破心灭道
        }
        _ => {
            state.ai_flag = 2;
            Some(0)
        }
    }
}

fn select_black_sun_griffin(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 黑光透射
        }
        2 => {
            if ctx.has_more_actions {
                Some(0) // Skill01 黑光透射
            } else {
                state.ai_flag = 3;
                if ctx.living_teammates >= 4 {
                    Some(0) // Skill01 黑光透射
                } else {
                    Some(1) // Skill02 永夜颁示
                }
            }
        }
        3 => {
            state.ai_flag = 4;
            Some(0) // Skill01 黑光透射
        }
        4 => {
            if ctx.has_more_actions {
                Some(0) // Skill01 黑光透射
            } else {
                state.ai_flag = 5;
                Some(2) // Skill03 日蚀预言
            }
        }
        5 => {
            state.ai_flag = 1;
            Some(3) // Skill04 热寂颂歌
        }
        _ => {
            state.ai_flag = 2;
            Some(0)
        }
    }
}

fn select_hurricane_mother(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 唾弃深渊的黑
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 啼哭落在岸上
        }
        3 => {
            state.ai_flag = 4;
            Some(0) // Skill01 唾弃深渊的黑
        }
        4 => {
            if ctx.has_more_actions {
                Some(0) // Skill01 唾弃深渊的黑
            } else {
                state.ai_flag = 5;
                Some(2) // Skill03 风雨雷的妊娠
            }
        }
        5 => Some(4), // Skill05 洪潮浪的分娩
        6 => Some(3), // Skill04 雨自初生便落坠
        _ => {
            state.ai_flag = 2;
            Some(0)
        }
    }
}

fn select_lady_of_crashing_waves(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 摆袖醉意袭人
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 蜜酿泼洒如星
        }
        3 => {
            state.ai_flag = 4;
            if ctx.living_dark_team_count < 5 {
                Some(2) // Skill03 高歌邀客入席
            } else {
                Some(0) // Skill01 摆袖醉意袭人
            }
        }
        4 => {
            if ctx.has_more_actions {
                Some(0) // Skill01 摆袖醉意袭人
            } else {
                state.ai_flag = 5;
                state.extra_action_enabled = false;
                Some(3) // Skill04 聆听海的礼赠
            }
        }
        _ => {
            if ctx.has_more_actions {
                Some(1) // Skill02 蜜酿泼洒如星
            } else {
                state.ai_flag = 5;
                Some(4) // Skill05 波涛与你相拥
            }
        }
    }
}
