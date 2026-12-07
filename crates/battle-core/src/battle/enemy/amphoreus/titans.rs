//! Amphoreus titan bosses: Nikador, Pollux, and Judge of Oblivion kits and AI.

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
    Nikador,
    Pollux,
    JudgeOfOblivion,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    NikadorCalamity {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        titan_layers: u8,
    },
    NikadorSplitJudgment {
        element: Element,
        total_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxDecaySingle {
        multiplier_bp: u32,
        decay_max_hp_bp: u32,
        hp_threshold_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxDecaySplitAoe {
        total_multiplier_bp: u32,
        decay_max_hp_bp: u32,
        hp_threshold_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxDecayRandomThree {
        decay_max_hp_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxEmpowerArms {
        advance_bp: u16,
        turns: u8,
    },
    PolluxEnterFragrance {
        leave_hp_ratio_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxDeathDesiresMore {
        base_decay_bp: u32,
        slumber_bonus_decay_bp: u32,
        slumber_delay_bp: u16,
        entangle_chance_bp: u32,
        sp_hit_milli: u32,
    },
    JudgeOfOblivionBite {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        shield_self_toughness: u16,
        corrosion_transfer_bp: u32,
        corrosion_heal_bp: u32,
        corrosion_strongth_bp: u32,
    },
    JudgeOfOblivionSummon {
        summon_count: u8,
        death_toughness: u16,
    },
    JudgeOfOblivionGaze {
        speed_bonus_bp: u32,
        duration_turns: u8,
    },
    JudgeOfOblivionPincers {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        corrosion_transfer_bp: u32,
        corrosion_heal_bp: u32,
        corrosion_strongth_bp: u32,
    },
    JudgeOfOblivionIndict,
    JudgeOfOblivionBehead {
        element: Element,
        prime_multiplier_bp: u32,
        other_multiplier_bp: u32,
        sp_hit_milli: u32,
        sin_blood_dot_ratio_bp: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "4014010" => build_4014010(raw),
        "4014030" => build_4014030(raw),
        "4064010" => build_4064010(raw),
        _ => Ok(None),
    }
}

fn build_4014010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s05 = find_skill(raw, "401401009")?;
    let sp1 = find_skill(raw, "401401011")?;
    let sp2 = find_skill(raw, "401401012")?;
    let max_layers = u8::try_from(param_turns(raw, sp1, 0)?).unwrap_or(7);
    let glory_max_stacks = u8::try_from(param_turns(raw, sp2, 1)?).unwrap_or(2);
    let skills = build_4014010_skills(raw)?;
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::Titans(
            Ai::Nikador,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::NikadorBoss {
            max_layers,
            dr_bp: param_bp(raw, sp1, 1)?,
            break_delay_bp: param_u16_bp(raw, sp1, 2)?,
            break_damage_max_hp_bp: param_bp(raw, sp1, 3)?,
            break_energy_ratio_bp: param_bp(raw, sp1, 4)?,
            post_break_damage_max_hp_bp: param_bp(raw, sp1, 5)?,
            titan_dr_bp: param_bp(raw, sp2, 0)?,
            glory_max_stacks,
            titan_next_dmg_bp: param_bp(raw, sp2, 4)?,
            titan_break_delay_bp: param_u16_bp(raw, sp2, 5)?,
            titan_break_energy_bp: param_bp(raw, s05, 2)?,
            titan_break_self_dmg_bp: param_bp(raw, s05, 3)?,
        },
        skills,
    }))
}

fn build_4014030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s01 = find_skill(raw, "401403001")?; // Skill01 沦殁者攫手挽留 params=[3, 0.15, 0.5, 1], spHit=5
    let s02 = find_skill(raw, "401403002")?; // Skill02 长眠者厚土安葬 params=[8, 0.1, 0.5, 2], spHit=5
    let s03 = find_skill(raw, "401403003")?; // Skill03 辞世者临别哀悼 params=[0.3], spHit=5
    let s04 = find_skill(raw, "401403004")?; // Skill04 苦涩送来迟到的死讯 params=[1, 3], spHit=5
    let s05 = find_skill(raw, "401403005")?; // Skill05 于痛苦的芬芳中死去 params=[0.05, 1, 1.2, 11, 0.5, 0.9], spHit=5
    let s06 = find_skill(raw, "401403006")?; // Skill06 死亡想要更多的死亡 params=[0.3, 0.15, 0.5, 1, 2, 1], spHit=5
    let sp1 = find_skill(raw, "401403007")?; // PassiveSkill01 濒死之梦，浓烟似墨 params=[1, 0.6, 0.45, 1, 1, 5]
    let sp2 = find_skill(raw, "401403008")?; // PassiveSkill02 汝不能停步等候死神 params=[0.65, 0.5, 1, 0.12, 0.9]
    let arm_turns = u8::try_from(param_turns(raw, s04, 1)?).unwrap_or(3);
    let fragrance_hits_to_end = u8::try_from(param_turns(raw, sp1, 5)?).unwrap_or(5);
    let skills = vec![
        // 0: Skill01 沦殁者攫手挽留
        EnemySkillPlan {
            id: s01.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(Skill::PolluxDecaySingle {
                multiplier_bp: param_bp(raw, s01, 0)?,
                decay_max_hp_bp: param_bp(raw, s01, 1)?,
                hp_threshold_bp: param_bp(raw, s01, 2)?,
                sp_hit_milli: sp_milli(raw, s01)?,
            })),
        },
        // 1: Skill02 长眠者厚土安葬
        EnemySkillPlan {
            id: s02.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(Skill::PolluxDecaySplitAoe {
                total_multiplier_bp: param_bp(raw, s02, 0)?,
                decay_max_hp_bp: param_bp(raw, s02, 1)?,
                hp_threshold_bp: param_bp(raw, s02, 2)?,
                sp_hit_milli: sp_milli(raw, s02)?,
            })),
        },
        // 2: Skill03 辞世者临别哀悼
        EnemySkillPlan {
            id: s03.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(
                Skill::PolluxDecayRandomThree {
                    decay_max_hp_bp: param_bp(raw, s03, 0)?,
                    sp_hit_milli: sp_milli(raw, s03)?,
                },
            )),
        },
        // 3: Skill04 苦涩送来迟到的死讯
        EnemySkillPlan {
            id: s04.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(Skill::PolluxEmpowerArms {
                advance_bp: param_u16_bp(raw, s04, 0)?,
                turns: arm_turns,
            })),
        },
        // 4: Skill05 于痛苦的芬芳中死去
        EnemySkillPlan {
            id: s05.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(
                Skill::PolluxEnterFragrance {
                    leave_hp_ratio_bp: param_bp(raw, s05, 0)?,
                    sp_hit_milli: sp_milli(raw, s05)?,
                },
            )),
        },
        // 5: Skill06 死亡想要更多的死亡
        EnemySkillPlan {
            id: s06.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(
                Skill::PolluxDeathDesiresMore {
                    base_decay_bp: param_bp(raw, s06, 0)?,
                    slumber_bonus_decay_bp: param_bp(raw, s06, 1)?,
                    slumber_delay_bp: param_u16_bp(raw, s06, 2)?,
                    entangle_chance_bp: param_bp(raw, s06, 3)?,
                    sp_hit_milli: sp_milli(raw, s06)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::Titans(Ai::Pollux))),
        actions_per_turn: 1,
        summon_specs: vec!["4012070".into(), "4012071".into()],
        passive: EnemyPassiveKind::PolluxBoss {
            init_dr_bp: param_bp(raw, sp2, 4)?,
            fragrance_speed_bp: param_bp(raw, sp1, 1)?,
            pool_fill_team_hp_bp: param_bp(raw, sp1, 2)?,
            fragrance_hits_to_end,
            exit_heal_bp: param_bp(raw, sp1, 2)?,
            exit_self_dmg_bp: 1_500,
            thirst_dot_bp: param_bp(raw, sp2, 3)?,
            slumber_dr_bp: param_bp(raw, s05, 4)?,
            slumber_heal_threshold_bp: param_bp(raw, sp2, 1)?,
        },
        skills,
    }))
}

fn build_4064010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s2 = find_skill(raw, "406401002")?;
    let sp = find_skill(raw, "406401008")?;
    let s2_death_tough = u16::try_from(scaled_u32(
        s2.params.get(2).copied().unwrap_or(180.0) / 3.0,
        "skillParam",
        &raw.id,
    )?)
    .unwrap_or(60);
    let skills = build_4064010_skills(raw, s2_death_tough)?;
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Amphoreus(super::Ai::Titans(
            Ai::JudgeOfOblivion,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "4062010".into(),
            "4062010".into(),
            "4062010".into(),
            "4062010".into(),
        ],
        passive: EnemyPassiveKind::JudgeOfOblivionPassive {
            stance_layers: 4,
            unbroken_dr_bp: param_bp(raw, sp, 0)?,
            break_delay_bp: param_u16_bp(raw, sp, 1)?,
            broken_vuln_bp: param_bp(raw, sp, 2)?,
            break_self_dmg_bp: param_bp(raw, sp, 3)?,
            execution_death_toughness: s2_death_tough,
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
        Ai::Nikador => select_nikador(state, ctx, rng),
        Ai::Pollux => select_pollux(state, ctx, rng),
        Ai::JudgeOfOblivion => select_judge_of_oblivion(state, ctx, rng),
    }
}

fn select_nikador(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 曾为苍穹的雷枪
            }
            2 => {
                state.ai_flag = 3;
                Some(4) // Skill03 那战火漫无边际
            }
            3 => {
                state.ai_flag = 4;
                Some(6) // Skill04 那矛尖刺入天帷
            }
            4 => {
                state.ai_flag = 5;
                Some(8) // Skill05 不磨不灭的灾厄
            }
            _ => {
                state.ai_flag = 2;
                Some(2) // Skill02 劈断冥河的湍流
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(3) // Skill12 将生者掀入死水
            }
            2 => {
                state.ai_flag = 3;
                Some(5) // Skill13 点燃高山的坟堆
            }
            3 => {
                state.ai_flag = 4;
                Some(7) // Skill14 令昼与夜都焚毁
            }
            4 => {
                if ctx.has_more_actions {
                    state.ai_flag = 4;
                    Some(3) // Skill12 (wait for 2nd action to cast Skill05)
                } else {
                    state.ai_flag = 5;
                    Some(8) // Skill05 不磨不灭的灾厄
                }
            }
            5 => {
                state.ai_flag = 6;
                Some(9) // Skill06 千邦荡平，万军成灰
            }
            _ => {
                state.ai_flag = 1;
                Some(1) // Skill11 撕裂大地的脊髓
            }
        }
    }
}

fn select_pollux(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    let can_empower_arms = state.pollux_part_strong_turns == 0
        && state.pollux_blood_pool_bp > 1_000
        && ctx.living_own_summons > 0;
    if state.ai_flag == 100 {
        if state.boss_phase <= 1 {
            state.ai_flag = 255;
        } else {
            state.ai_flag = 7;
        }
        return Some(4); // Skill05 于痛苦的芬芳中死去
    }
    if state.boss_phase >= 2 && state.ai_flag == 7 {
        if state.pollux_blood_pool_bp > 0 {
            state.ai_flag = 255;
            return Some(5); // Skill06 死亡想要更多的死亡
        } else {
            state.ai_flag = 0;
            return Some(1); // Skill02 长眠者厚土安葬
        }
    }
    if state.ai_flag == 255 {
        state.ai_flag = 0;
        return Some(1); // Skill02 (fallback after Fragrance cycle)
    }
    match state.ai_flag {
        0 => {
            state.ai_flag = 1;
            if state.boss_phase >= 2 && can_empower_arms {
                Some(3) // Skill04 苦涩送来迟到的死讯
            } else {
                Some(0) // Skill01 沦殁者攫手挽留
            }
        }
        1 => {
            state.ai_flag = 2;
            Some(2) // Skill03 辞世者临别哀悼
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 长眠者厚土安葬
        }
        3 => {
            state.ai_flag = 4;
            if can_empower_arms {
                Some(3) // Skill04 苦涩送来迟到的死讯
            } else {
                Some(0) // Skill01 沦殁者攫手挽留
            }
        }
        4 => {
            state.ai_flag = 5;
            Some(2) // Skill03 辞世者临别哀悼
        }
        _ => {
            state.ai_flag = 0;
            Some(1) // Skill02 长眠者厚土安葬
        }
    }
}

fn select_judge_of_oblivion(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.boss_phase >= 2 && state.ai_flag == 4 {
        state.ai_flag = 5;
        return Some(6); // Skill07 罪血枭首
    }
    if state.judge_of_oblivion_charge01_turns > 0 {
        if state.judge_of_oblivion_attack_flag == 1 {
            state.judge_of_oblivion_attack_flag = 0;
            return Some(0); // Skill01 罪血嚼齿
        }
        if state.judge_of_oblivion_attack_flag == 2 {
            state.judge_of_oblivion_attack_flag = 0;
            return Some(3); // Skill04 罪血锯刑
        }
    }
    let can_summon = ctx.living_teammates.saturating_add(1) < 5;
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(2) // Skill03 罪血眈视
            }
            2 => {
                state.ai_flag = 3;
                if can_summon {
                    Some(1) // Skill02 执刑就位
                } else {
                    Some(4) // Skill05 罪血钳刑
                }
            }
            3 => {
                state.ai_flag = 4;
                if can_summon {
                    Some(1) // Skill02 执刑就位
                } else {
                    Some(4) // Skill05 罪血钳刑
                }
            }
            _ => {
                state.ai_flag = 1;
                Some(4) // Skill05 罪血钳刑
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(4) // Skill05 罪血钳刑
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 执刑就位
            }
            3 => {
                if ctx.has_more_actions {
                    state.ai_flag = 4;
                    Some(5) // Skill06 指名祸首
                } else {
                    state.ai_flag = 3;
                    Some(4) // Skill05 罪血钳刑
                }
            }
            5 => {
                state.ai_flag = 6;
                Some(2) // Skill03 罪血眈视
            }
            6 => {
                state.ai_flag = 7;
                if can_summon {
                    Some(1) // Skill02 执刑就位
                } else {
                    Some(4) // Skill05 罪血钳刑
                }
            }
            7 => {
                state.ai_flag = 8;
                if can_summon {
                    Some(1) // Skill02 执刑就位
                } else {
                    Some(4) // Skill05 罪血钳刑
                }
            }
            _ => {
                if ctx.has_more_actions {
                    state.ai_flag = 4;
                    Some(5) // Skill06 指名祸首
                } else {
                    state.ai_flag = 3;
                    Some(4) // Skill05 罪血钳刑
                }
            }
        }
    }
}

fn build_4014010_skills(raw: &RawEnemy) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s01 = find_skill(raw, "401401001")?;
    let s11 = find_skill(raw, "401401002")?;
    let s02 = find_skill(raw, "401401003")?;
    let s12 = find_skill(raw, "401401004")?;
    let s03 = find_skill(raw, "401401005")?;
    let s13 = find_skill(raw, "401401006")?;
    let s04 = find_skill(raw, "401401007")?;
    let s14 = find_skill(raw, "401401008")?;
    let s05 = find_skill(raw, "401401009")?;
    let s06 = find_skill(raw, "401401010")?;
    let titan_layers = u8::try_from(param_turns(raw, s05, 1)?).unwrap_or(12);
    let p1_bounces = u8::try_from(param_turns(raw, s04, 1)?).unwrap_or(5);
    let p2_bounces = u8::try_from(param_turns(raw, s04, 2)?).unwrap_or(10);
    let s04_mult = param_bp(raw, s04, 0)?;
    let s04_sp = sp_milli(raw, s04)?;
    let s14_sp = sp_milli(raw, s14)?;
    let s11_sp = sp_milli(raw, s11)?;
    Ok(vec![
        EnemySkillPlan {
            id: s01.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s01, 0)?,
                sp_hit_milli: sp_milli(raw, s01)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s11.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Imaginary,
                main_multiplier_bp: param_bp(raw, s11, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s11, 1)?,
                sp_hit_milli: s11_sp,
                adjacent_sp_hit_milli: s11_sp,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s02.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s02, 0)?,
                sp_hit_milli: sp_milli(raw, s02)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s12.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s12, 0)?,
                sp_hit_milli: sp_milli(raw, s12)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s03.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s03, 0)?,
                sp_hit_milli: sp_milli(raw, s03)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s13.id.clone(),
            action: EnemySkillAction::AllAttack {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s03, 1)?,
                sp_hit_milli: sp_milli(raw, s13)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s04.id.clone(),
            action: EnemySkillAction::BounceAttack {
                element: Element::Imaginary,
                primary_multiplier_bp: s04_mult,
                primary_sp_hit_milli: s04_sp,
                bounce_count: p1_bounces.saturating_sub(1),
                bounce_multiplier_bp: s04_mult,
                bounce_sp_hit_milli: s04_sp,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s14.id.clone(),
            action: EnemySkillAction::BounceAttack {
                element: Element::Imaginary,
                primary_multiplier_bp: s04_mult,
                primary_sp_hit_milli: s14_sp,
                bounce_count: p2_bounces.saturating_sub(1),
                bounce_multiplier_bp: s04_mult,
                bounce_sp_hit_milli: s14_sp,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s05.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(Skill::NikadorCalamity {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s05, 0)?,
                sp_hit_milli: sp_milli(raw, s05)?,
                titan_layers,
            })),
        },
        EnemySkillPlan {
            id: s06.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(
                Skill::NikadorSplitJudgment {
                    element: Element::Imaginary,
                    total_multiplier_bp: param_bp(raw, s06, 0)?,
                    sp_hit_milli: sp_milli(raw, s06)?,
                },
            )),
        },
    ])
}

fn build_4064010_skills(
    raw: &RawEnemy,
    s2_death_tough: u16,
) -> Result<Vec<EnemySkillPlan>, BattleError> {
    let s1 = find_skill(raw, "406401001")?;
    let s2 = find_skill(raw, "406401002")?;
    let s3 = find_skill(raw, "406401003")?;
    let s4 = find_skill(raw, "406401004")?;
    let s5 = find_skill(raw, "406401005")?;
    let s6 = find_skill(raw, "406401006")?;
    let s7 = find_skill(raw, "406401007")?;
    let s1_self_tough = u16::try_from(scaled_u32(
        s1.params.get(1).copied().unwrap_or(180.0) / 3.0,
        "skillParam",
        &raw.id,
    )?)
    .unwrap_or(60);
    let s2_count = u8::try_from(param_turns(raw, s2, 1)?).unwrap_or(2);
    let s4_self_tough = u16::try_from(scaled_u32(
        s4.params.get(1).copied().unwrap_or(180.0) / 3.0,
        "skillParam",
        &raw.id,
    )?)
    .unwrap_or(60);
    let corrosion_transfer_bp = param_bp(raw, s5, 1)?;
    let corrosion_heal_bp = param_bp(raw, s5, 2)?;
    let corrosion_strongth_bp = param_bp(raw, s5, 3)?;
    Ok(vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(Skill::JudgeOfOblivionBite {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                shield_self_toughness: s1_self_tough,
                corrosion_transfer_bp: 0,
                corrosion_heal_bp: 0,
                corrosion_strongth_bp: 0,
            })),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(
                Skill::JudgeOfOblivionSummon {
                    summon_count: s2_count,
                    death_toughness: s2_death_tough,
                },
            )),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(Skill::JudgeOfOblivionGaze {
                speed_bonus_bp: param_bp(raw, s3, 0)?,
                duration_turns: u8::try_from(param_turns(raw, s3, 2)?).unwrap_or(3),
            })),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(Skill::JudgeOfOblivionBite {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s4, 0)?,
                sp_hit_milli: sp_milli(raw, s4)?,
                shield_self_toughness: s4_self_tough,
                corrosion_transfer_bp,
                corrosion_heal_bp,
                corrosion_strongth_bp,
            })),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(
                Skill::JudgeOfOblivionPincers {
                    element: Element::Imaginary,
                    multiplier_bp: param_bp(raw, s5, 0)?,
                    sp_hit_milli: sp_milli(raw, s5)?,
                    corrosion_transfer_bp,
                    corrosion_heal_bp,
                    corrosion_strongth_bp,
                },
            )),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(Skill::JudgeOfOblivionIndict)),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::Amphoreus(super::Skill::Titans(
                Skill::JudgeOfOblivionBehead {
                    element: Element::Imaginary,
                    prime_multiplier_bp: param_bp(raw, s7, 0)?,
                    other_multiplier_bp: param_bp(raw, s7, 1)?,
                    sp_hit_milli: sp_milli(raw, s7)?,
                    sin_blood_dot_ratio_bp: param_bp(raw, s7, 2)?,
                },
            )),
        },
    ])
}
