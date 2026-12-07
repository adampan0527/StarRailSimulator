//! Penacony bosses (Death Meme, Argenti, and Aventurine): kit construction and AI selection.
//! Skill resolution lives in bosses_a/resolve.rs.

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
    DeathMeme,
    Argenti,
    Aventurine,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    DeathSharpEulogy {
        damage_bonus_bp: u32,
        turns: u32,
    },
    DeathFadingLight,
    DeathEnterNightfall,
    DeathWateryGrave,
    ArgentiSummonStatues {
        count: u8,
    },
    ArgentiSoulfree,
    AventurineBounce {
        element: Element,
        multiplier_bp: u32,
        phase1_hits: u8,
        phase2_hits: u8,
        sp_hit_milli: u32,
    },
    AventurinePointsFountain {
        element: Element,
        multiplier_bp: u32,
        energy_drain_milli: u32,
    },
    AventurineGambleSingle,
    AventurineGambleAll {
        next_turn_delay_ratio_bp: u32,
    },
    AventurineWinnerTakesAll {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        imprison_chance_bp: u32,
        imprison_delay_bp: u16,
    },
}

fn boss_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Penacony(super::Skill::BossesA(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::DeathMeme => select_death_meme(state, ctx),
        Ai::Argenti => select_argenti(state, ctx),
        Ai::Aventurine => select_aventurine(state, ctx),
    }
}

fn select_death_meme(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    {
        if state.boss_phase <= 1 {
            match state.ai_flag {
                1 => {
                    state.death_used_eulogy_in_cycle = false;
                    state.ai_flag = 2;
                    Some(1) // Skill02 沦没黑雨
                }
                2 => {
                    state.ai_flag = 3;
                    Some(0) // Skill01 葬仪之吻
                }
                3 => {
                    state.ai_flag = 4;
                    Some(0) // Skill01 葬仪之吻
                }
                4 => {
                    state.ai_flag = 5;
                    if state.death_sunset_active {
                        Some(0) // Skill01 葬仪之吻
                    } else {
                        Some(3) // Skill04 光明消歇
                    }
                }
                5 => {
                    state.ai_flag = 6;
                    Some(1) // Skill02 沦没黑雨
                }
                _ => {
                    state.ai_flag = 1;
                    if ctx.living_teammates < 1 && !state.death_used_eulogy_in_cycle {
                        state.death_used_eulogy_in_cycle = true;
                        Some(2) // Skill03 锋锐悼词
                    } else {
                        Some(0) // Skill01 葬仪之吻
                    }
                }
            }
        } else {
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(4) // Skill06 步入良夜 (ends turn)
                }
                2 => {
                    state.ai_flag = 3;
                    Some(5) // Skill07 如水逝于水中
                }
                3 => {
                    state.ai_flag = 4;
                    Some(0) // Skill01 葬仪之吻
                }
                4 => {
                    state.ai_flag = 5;
                    Some(0) // Skill01 葬仪之吻
                }
                5 => {
                    state.ai_flag = 6;
                    if ctx.living_teammates < 1 {
                        Some(2) // Skill03 锋锐悼词
                    } else {
                        Some(1) // Skill02 沦没黑雨
                    }
                }
                6 => {
                    state.ai_flag = 7;
                    Some(1) // Skill02 沦没黑雨
                }
                _ => {
                    state.ai_flag = 1;
                    state.death_end_turn_after_action = true;
                    Some(0) // Skill01 葬仪之吻 (removes OneMorePerTurn)
                }
            }
        }
    }
}
fn select_argenti(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    if state.boss_phase <= 1 {
        select_argenti_phase1(state, ctx)
    } else {
        select_argenti_phase2(state, ctx)
    }
}

fn select_argenti_phase1(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            if ctx.living_teammates >= 4 {
                if ctx.has_unsoulfreed_statue {
                    Some(3) // Skill04 坚韧灵魂
                } else {
                    Some(1) // Skill02 渐臻虔诚
                }
            } else {
                Some(2) // Skill03 枪与盾
            }
        }
        2 => {
            state.ai_flag = 3;
            Some(0) // Skill01 虔诚
        }
        3 => {
            state.ai_flag = 4;
            if ctx.living_teammates < 1 {
                Some(1) // Skill02 渐臻虔诚
            } else if ctx.has_unsoulfreed_statue {
                Some(3) // Skill04 坚韧灵魂
            } else {
                Some(1) // Skill02 渐臻虔诚
            }
        }
        4 => {
            state.ai_flag = 5;
            Some(4) // Skill05 纯美的勇气赞歌
        }
        5 => {
            state.ai_flag = 6;
            Some(0) // Skill01 虔诚
        }
        6 => {
            state.ai_flag = 7;
            Some(1) // Skill02 渐臻虔诚
        }
        7 => {
            state.ai_flag = 8;
            if ctx.living_teammates >= 4 {
                if ctx.has_unsoulfreed_statue {
                    Some(3) // Skill04 坚韧灵魂
                } else {
                    Some(1) // Skill02 渐臻虔诚
                }
            } else {
                Some(2) // Skill03 枪与盾
            }
        }
        8 => {
            state.ai_flag = 9;
            Some(0) // Skill01 虔诚
        }
        9 => {
            state.ai_flag = 10;
            if ctx.living_teammates < 1 {
                Some(0) // Skill01 虔诚
            } else if ctx.has_unsoulfreed_statue {
                Some(3) // Skill04 坚韧灵魂
            } else {
                Some(0) // Skill01 虔诚
            }
        }
        10 => {
            state.ai_flag = 11;
            Some(1) // Skill02 渐臻虔诚
        }
        11 => {
            state.ai_flag = 12;
            Some(0) // Skill01 虔诚
        }
        _ => {
            state.ai_flag = 1;
            Some(4) // Skill05 纯美的勇气赞歌
        }
    }
}

fn select_argenti_phase2(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            if ctx.living_teammates >= 4 {
                Some(0) // Skill01 虔诚
            } else {
                Some(5) // Skill07 枪与盾 (Phase 2)
            }
        }
        2 => {
            state.ai_flag = 3;
            if ctx.living_teammates < 1 {
                Some(0) // Skill01 虔诚
            } else if ctx.has_unsoulfreed_statue {
                Some(3) // Skill04 坚韧灵魂
            } else {
                Some(0) // Skill01 虔诚
            }
        }
        3 => {
            state.ai_flag = 4;
            Some(1) // Skill02 渐臻虔诚
        }
        4 => {
            state.ai_flag = 5;
            Some(4) // Skill05 纯美的勇气赞歌
        }
        5 => {
            state.ai_flag = 6;
            if ctx.living_teammates < 1 {
                Some(0) // Skill01 虔诚
            } else if ctx.has_unsoulfreed_statue {
                Some(3) // Skill04 坚韧灵魂
            } else {
                Some(0) // Skill01 虔诚
            }
        }
        _ => {
            state.ai_flag = 1;
            Some(4) // Skill05 纯美的勇气赞歌
        }
    }
}
fn select_aventurine(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    {
        if state.boss_phase <= 1 {
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(0) // Skill01 押以重注
                }
                2 => {
                    state.ai_flag = 3;
                    Some(2) // Skill03 点数喷泉
                }
                3 => {
                    state.ai_flag = 4;
                    Some(1) // Skill02 分散投资
                }
                _ => {
                    if ctx.has_more_actions {
                        state.ai_flag = 4;
                        Some(0) // Skill01 押以重注
                    } else {
                        state.ai_flag = 1;
                        Some(3) // Skill04 对赌时刻
                    }
                }
            }
        } else {
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(1) // Skill02 分散投资
                }
                2 => {
                    state.ai_flag = 3;
                    Some(0) // Skill01 押以重注
                }
                3 => {
                    state.ai_flag = 4;
                    Some(2) // Skill03 点数喷泉
                }
                4 => {
                    if ctx.has_more_actions {
                        state.ai_flag = 4;
                        Some(1) // Skill02 分散投资
                    } else {
                        state.ai_flag = 5;
                        Some(4) // Skill05 豪赌盛宴
                    }
                }
                5 => {
                    state.ai_flag = 6;
                    if ctx.aventurine_has_gamble_losers {
                        Some(5) // Skill07 胜者通杀
                    } else {
                        Some(0) // Skill01 押以重注
                    }
                }
                6 => {
                    state.ai_flag = 3;
                    Some(1) // Skill02 分散投资
                }
                _ => {
                    state.ai_flag = 2;
                    Some(1) // Skill02 分散投资
                }
            }
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "3014020" => build_3014020(raw),
        "3024010" => build_3024010(raw),
        "8034010" => build_8034010(raw),
        _ => Ok(None),
    }
}

fn build_3014020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "301402001")?;
    let s2 = find_skill(raw, "301402002")?;
    let s3 = find_skill(raw, "301402003")?;
    let s4 = find_skill(raw, "301402004")?;
    let s5 = find_skill(raw, "301402005")?;
    let s6 = find_skill(raw, "301402006")?;
    let s7 = find_skill(raw, "301402007")?;
    let sp = find_skill(raw, "301402009")?;
    let sunset_threshold = u8::try_from(param_turns(raw, sp, 0)?).map_err(|_| {
        BattleError::UnsupportedData("enemy 3014020 sunset threshold overflow".into())
    })?;
    let rescue_energy_milli = scaled_u32(
        s5.params.get(1).copied().ok_or_else(|| {
            BattleError::UnsupportedData("enemy 3014020 missing rescue energy".into())
        })? * 1_000.0,
        "rescue_energy",
        "3014020",
    )?;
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
            id: s2.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: boss_action(Skill::DeathSharpEulogy {
                damage_bonus_bp: param_bp(raw, s3, 0)?,
                turns: param_turns(raw, s3, 1)?,
            }),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: boss_action(Skill::DeathFadingLight),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: boss_action(Skill::DeathEnterNightfall),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: boss_action(Skill::DeathWateryGrave),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::BossesA(
            Ai::DeathMeme,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "3012030".into(),
            "3012030".into(),
            "3012030".into(),
            "3012030".into(),
        ],
        passive: EnemyPassiveKind::DeathMemeBoss {
            sunset_threshold,
            rescue_hp_ratio_bp: param_bp(raw, s5, 0)?,
            rescue_energy_milli,
        },
        skills,
    }))
}
fn build_3024010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "302401001")?; // 虔诚 params=[4], spHit=15
    let s2 = find_skill(raw, "302401002")?; // 渐臻虔诚 params=[3.6, 1.8], spHit=10
    let s3 = find_skill(raw, "302401003")?; // 枪与盾 params=[1, 0.5, 0.5]
    let s4 = find_skill(raw, "302401004")?; // 坚韧灵魂 params=[3]
    let s5 = find_skill(raw, "302401005")?; // 纯美的勇气赞歌 params=[3.6], spHit=10
    let s7 = find_skill(raw, "302401007")?; // 枪与盾 (Phase 2)
    let s2_sp = sp_milli(raw, s2)?;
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
            id: s2.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Physical,
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: s2_sp,
                adjacent_sp_hit_milli: s2_sp,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: boss_action(Skill::ArgentiSummonStatues { count: 2 }),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: boss_action(Skill::ArgentiSoulfree),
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
            id: s7.id.clone(),
            action: boss_action(Skill::ArgentiSummonStatues { count: 4 }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::BossesA(
            Ai::Argenti,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "3021020".into(),
            "3021020".into(),
            "3021020".into(),
            "3021020".into(),
            "3021030".into(),
            "3021030".into(),
            "3021030".into(),
            "3021030".into(),
            "3021040".into(),
            "3021040".into(),
            "3021040".into(),
            "3021040".into(),
        ],
        passive: EnemyPassiveKind::ArgentiBoss,
        skills,
    }))
}
fn build_8034010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "803401001")?; // 押以重注 params=[3.5], spHit=10
    let s2 = find_skill(raw, "803401002")?; // 分散投资 params=[1.1, 5, 8], spHit=5
    let s3 = find_skill(raw, "803401003")?; // 点数喷泉 params=[2.5, 10]
    let s4 = find_skill(raw, "803401004")?; // 对赌时刻 params=[1.5, 0]
    let s5 = find_skill(raw, "803401005")?; // 豪赌盛宴 params=[0.5, 0.2, 2, 2], delayRatio=0.4
    let s6 = find_skill(raw, "803401006")?; // 败者退席 params=[5.7, 1, 0.3], spHit=20
    let s7 = find_skill(raw, "803401007")?; // 胜者通杀 params=[5.7, 1, 0.3], spHit=20
    let phase1_hits = u8::try_from(param_turns(raw, s2, 1)?).unwrap_or(5);
    let phase2_hits = u8::try_from(param_turns(raw, s2, 2)?).unwrap_or(8);
    let energy_drain_milli = param_turns(raw, s3, 1)?.saturating_mul(1_000);
    let win_dmg_up_bp = param_bp(raw, s5, 0)?;
    let lose_vuln_bp = param_bp(raw, s5, 1)?;
    let win_turns = param_turns(raw, s5, 2)?;
    let lose_turns = param_turns(raw, s5, 3)?;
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
            action: boss_action(Skill::AventurineBounce {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s2, 0)?,
                phase1_hits,
                phase2_hits,
                sp_hit_milli: sp_milli(raw, s2)?,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: boss_action(Skill::AventurinePointsFountain {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s3, 0)?,
                energy_drain_milli,
            }),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: boss_action(Skill::AventurineGambleSingle),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: boss_action(Skill::AventurineGambleAll {
                next_turn_delay_ratio_bp: 4_000, // delayRatio=0.4
            }),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: boss_action(Skill::AventurineWinnerTakesAll {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s7, 0)?,
                sp_hit_milli: sp_milli(raw, s7)?,
                imprison_chance_bp: param_bp(raw, s7, 1)?,
                imprison_delay_bp: param_u16_bp(raw, s7, 2)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::BossesA(
            Ai::Aventurine,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "8032030".into(),
            "8032030".into(),
            "8032030".into(),
            "8032030".into(),
        ],
        passive: EnemyPassiveKind::AventurineBoss {
            win_dmg_up_bp,
            win_turns,
            lose_vuln_bp,
            lose_turns,
            skill06_multiplier_bp: param_bp(raw, s6, 0)?,
            skill06_sp_milli: sp_milli(raw, s6)?,
            skill06_imprison_chance_bp: param_bp(raw, s6, 1)?,
            skill06_imprison_delay_bp: param_u16_bp(raw, s6, 2)?,
        },
        skills,
    }))
}
