//! Erxiang bosses (SparkleCon, PomPomKing, MurataPainter): kit construction and AI.

mod resolve;

use crate::{BattleError, fixture::Element, rng::Rng};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
    catalog::RawEnemy,
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, param_u32, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    SparkleCon,
    PomPomKing,
    MurataPainter,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    SparkleConOpenPk {
        main_dr_bp: u32,
    },
    SparkleConPushStream {
        advance_bp: u16,
        dmg_boost_bp: u32,
        turns: u32,
    },
    PomPomKingAoEPunchline {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        punchline: u32,
    },
    PomPomKingSteamWash {
        dmg_boost_bp: u32,
        stacks: u8,
        dr_bp: u32,
    },
    PomPomKingSoapBubbles {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        punchline: u32,
        labor_turns: u8,
    },
    PomPomKingPrepareDuty,
    PomPomKingSaturatedClean {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        punchline: u32,
    },
    MurataPainterEmberSingle {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    MurataPainterInfernoSingle {
        multiplier_bp: u32,
        inferno_turns: u8,
        inferno_chance_bp: u32,
        sp_hit_milli: u32,
    },
    MurataPainterInfernoDual {
        multiplier_bp: u32,
        inferno_turns: u8,
        inferno_chance_bp: u32,
        sp_hit_milli: u32,
    },
    MurataPainterSummonEnhance {
        hp_per_stack_bp: u32,
        dmg_per_stack_bp: u32,
        death_boss_hp_bp: u32,
        death_sp_gain: u8,
    },
    MurataPainterSkyTowerAoe {
        multiplier_bp: u32,
        inferno_turns: u8,
        inferno_chance_bp: u32,
        sp_hit_milli: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "5014010" => build_5014010(raw),
        "5014020" => build_5014020(raw),
        "5014030" => build_5014030(raw),
        _ => Ok(None),
    }
}

fn build_5014010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501401001")?; // 网络对线！ params=[3.5], spHit=10
    let s2 = find_skill(raw, "501401002")?; // 节奏带起来！ params=[3.5], spHit=10
    let s3 = find_skill(raw, "501401003")?; // 抬你上麦！ params=[0.6, 0, 4, 0.3, 0.6, 0.3]
    let s4 = find_skill(raw, "501401004")?; // 推流 params=[0.25, 0.25, 1]
    let s6 = find_skill(raw, "501401006")?; // 开始控评！ params=[1, 2, 6, 1, 20, 6, 0.5, 0.5, 0.5]
    let s7 = find_skill(raw, "501401008")?; // 弹幕满载！ params=[12, 2, 0.1, 2, 1.2, 1, 0.5, 0.5]
    let sp1 = find_skill(raw, "501401009")?; // 好感度调整 params=[4, 0.2, 0.4]
    let sp2 = find_skill(raw, "501401010")?; // 粉丝的狂欢 params=[0.75]
    let main_dr_bp = param_bp(raw, sp2, 0)?;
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
            action: EnemySkillAction::AllAttack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(Skill::SparkleConOpenPk {
                main_dr_bp,
            })),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(Skill::SparkleConPushStream {
                advance_bp: param_u16_bp(raw, s4, 0)?,
                dmg_boost_bp: param_bp(raw, s4, 1)?,
                turns: param_u32(raw, s4, 2)?.max(1),
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::BossesA(
            Ai::SparkleCon,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["5012070".into(), "5012080".into(), "5014011".into()],
        passive: EnemyPassiveKind::SparkleConBoss {
            main_dr_bp,
            hp_advance_threshold_bp: param_bp(raw, s3, 0)?,
            max_popularity: param_u32(raw, sp1, 0)? as u8,
            popularity_advance_bp: param_u16_bp(raw, sp1, 1)?,
            reward_dmg_per_stack_bp: param_bp(raw, sp1, 1)?,
            pk_win_vuln_bp: param_bp(raw, s6, 6)?,
            pk_win_delay_bp: param_u16_bp(raw, s6, 7)?,
            pk_win_sp: param_u32(raw, s6, 1)?,
            pk_win_aha_punchline: param_u32(raw, s6, 4)?,
            pk_p1_fail_mult_bp: param_bp(raw, s6, 2)?,
            pk_p1_fail_entangle_delay_bp: param_u16_bp(raw, s6, 8)?,
            pk_p2_fail_base_mult_bp: param_bp(raw, s7, 1)?.saturating_add(param_bp(raw, s7, 5)?),
            pk_p2_fail_bonus_mult_bp: param_bp(raw, s7, 1)?.saturating_add(param_bp(raw, s7, 5)?),
        },
        skills,
    }))
}

fn build_5014020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501402001")?; // 灵魂修正剪 params=[3, 0], spHit=10
    let s2 = find_skill(raw, "501402002")?; // 无死角洗涤 params=[3, 3], spHit=10
    let s3 = find_skill(raw, "501402003")?; // 高温消毒模式 params=[0.3, 2, 0.3, 0.1, 2, 0.45]
    let s4 = find_skill(raw, "501402004")?; // 强效肥皂泡 params=[1.5, 1, 0.02, 5, 2, 1], spHit=10
    let s5 = find_skill(raw, "501402005")?; // 值日准备中… params=[]
    let s6 = find_skill(raw, "501402006")?; // 饱和式大扫除！ params=[5, 8], spHit=15
    let sp1 = find_skill(raw, "501402008")?; // 洗地机之乱 params=[20, 0.55, 0, 10, 0.6, 0.8]
    let steam_dmg_boost_bp = param_bp(raw, s3, 0)?;
    let steam_stacks = param_u32(raw, s3, 1)? as u8;
    let steam_dr_bp = param_bp(raw, s3, 2)?;
    let steam_exit_dmg_bp = param_bp(raw, s3, 3)?;
    let labor_true_dmg_bp = param_bp(raw, s4, 2)?;
    let labor_punchline = param_u32(raw, s4, 3)?;
    let labor_turns = param_u32(raw, s4, 4)? as u8;
    let labor_sp = param_u32(raw, s4, 5)?;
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
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(
                Skill::PomPomKingAoEPunchline {
                    element: Element::Quantum,
                    multiplier_bp: param_bp(raw, s2, 0)?,
                    sp_hit_milli: sp_milli(raw, s2)?,
                    punchline: param_u32(raw, s2, 1)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(Skill::PomPomKingSteamWash {
                dmg_boost_bp: steam_dmg_boost_bp,
                stacks: steam_stacks,
                dr_bp: steam_dr_bp,
            })),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(
                Skill::PomPomKingSoapBubbles {
                    element: Element::Quantum,
                    multiplier_bp: param_bp(raw, s4, 0)?,
                    sp_hit_milli: sp_milli(raw, s4)?,
                    punchline: param_u32(raw, s4, 1)?,
                    labor_turns,
                },
            )),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(Skill::PomPomKingPrepareDuty)),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(
                Skill::PomPomKingSaturatedClean {
                    element: Element::Quantum,
                    multiplier_bp: param_bp(raw, s6, 0)?,
                    sp_hit_milli: sp_milli(raw, s6)?,
                    punchline: param_u32(raw, s6, 1)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::BossesA(
            Ai::PomPomKing,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["5012120".into(), "5012120".into()],
        passive: EnemyPassiveKind::PomPomKingBoss {
            nanny_charge_threshold: param_u32(raw, sp1, 0)?,
            nanny_true_dmg_bp: param_u32(raw, sp1, 3)?.saturating_mul(100),
            steam_dmg_boost_bp,
            steam_stacks,
            steam_dr_bp,
            steam_exit_dmg_bp,
            labor_true_dmg_bp,
            labor_punchline,
            labor_turns,
            labor_sp,
        },
        skills,
    }))
}

fn build_5014030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "501403001")?; // 余烬赤绘 params=[3], spHit=10
    let s2 = find_skill(raw, "501403002")?; // 炼狱无惨绘 params=[4, 2, 1], spHit=15
    let s3 = find_skill(raw, "501403003")?; // 炼狱无惨绘•艳墨 params=[4, 2, 1], spHit=15
    let s5 = find_skill(raw, "501403005")?; // 空想异魔画 params=[0, 0.5, 0.01, 0.05, 1, 0.1]
    let s6 = find_skill(raw, "501403006")?; // 绝景•吞天无量塔 params=[4, 2, 1, 2, 0], spHit=15
    let sp = find_skill(raw, "501403007")?; // 怨火无消 params=[0.7, 0.3, 0.33, 2, 0.3]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(
                Skill::MurataPainterEmberSingle {
                    multiplier_bp: param_bp(raw, s1, 0)?,
                    sp_hit_milli: sp_milli(raw, s1)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(
                Skill::MurataPainterInfernoSingle {
                    multiplier_bp: param_bp(raw, s2, 0)?,
                    inferno_turns: u8::try_from(param_turns(raw, s2, 1)?).unwrap_or(2),
                    inferno_chance_bp: param_bp(raw, s2, 2)?,
                    sp_hit_milli: sp_milli(raw, s2)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(
                Skill::MurataPainterInfernoDual {
                    multiplier_bp: param_bp(raw, s3, 0)?,
                    inferno_turns: u8::try_from(param_turns(raw, s3, 1)?).unwrap_or(2),
                    inferno_chance_bp: param_bp(raw, s3, 2)?,
                    sp_hit_milli: sp_milli(raw, s3)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(
                Skill::MurataPainterSummonEnhance {
                    hp_per_stack_bp: param_bp(raw, s5, 1)?,
                    dmg_per_stack_bp: param_bp(raw, s5, 5)?,
                    death_boss_hp_bp: param_bp(raw, s5, 3)?,
                    death_sp_gain: u8::try_from(param_turns(raw, s5, 4)?).unwrap_or(1),
                },
            )),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesA(
                Skill::MurataPainterSkyTowerAoe {
                    multiplier_bp: param_bp(raw, s6, 0)?,
                    inferno_turns: u8::try_from(param_turns(raw, s6, 1)?).unwrap_or(2),
                    inferno_chance_bp: param_bp(raw, s6, 2)?,
                    sp_hit_milli: sp_milli(raw, s6)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::BossesA(
            Ai::MurataPainter,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["502302001".into(), "502302001".into()],
        passive: EnemyPassiveKind::MurataPainterInferno {
            extinguish_fail_ratio_bp: param_bp(raw, sp, 0)?,
            endure_dr_bp: param_bp(raw, sp, 1)?,
            extinguish_chance_bp: param_bp(raw, sp, 2)?,
            turn_start_ratio_bp: param_bp(raw, sp, 3)?,
            endure_turns: 1,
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
        Ai::SparkleCon => select_sparkle_con(state, ctx, rng),
        Ai::PomPomKing => select_pom_pom_king(state, ctx, rng),
        Ai::MurataPainter => select_murata_painter(state, ctx, rng),
    }
}

fn select_sparkle_con(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.boss_phase <= 1 {
        match state.ai_flag {
            0 => {
                state.ai_flag = 1;
                Some(1) // Skill02
            }
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01
            }
            2 => {
                if ctx.has_more_actions {
                    state.ai_flag = 2;
                    Some(1) // Skill02
                } else {
                    state.ai_flag = 3;
                    Some(2) // Skill03 抬你上麦！
                }
            }
            3 => {
                state.ai_flag = 3;
                Some(3) // Skill04 推流
            }
            _ => {
                state.ai_flag = 0;
                Some(0) // Skill01
            }
        }
    } else {
        match state.ai_flag {
            0 => {
                state.ai_flag = 1;
                Some(0) // Skill01
            }
            1 => {
                state.ai_flag = 2;
                Some(1) // Skill02
            }
            2 => {
                if ctx.has_more_actions {
                    state.ai_flag = 2;
                    Some(0) // Skill01
                } else {
                    state.ai_flag = 3;
                    Some(2) // Skill03 抬你上麦！
                }
            }
            3 => {
                state.ai_flag = 3;
                Some(3) // Skill04 推流
            }
            _ => {
                state.ai_flag = 0;
                Some(1) // Skill02
            }
        }
    }
}

fn select_pom_pom_king(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01
            }
            2 => {
                if ctx.has_more_actions {
                    state.ai_flag = 2;
                    Some(0) // Skill01
                } else {
                    state.ai_flag = 3;
                    Some(2) // Skill03 高温消毒模式
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(0) // Skill01
            }
            4 => {
                if ctx.has_more_actions {
                    state.ai_flag = 4;
                    Some(0) // Skill01
                } else {
                    state.ai_flag = 3;
                    Some(1) // Skill02 无死角洗涤
                }
            }
            _ => {
                state.ai_flag = 2;
                Some(0) // Skill01
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(3) // Skill04 强效肥皂泡
            }
            2 => {
                if ctx.has_more_actions {
                    state.ai_flag = 2;
                    Some(0) // Skill01
                } else {
                    state.ai_flag = 3;
                    Some(1) // Skill02 无死角洗涤
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(1) // Skill02 无死角洗涤
            }
            4 => {
                if ctx.has_more_actions {
                    state.ai_flag = 4;
                    Some(1) // Skill02
                } else {
                    state.ai_flag = 5;
                    Some(4) // Skill05 值日准备中…
                }
            }
            5 => {
                state.ai_flag = 6;
                Some(5) // Skill06 饱和式大扫除！
            }
            6 => {
                if ctx.has_more_actions {
                    state.ai_flag = 8;
                    Some(0) // Skill01
                } else {
                    state.ai_flag = 7;
                    Some(0) // Skill01
                }
            }
            7 => {
                state.ai_flag = 8;
                Some(3) // Skill04 强效肥皂泡
            }
            8 => {
                state.ai_flag = 3;
                Some(1) // Skill02 无死角洗涤
            }
            _ => {
                state.ai_flag = 2;
                Some(3) // Skill04
            }
        }
    }
}

fn select_murata_painter(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    // 5014030 始作画者，无量塔绘世 (Monster_W5_Painter_00_AI):
    // 2-phase Boss, 2 actions/turn (OneMore).
    // Skills: 0=Skill01 余烬赤绘, 1=Skill02 炼狱无惨绘, 2=Skill03 炼狱无惨绘•艳墨,
    // 3=Skill05 空想异魔画, 4=Skill06 绝景•吞天无量塔.
    if state.boss_phase <= 1 {
        match (state.ai_flag, ctx.has_more_actions) {
            (1, true) => Some(0), // Skill01
            (1, false) => {
                state.ai_flag = 2;
                Some(1) // Skill02
            }
            (2, true) => Some(3), // Skill05
            _ => {
                state.ai_flag = 1;
                Some(0) // Skill01
            }
        }
    } else {
        match (state.ai_flag, ctx.has_more_actions) {
            (1 | 3, true) => Some(3), // Skill05
            (1 | 3, false) => {
                state.ai_flag = state.ai_flag.saturating_add(1).min(4);
                Some(0) // Skill01
            }
            (2, true) => Some(0), // Skill01
            (2, false) => {
                state.ai_flag = 3;
                Some(2) // Skill03
            }
            (4, _) => {
                state.ai_flag = 1;
                Some(4) // Skill06
            }
            _ => {
                state.ai_flag = 1;
                Some(0) // Skill01
            }
        }
    }
}
