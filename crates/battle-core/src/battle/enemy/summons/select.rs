//! AI skill selection for summoned enemy parts and synthetic summons.
//! Keeps summon selection helpers under the function length limit.

use crate::rng::Rng;

use super::super::{
    EliteAiKind,
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

pub(in crate::battle::enemy) fn select_summon_skill(
    kind: EliteAiKind,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match kind {
        EliteAiKind::W5Guardian => select_w5_guardian(state, ctx, rng),
        EliteAiKind::SvarogArm => select_svarog_arm(state, ctx, rng),
        EliteAiKind::XuanluYellowTwig => select_xuanlu_yellow_twig(state, ctx, rng),
        EliteAiKind::XuanluFruitTwig => select_xuanlu_fruit_twig(state, ctx, rng),
        EliteAiKind::DeathTomb => select_death_tomb(state, ctx, rng),
        EliteAiKind::AquilaPart => select_aquila_part(state, ctx, rng),
        EliteAiKind::AquilaCrow => select_aquila_crow(state, ctx, rng),
        EliteAiKind::FlameReaverVessel => select_flame_reaver_vessel(state, ctx, rng),
        EliteAiKind::AntiCreatorPartMythos => select_anti_creator_part_mythos(state, ctx, rng),
        EliteAiKind::AntiCreatorPartLogos => select_anti_creator_part_logos(state, ctx, rng),
        EliteAiKind::PolluxArm => select_pollux_arm(state, ctx, rng),
        EliteAiKind::SparkleConOutputNode => select_sparkle_con_output_node(state, ctx, rng),
        EliteAiKind::SparkleConAssistant => select_sparkle_con_assistant(state, ctx, rng),
        EliteAiKind::PomPomKingEnemyNanny => select_pom_pom_king_enemy_nanny(state, ctx, rng),
        EliteAiKind::EvilLotusBud => select_evil_lotus_bud(state, ctx, rng),
        EliteAiKind::AsDoomsdayRightHand => select_as_doomsday_right_hand(state, ctx, rng),
        EliteAiKind::AsDoomsdayLeftHand => select_as_doomsday_left_hand(state, ctx, rng),
        EliteAiKind::AsDoomsdayEngine => select_as_doomsday_engine(state, ctx, rng),
        EliteAiKind::AsStarcrusherGnawSting => select_as_starcrusher_gnaw_sting(state, ctx, rng),
        EliteAiKind::AsStarcrusherLesserSting => {
            select_as_starcrusher_lesser_sting(state, ctx, rng)
        }
        EliteAiKind::AsCocoliaGepard => select_as_cocolia_gepard(state, ctx, rng),
        EliteAiKind::AsCocoliaIceEdge => select_as_cocolia_ice_edge(state, ctx, rng),
        _ => None,
    }
}

fn select_w5_guardian(
    _state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    Some(0)
}

fn select_svarog_arm(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.ai_flag {
        1 => {
            if state.aux_flag
                && ctx.living_allies > 1
                && !ctx.any_ally_captured_by_svarog
                && !ctx.svarog_summoner_disabled
            {
                state.aux_flag = false;
                Some(1) // Skill03 巨掌之间
            } else if state.svarog_captured_ally.is_some() {
                Some(2) // Skill04 失能电场
            } else {
                Some(0) // Skill02 等待指令
            }
        }
        2 => {
            if ctx.svarog_summoner_disabled {
                Some(0) // Skill02 等待指令
            } else {
                state.ai_flag = 3;
                Some(4) // Skill06 过载警告
            }
        }
        _ => {
            if ctx.svarog_summoner_disabled {
                Some(0) // Skill02 等待指令
            } else {
                Some(3) // Skill05 控场起爆
            }
        }
    }
}

fn select_xuanlu_yellow_twig(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.ai_flag == 1 {
        state.ai_flag = 2;
        Some(1) // Skill02 反击姿态
    } else if !ctx.xuanlu_boss_has_atk_buff {
        Some(0) // Skill01 +20% ATK Buff
    } else {
        Some(2) // Skill03 雷击
    }
}

fn select_xuanlu_fruit_twig(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.ai_flag == 1 {
        state.ai_flag = 2;
        Some(0)
    } else {
        Some(1)
    }
}

fn select_death_tomb(
    _state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    Some(0)
}

fn select_aquila_part(
    _state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    Some(0)
}

fn select_aquila_crow(
    _state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    Some(0)
}

fn select_flame_reaver_vessel(
    _state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    Some(0)
}

fn select_anti_creator_part_mythos(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.anti_creator_part_broken {
        if state.boss_phase >= 2 {
            return Some(4);
        }
        return None;
    }
    let use_charge = state.ai_flag.is_multiple_of(2);
    state.ai_flag = if use_charge { 1 } else { 2 };
    if state.boss_phase <= 1 {
        Some(if use_charge { 1 } else { 0 })
    } else {
        Some(if use_charge { 3 } else { 2 })
    }
}

fn select_anti_creator_part_logos(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.anti_creator_part_broken {
        if state.boss_phase >= 2 {
            return Some(5);
        }
        return None;
    }
    if state.boss_phase <= 1 {
        let use_charge = state.ai_flag.is_multiple_of(2);
        state.ai_flag = if use_charge { 1 } else { 2 };
        Some(if use_charge { 1 } else { 0 })
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(2) // Skill03 抹除谬误虚妄
            }
            2 => {
                state.ai_flag = 3;
                Some(4) // Skill022 一场愚者的忤逆
            }
            _ => {
                state.ai_flag = 1;
                Some(3) // Skill04 大破大立
            }
        }
    }
}

fn select_pollux_arm(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.pollux_arm_empowered_turns > 0 {
        state.pollux_arm_empowered_turns = state.pollux_arm_empowered_turns.saturating_sub(1);
        Some(1) // Skill02 死者不应躲避
    } else {
        Some(0) // Skill01 生者不应逃离
    }
}

fn select_sparkle_con_output_node(
    _state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    Some(0)
}

fn select_sparkle_con_assistant(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    let idx = usize::from(state.ai_flag % 2);
    state.ai_flag = state.ai_flag.wrapping_add(1);
    Some(idx)
}

fn select_pom_pom_king_enemy_nanny(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    let idx = usize::from(state.ai_flag % 2);
    state.ai_flag = state.ai_flag.wrapping_add(1);
    Some(idx)
}

fn select_evil_lotus_bud(
    _state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    Some(0) // 502201001 初绽
    // 5034010 堕神之血•亚婆离 (Monster_W5_Fallen_00_AI):
    // Phase 1: AIFlag=1 -> Skill05 (Ritual);
    // Phase 2+:
    //   AIFlag=1 -> AIFlag=2, (has non-phantom ally ? Skill01 : Skill02)
    //   AIFlag=2 -> AIFlag=3, Skill02
    //   AIFlag=3 -> AIFlag=1, (has living sprout ? Skill03 : (has_more_actions ? Skill02 : (has non-phantom ally ? Skill01 : Skill02)))
    //   AIFlag=4 -> AIFlag=1, (has non-phantom ally ? Skill01 : Skill02)
    //   AIFlag=5 -> AIFlag=1, Skill04
    // 8015030 万色返空主，归寂 (Monster_W5_AsatPramad_00_AI):
    // Phase 1: 1->2 Skill01; 2->3 Skill03; 3->4 Skill04; 4->1 Skill02.
    // Phase 2: 1->2 Skill02; 2->3 Skill03; 3->4 Skill02; 4->5 Skill05;
    //          5->6 Skill04; 6->7 Skill01; 7->8 Skill01; 8->1 Skill05.
    // Phase 3: 1->2 Skill01P3; 2->3 Skill06; 3->4 Skill02P3; 4->1 Skill06.
    // 2035012 业火焚心的影将军 (Monster_W2_Feixiao_00_AI_IF):
    // skills: 0=Skill01(枪刃•剑牙), 1=Skill02(巨钺•铁爪), 2=Skill03(束身天除)
}

fn select_as_doomsday_right_hand(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.as_doomsday_enhance_level {
        0 => Some(0),
        1 => Some(1),
        _ => Some(2),
    }
}

fn select_as_doomsday_left_hand(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match state.as_doomsday_enhance_level {
        0 => Some(0),
        1 => Some(1),
        _ => Some(2),
    }
}

fn select_as_doomsday_engine(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.as_doomsday_charged {
        state.as_doomsday_charged = false;
        return Some(5); // Skill12 末日临空
    }
    let flag = state.ai_flag;
    if state.boss_phase >= 2 {
        match flag {
            1 => {
                state.ai_flag = 2;
                Some(2) // Skill09 引擎升变
            }
            2 => {
                state.ai_flag = 3;
                state.as_doomsday_charged = true;
                Some(4) // Skill11 灾虐前兆
            }
            _ => {
                state.ai_flag = 1;
                Some(7) // Skill14 群集感染
            }
        }
    } else {
        match flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill07 虚明裂变
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill08 灾厄侵袭
            }
            3 => {
                state.ai_flag = 4;
                Some(6) // Skill13 末日诅咒
            }
            _ => {
                state.ai_flag = 1;
                Some(3) // Skill10 顺逆湮灭
            }
        }
    }
}

fn select_as_starcrusher_gnaw_sting(
    _state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    Some(0)
}

fn select_as_starcrusher_lesser_sting(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.aux_flag {
        state.aux_flag = false;
        Some(1)
    } else {
        state.aux_flag = true;
        Some(0)
    }
}

fn select_as_cocolia_gepard(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    let flag = state.ai_flag;
    match flag {
        1 => {
            state.ai_flag = 2;
            Some(0)
        }
        2 => {
            state.ai_flag = 3;
            Some(2)
        }
        3 => {
            state.ai_flag = 4;
            Some(3)
        }
        _ => {
            state.ai_flag = 1;
            Some(1)
        }
    }
}

fn select_as_cocolia_ice_edge(
    _state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    Some(0)
}
