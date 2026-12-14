//! Apocalyptic Shadow Penacony boss AI skill selection.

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
        Ai::Banacademic => Some(0), // Skill08 致博士：蕉学成果汇演
        Ai::Argenti => select_argenti(state, ctx),
        Ai::Sunday => select_sunday(state),
        Ai::Aventurine => select_aventurine(state),
    }
}

fn select_argenti(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    if state.as_argenti_stance == 0 {
        state.as_argenti_stance = 1;
    }
    match state.as_argenti_stance {
        1 => select_argenti_spear(state, ctx),
        2 => select_argenti_shield(state, ctx),
        _ => select_argenti_award(state, ctx),
    }
}

fn select_argenti_spear(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match state.ai_flag {
        1 | 9 => {
            state.ai_flag = 2;
            Some(3) // Skill11 枪之召唤
        }
        2 => {
            state.ai_flag = 11;
            Some(6) // Skill14 枪之横扫
        }
        11 => {
            state.ai_flag = 12;
            Some(if ctx.living_dark_team_count >= 5 {
                6
            } else {
                3
            })
        }
        12 => {
            state.ai_flag = 21;
            Some(0) // Skill01 虔诚
        }
        21 => {
            state.ai_flag = 22;
            Some(if ctx.living_dark_team_count >= 5 {
                6
            } else {
                3
            })
        }
        22 => {
            state.ai_flag = 31;
            Some(0) // Skill01 虔诚
        }
        _ => {
            state.ai_flag = 1;
            state.as_argenti_stance = if state.boss_phase >= 2 { 3 } else { 2 };
            Some(if ctx.living_dark_team_count <= 1 {
                0
            } else {
                10
            }) // Skill01 or Skill16 灵魂回收
        }
    }
}

fn select_argenti_shield(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(4) // Skill12 盾之召唤
        }
        2 => {
            state.ai_flag = 11;
            Some(7) // Skill15 盾之奉还
        }
        11 => {
            state.ai_flag = 12;
            Some(1) // Skill02 渐臻虔诚
        }
        12 => {
            state.ai_flag = 21;
            Some(2) // Skill05 纯美的勇气赞歌
        }
        21 => {
            state.ai_flag = 22;
            Some(1) // Skill02 渐臻虔诚
        }
        22 => {
            state.ai_flag = 31;
            Some(2) // Skill05 纯美的勇气赞歌
        }
        _ => {
            state.ai_flag = 9;
            state.as_argenti_stance = 1;
            Some(if ctx.living_dark_team_count <= 1 {
                0
            } else {
                10
            })
        }
    }
}

fn select_argenti_award(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(5) // Skill13 授勋云集
        }
        2 => {
            state.ai_flag = 3;
            Some(8) // Skill09 授勋之力
        }
        3 => {
            state.ai_flag = 31;
            Some(9) // Skill10 不可抵挡的命运
        }
        _ => {
            state.ai_flag = 1;
            state.as_argenti_stance = 2;
            Some(if ctx.living_dark_team_count <= 1 {
                0
            } else {
                10
            })
        }
    }
}

fn select_sunday(state: &mut EnemyRuntimeState) -> Option<usize> {
    if state.boss_phase >= 2 {
        return if state.aux_counter > 0 {
            Some(8) // Skill09 太初有道
        } else {
            state.aux_counter = 7;
            Some(9) // Skill10 太初有为
        };
    }
    let idx = match state.ai_flag {
        1 | 7 => 0,  // Skill01 幽雅的
        2 => 3,      // Skill04 变奏
        3 => 5,      // Skill05 于梦中起舞
        4 | 10 => 7, // Skill07 音域无垠
        5 | 11 => 1, // Skill02 庄严的
        6 | 12 => 2, // Skill03 在梦中的
        8 => 4,      // Skill042 转音
        9 => 6,      // Skill06 在雨中高歌
        _ => 0,
    };
    state.ai_flag = if state.ai_flag >= 12 {
        1
    } else {
        state.ai_flag + 1
    };
    Some(idx)
}

fn select_aventurine(state: &mut EnemyRuntimeState) -> Option<usize> {
    let phase2 = state.boss_phase >= 2;
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 押以重注
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 分散投资
        }
        3 => {
            state.ai_flag = 4;
            Some(2) // Skill03 收益抽成
        }
        4 => {
            state.ai_flag = 5;
            Some(if phase2 { 4 } else { 3 }) // Skill12 全部押进 / Skill11 开牌下注
        }
        5 => {
            state.ai_flag = 6;
            Some(if phase2 { 6 } else { 5 }) // Skill14 逢赌必输 / Skill13 孤注一掷
        }
        _ => {
            state.ai_flag = 1;
            Some(0) // Skill01 押以重注
        }
    }
}
