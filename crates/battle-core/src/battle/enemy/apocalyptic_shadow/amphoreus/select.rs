//! Apocalyptic Shadow Amphoreus boss AI skill selection.

use crate::rng::Rng;

use super::super::super::runtime::{EnemyRuntimeState, EnemySelectContext};
use super::Ai;

pub(in crate::battle::enemy::apocalyptic_shadow) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::Nikador => select_nikador(state),
        Ai::Pollux => select_pollux(state, ctx),
        Ai::FlameReaver => select_flame_reaver(state, ctx),
        Ai::JudgeOfOblivion => select_judge(state, ctx),
    }
}

fn select_nikador(state: &mut EnemyRuntimeState) -> Option<usize> {
    let idx = match state.ai_flag {
        1 => 1, // Skill02
        2 => 2, // Skill03
        3 => 3, // Skill04
        4 => 4, // Skill05
        5 => 5, // Skill06
        _ => 0, // Skill01
    };
    state.ai_flag = if state.ai_flag >= 6 {
        1
    } else {
        state.ai_flag + 1
    };
    Some(idx)
}

fn select_pollux(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    if ctx.has_more_actions {
        if state.enhanced_state && !state.aux_flag {
            state.aux_flag = true;
            return Some(3); // Skill04 recover arms
        }
        state.aux_flag = false;
        return Some(0); // Skill01 single
    }
    if state.boss_phase >= 2 && state.enhanced_state && state.ai_flag == 3 {
        state.ai_flag = 1;
        return Some(4); // Skill06 lethal decay AoE
    }
    if state.ai_flag == 1 {
        state.ai_flag = 2;
        Some(2) // Skill03 decay AoE
    } else {
        state.ai_flag = if state.boss_phase >= 2 && state.enhanced_state {
            3
        } else {
            1
        };
        Some(1) // Skill02 shared AoE
    }
}

fn select_flame_reaver(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    if state.enhanced_state {
        let p2 = state.boss_phase >= 2;
        return if state.ai_flag == 1 {
            state.ai_flag = 2;
            Some(if p2 { 6 } else { 5 }) // Skill04 / Skill031 charge
        } else {
            state.ai_flag = 1;
            Some(if p2 { 8 } else { 7 }) // Skill07 / Skill05 calamity ultimate
        };
    }
    match state.ai_flag {
        1 | 2 => {
            state.ai_flag += 1;
            let use_s1 = state.flame_reaver_skill_flag == 1;
            state.flame_reaver_skill_flag = if use_s1 { 2 } else { 1 };
            Some(if use_s1 { 0 } else { 1 })
        }
        3 => {
            if ctx.living_own_summons > 0 {
                state.ai_flag = 4;
                Some(2) // Skill03 enhance vessels
            } else {
                state.ai_flag = 2;
                Some(0)
            }
        }
        4 | 5 => {
            state.ai_flag += 1;
            Some(3) // Skill06 co-attack & absorb
        }
        _ => {
            state.ai_flag = 1;
            Some(4) // Skill08 shackle break
        }
    }
}

fn select_judge(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(2) // Skill03 target lock
            }
            2 => {
                state.ai_flag = 3;
                Some(if ctx.living_own_summons < 2 { 1 } else { 0 })
            }
            3 => {
                state.ai_flag = 4;
                Some(3) // Skill04 saw strike
            }
            _ => {
                state.ai_flag = 1;
                Some(4) // Skill05 AoE
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(4) // Skill05 AoE
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 summon pheasants
            }
            3 => {
                state.ai_flag = 4;
                Some(5) // Skill06 charge behead
            }
            _ => {
                state.ai_flag = 1;
                Some(6) // Skill07 behead ultimate
            }
        }
    }
}
