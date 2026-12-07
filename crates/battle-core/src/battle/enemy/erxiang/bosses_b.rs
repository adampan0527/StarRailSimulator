//! Erxiang bosses (EvilLotus, Apoli, Guiji): kit construction and AI.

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
    EvilLotus,
    Apoli,
    Guiji,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    EvilLotusSpikeSingle {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    EvilLotusDrainAoe {
        drain_max_hp_bp: u32,
        boss_heal_max_hp_bp: u32,
        sp_hit_milli: u32,
    },
    EvilLotusScatterPetals {
        multiplier_bp: u32,
        puppet_threshold: u8,
        init_stacks: u8,
        turn_start_stacks: u8,
        target_count: u8,
        crit_punchline_chance_bp: u32,
        severance_crit_dmg_bp: u32,
        severance_turns: u32,
        puppet_turns: u8,
        sp_hit_milli: u32,
    },
    EvilLotusCharge,
    EvilLotusEmbraceAoe {
        multiplier_bp: u32,
        puppet_turns: u8,
        sp_hit_milli: u32,
    },
    ApoliHuntMark {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        decay_threshold: u8,
        phantom_turns: u8,
    },
    ApoliHungerRoar {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ApoliMacroEcosystem {
        dmg_bonus_bp: u32,
        dmg_turns: u32,
        heal_ratio_bp: u32,
        max_stacks: u8,
    },
    ApoliAllInMe {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hp_drain_bp: u32,
    },
    ApoliPhase1Ritual,
    GuijiFarceAoe {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    GuijiMockingGaze {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    GuijiSetupPunchline {
        total_stacks: u8,
        sp_hit_milli: u32,
    },
    GuijiDetonatePunchline {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        stun_chance_bp: u32,
        hp_drain_bp: u32,
    },
    GuijiFateGamble,
    GuijiExistenceOrb {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        stun_chance_bp: u32,
    },
    GuijiShowtimeUltimate {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hp_drain_bp: u32,
    },
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "5024010" => build_5024010(raw),
        "5034010" => build_5034010(raw),
        "8015030" => build_8015030(raw),
        _ => Ok(None),
    }
}

fn build_5024010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "502401001")?; // 空裂刺蕊 params=[4], spHit=15
    let s3 = find_skill(raw, "502401003")?; // 凶梦汲取 params=[0.2, 0.005], spHit=10
    let s4 = find_skill(raw, "502401004")?; // 邪愿散华 params=[2, 6, 3, 2, 2, 0.25, 0.75, 0.8, 2, 2], spHit=10
    let s5 = find_skill(raw, "502401005")?; // 待放 params=[]
    let s6 = find_skill(raw, "502401006")?; // 极乐之拥 params=[6, 1, 2, 2, 0.1, 10], spHit=20
    let sp = find_skill(raw, "502401007")?; // 笑止 params=[6, 0.2, 5, 0.1, 10, 2]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::EvilLotusSpikeSingle {
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::EvilLotusDrainAoe {
                drain_max_hp_bp: param_bp(raw, s3, 0)?,
                boss_heal_max_hp_bp: param_bp(raw, s3, 1)?,
                sp_hit_milli: sp_milli(raw, s3)?,
            })),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(
                Skill::EvilLotusScatterPetals {
                    multiplier_bp: param_bp(raw, s4, 0)?,
                    puppet_threshold: u8::try_from(param_turns(raw, s4, 1)?).unwrap_or(6),
                    init_stacks: u8::try_from(param_turns(raw, s4, 2)?).unwrap_or(3),
                    turn_start_stacks: u8::try_from(param_turns(raw, s4, 3)?).unwrap_or(2),
                    target_count: u8::try_from(param_turns(raw, s4, 4)?).unwrap_or(2),
                    crit_punchline_chance_bp: param_bp(raw, s4, 5)?,
                    severance_crit_dmg_bp: param_bp(raw, s4, 7)?,
                    severance_turns: param_turns(raw, s4, 8)?,
                    puppet_turns: u8::try_from(param_turns(raw, s4, 9)?).unwrap_or(2),
                    sp_hit_milli: sp_milli(raw, s4)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::EvilLotusCharge)),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::EvilLotusEmbraceAoe {
                multiplier_bp: param_bp(raw, s6, 0)?,
                puppet_turns: u8::try_from(param_turns(raw, s6, 2)?).unwrap_or(2),
                sp_hit_milli: sp_milli(raw, s6)?,
            })),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::BossesB(
            Ai::EvilLotus,
        ))),
        actions_per_turn: 2,
        summon_specs: vec![
            "5022010".into(),
            "5022010".into(),
            "5022010".into(),
            "5022010".into(),
        ],
        passive: EnemyPassiveKind::EvilLotusLaughStop {
            defeat_threshold: u8::try_from(param_turns(raw, sp, 0)?).unwrap_or(6),
            vuln_bp: param_bp(raw, sp, 1)?,
            vuln_turns: param_turns(raw, sp, 5)?,
            bud_death_punchline: param_turns(raw, sp, 2)?,
            smile_dmg_per_stack_bp: param_bp(raw, sp, 3)?,
            smile_max_stacks: u8::try_from(param_turns(raw, sp, 4)?).unwrap_or(10),
        },
        skills,
    }))
}

fn build_5034010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    // 5034010 堕神之血•亚婆离 (Monster_W5_Fallen_00): 2-phase Boss, summons 5032010 狂兽的胚芽.
    let s1 = find_skill(raw, "503401001")?; // 猎食标记 params=[5], spHit=10
    let s2 = find_skill(raw, "503401002")?; // 饥饿的鸣响 params=[1.8], spHit=10
    let s3 = find_skill(raw, "503401003")?; // 宏观生态系统 params=[0.1, 2, 0.04, 5]
    let s4 = find_skill(raw, "503401004")?; // 万物于我之中 params=[5, 0.1], spHit=20
    let p1 = find_skill(raw, "503401005")?; // 集群连带应激 params=[0.08, 0.7, ..., 66]
    let p2 = find_skill(raw, "503401006")?; // 兽瞳百相 params=[0.7, ..., 1, 0.5, ..., 40]
    let p3 = find_skill(raw, "503401007")?; // 胎儿之梦 params=[3, 2, 3, 0.02]
    let p4 = find_skill(raw, "503401008")?; // 血脑屏障 params=[0.3, 0.2, 0.98, 1]
    let decay_threshold = u8::try_from(param_turns(raw, p3, 0)?).unwrap_or(3);
    let phantom_turns = u8::try_from(param_turns(raw, p3, 1)?).unwrap_or(2);
    let s3_max_stacks = u8::try_from(param_turns(raw, s3, 3)?).unwrap_or(5);
    let phase1_mitosis_speed = param_turns(raw, p1, 9)?.max(1);
    let phase2_mitosis_speed = param_turns(raw, p2, 9)?.max(1);
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::ApoliHuntMark {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                decay_threshold,
                phantom_turns,
            })),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::ApoliHungerRoar {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::ApoliMacroEcosystem {
                dmg_bonus_bp: param_bp(raw, s3, 0)?,
                dmg_turns: param_turns(raw, s3, 1)?,
                heal_ratio_bp: param_bp(raw, s3, 2)?,
                max_stacks: s3_max_stacks,
            })),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::ApoliAllInMe {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s4, 0)?,
                sp_hit_milli: sp_milli(raw, s4)?,
                hp_drain_bp: param_bp(raw, s4, 1)?,
            })),
        },
        EnemySkillPlan {
            id: "503401005_ritual".into(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::ApoliPhase1Ritual)),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::BossesB(Ai::Apoli))),
        actions_per_turn: 2,
        summon_specs: vec![
            "5032010".into(),
            "5032010".into(),
            "5032010".into(),
            "5032010".into(),
        ],
        passive: EnemyPassiveKind::ApoliFallenBlood {
            phase1_hit_advance_bp: param_bp(raw, p1, 0)?,
            barrier_hp_threshold_bp: param_bp(raw, p1, 1)?,
            barrier_dr_bp: param_bp(raw, p4, 2)?,
            barrier_speed_bp: param_bp(raw, p2, 5)?,
            barrier_break_dmg_bp: param_bp(raw, p4, 0)?,
            instability_per_charge_bp: param_bp(raw, p4, 1)?,
            sprout_death_hp_loss_bp: param_bp(raw, p3, 3)?,
            eye_trigger_count: 3,
            ultimate_multiplier_bp: param_bp(raw, s4, 0)?,
            ultimate_sp_hit_milli: sp_milli(raw, s4)?,
            ultimate_hp_drain_bp: param_bp(raw, s4, 1)?,
            phase1_mitosis_speed,
            phase2_mitosis_speed,
        },
        skills,
    }))
}

fn build_8015030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    // 8015030 万色返空主，归寂 (Monster_W5_AsatPramad_00): 3-phase Boss, summons 8012040 喜剧学家.
    let s1 = find_skill(raw, "801503001")?; // 存在的闹剧 params=[2.5], spHit=10
    let s2 = find_skill(raw, "801503002")?; // 讥讽的目光 params=[3.5], spHit=10
    let s1p3 = find_skill(raw, "801503003")?; // 虚无的愉悦 params=[2.5], spHit=10
    let s2p3 = find_skill(raw, "801503004")?; // 三重的蔑视 params=[3.5], spHit=10
    let s3 = find_skill(raw, "801503005")?; // 埋梗时刻 params=[3, 0.15, 5, 0.6, 0, 0], spHit=10
    let s4 = find_skill(raw, "801503006")?; // 爆梗狂欢 params=[5.6], spHit=10
    let s5 = find_skill(raw, "801503007")?; // 收束命运的博弈 params=[]
    let s6 = find_skill(raw, "801503008")?; // 清除存在的球戏 params=[3, 0.6], spHit=10
    let s7 = find_skill(raw, "801503009")?; // 愿此行终抵毁灭 params=[5.6], spHit=20
    let s8 = find_skill(raw, "801503010")?; // 令欢愉终归死寂 params=[5.6, 0.35], spHit=20
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::GuijiFarceAoe {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
            })),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::GuijiMockingGaze {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
            })),
        },
        EnemySkillPlan {
            id: s1p3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::GuijiFarceAoe {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s1p3, 0)?,
                sp_hit_milli: sp_milli(raw, s1p3)?,
            })),
        },
        EnemySkillPlan {
            id: s2p3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::GuijiFarceAoe {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s2p3, 0)?,
                sp_hit_milli: sp_milli(raw, s2p3)?,
            })),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::GuijiSetupPunchline {
                total_stacks: 4,
                sp_hit_milli: sp_milli(raw, s3)?,
            })),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(
                Skill::GuijiDetonatePunchline {
                    element: Element::Quantum,
                    multiplier_bp: param_bp(raw, s4, 0)?,
                    sp_hit_milli: sp_milli(raw, s4)?,
                    stun_chance_bp: param_bp(raw, s3, 3)?,
                    hp_drain_bp: param_bp(raw, s3, 1)?,
                },
            )),
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::GuijiFateGamble)),
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(Skill::GuijiExistenceOrb {
                element: Element::Imaginary,
                multiplier_bp: param_bp(raw, s6, 0)?,
                sp_hit_milli: sp_milli(raw, s6)?,
                stun_chance_bp: param_bp(raw, s6, 1)?,
            })),
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(
                Skill::GuijiShowtimeUltimate {
                    element: Element::Quantum,
                    multiplier_bp: param_bp(raw, s7, 0)?,
                    sp_hit_milli: sp_milli(raw, s7)?,
                    hp_drain_bp: 0,
                },
            )),
        },
        EnemySkillPlan {
            id: s8.id.clone(),
            action: EnemySkillAction::Erxiang(super::Skill::BossesB(
                Skill::GuijiShowtimeUltimate {
                    element: Element::Quantum,
                    multiplier_bp: param_bp(raw, s8, 0)?,
                    sp_hit_milli: sp_milli(raw, s8)?,
                    hp_drain_bp: param_bp(raw, s8, 1)?,
                },
            )),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Erxiang(super::Ai::BossesB(Ai::Guiji))),
        actions_per_turn: 2,
        summon_specs: vec![
            "8012040".into(),
            "8012040".into(),
            "8012040".into(),
            "8012040".into(),
        ],
        passive: EnemyPassiveKind::GuijiAsatPramad {
            showtime_p2_multiplier_bp: param_bp(raw, s7, 0)?,
            showtime_p3_multiplier_bp: param_bp(raw, s8, 0)?,
            showtime_p3_hp_drain_bp: param_bp(raw, s8, 1)?,
            showtime_sp_hit_milli: sp_milli(raw, s7)?,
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
        Ai::EvilLotus => select_evil_lotus(state, ctx, rng),
        Ai::Apoli => select_apoli(state, ctx, rng),
        Ai::Guiji => select_guiji(state, ctx, rng),
    }
}

fn select_evil_lotus(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    // 5024010 极乐颠倒•邪愿莲华主 (Monster_W5_Ripper_00_AI):
    // 2-phase Boss, 2 actions/turn (OneMore).
    // Skills: 0=Skill01 空裂刺蕊, 1=Skill03 凶梦汲取, 2=Skill04 邪愿散华,
    // 3=Skill05 待放, 4=Skill06 极乐之拥.
    let drain_or_spike = if ctx.evil_lotus_any_ally_happy_or_puppet {
        1 // Skill03 凶梦汲取
    } else {
        0 // Skill01 空裂刺蕊
    };
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(drain_or_spike)
            }
            2 => {
                state.ai_flag = 3;
                Some(2) // Skill04 邪愿散华
            }
            3 => {
                state.ai_flag = 4;
                Some(drain_or_spike)
            }
            _ => {
                state.ai_flag = 1;
                Some(0) // Skill01 空裂刺蕊
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(drain_or_spike)
            }
            2 => {
                state.ai_flag = 3;
                Some(2) // Skill04 邪愿散华
            }
            3 => {
                state.ai_flag = 4;
                Some(drain_or_spike)
            }
            4 => {
                if ctx.has_more_actions {
                    Some(0) // Skill01 空裂刺蕊
                } else {
                    state.ai_flag = 5;
                    Some(3) // Skill05 待放 (Charge + Weakness Lock)
                }
            }
            5 => {
                state.ai_flag = 1;
                Some(4) // Skill06 极乐之拥
            }
            _ => {
                state.ai_flag = 1;
                Some(drain_or_spike)
            }
        }
    }
}

fn select_apoli(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.boss_phase <= 1 {
        return Some(4); // Skill05 (Phase 1 Ritual)
    }
    let has_target = ctx.living_allies > 0;
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            if has_target { Some(0) } else { Some(1) }
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 饥饿的鸣响
        }
        3 => {
            state.ai_flag = 1;
            if ctx.living_own_summons > 0 {
                Some(2) // Skill03 宏观生态系统
            } else if ctx.has_more_actions {
                Some(1) // Skill02 饥饿的鸣响
            } else if has_target {
                Some(0) // Skill01 猎食标记
            } else {
                Some(1)
            }
        }
        4 => {
            state.ai_flag = 1;
            if has_target { Some(0) } else { Some(1) }
        }
        _ => {
            state.ai_flag = 1;
            Some(3) // Skill04 万物于我之中
        }
    }
}

fn select_guiji(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 存在的闹剧
            }
            2 => {
                state.ai_flag = 3;
                Some(4) // Skill03 埋梗时刻
            }
            3 => {
                state.ai_flag = 4;
                Some(5) // Skill04 爆梗狂欢
            }
            _ => {
                state.ai_flag = 1;
                Some(1) // Skill02 讥讽的目光
            }
        }
    } else if state.boss_phase == 2 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(1) // Skill02 讥讽的目光
            }
            2 => {
                state.ai_flag = 3;
                Some(4) // Skill03 埋梗时刻
            }
            3 => {
                state.ai_flag = 4;
                Some(1) // Skill02 讥讽的目光
            }
            4 => {
                state.ai_flag = 5;
                Some(6) // Skill05 收束命运的博弈
            }
            5 => {
                state.ai_flag = 6;
                Some(5) // Skill04 爆梗狂欢
            }
            6 => {
                state.ai_flag = 7;
                Some(0) // Skill01 存在的闹剧
            }
            7 => {
                state.ai_flag = 8;
                Some(0) // Skill01 存在的闹剧
            }
            _ => {
                state.ai_flag = 1;
                Some(6) // Skill05 收束命运的博弈
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(2) // Skill01P3 虚无的愉悦
            }
            2 => {
                state.ai_flag = 3;
                Some(7) // Skill06 清除存在的球戏
            }
            3 => {
                state.ai_flag = 4;
                Some(3) // Skill02P3 三重的蔑视
            }
            _ => {
                state.ai_flag = 1;
                Some(7) // Skill06 清除存在的球戏
            }
        }
    }
}
