//! Amphoreus black-tide bosses AI selection (Flame Reaver, Anti-Creator, Irontomb, Zandar).

use crate::rng::Rng;

use super::super::super::runtime::{EnemyRuntimeState, EnemySelectContext};
use super::Ai;

pub(in crate::battle::enemy::amphoreus) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::FlameReaver => select_flame_reaver(state, ctx, rng),
        Ai::AntiCreatorCore => select_anti_creator_core(state, ctx, rng),
        Ai::IrontombPhantom => select_irontomb_phantom(state, ctx, rng),
        Ai::Zandar => select_zandar(state, ctx, rng),
    }
}

fn select_flame_reaver(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    let pick_alt = |st: &mut EnemyRuntimeState| -> usize {
        if st.flame_reaver_skill_flag == 1 {
            st.flame_reaver_skill_flag = 2;
            0 // Skill01 亡死的黑云
        } else {
            st.flame_reaver_skill_flag = 1;
            1 // Skill02 将尽的命数
        }
    };
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(pick_alt(state))
            }
            2 => {
                state.ai_flag = 3;
                Some(pick_alt(state))
            }
            3 => {
                if ctx.living_own_summons > 0 {
                    state.ai_flag = 4;
                    Some(2) // Skill03 相混的道途
                } else {
                    state.ai_flag = 2;
                    Some(pick_alt(state))
                }
            }
            4 => {
                state.ai_flag = 5;
                Some(3) // Skill06 幽冥的悼念
            }
            5 => {
                state.ai_flag = 6;
                Some(3) // Skill06 幽冥的悼念
            }
            _ => {
                state.ai_flag = 1;
                Some(4) // Skill05 却是必要的苦难
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(pick_alt(state))
            }
            2 => {
                state.ai_flag = 3;
                Some(2) // Skill03 相混的道途
            }
            3 => {
                state.ai_flag = 4;
                Some(3) // Skill06 幽冥的悼念
            }
            4 => {
                state.ai_flag = 5;
                Some(5) // Skill04 沉默的悲叹
            }
            _ => {
                state.ai_flag = 1;
                Some(6) // Skill07 莫因舍弃而哭泣
            }
        }
    }
}

fn select_anti_creator_core(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01
            }
            2 => {
                state.ai_flag = 3;
                if state.anti_creator_part01_charge {
                    Some(2) // Skill03 莫要臣服暴政
                } else {
                    Some(0) // Skill01
                }
            }
            3 => {
                state.ai_flag = 4;
                if state.anti_creator_part00_charge {
                    Some(3) // Skill04 莫要困毙洞中
                } else {
                    Some(0) // Skill01
                }
            }
            _ => {
                state.ai_flag = 2;
                Some(1) // Skill02
            }
        }
    } else if state.boss_phase == 2 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(1) // Skill02
            }
            2 => {
                state.ai_flag = 3;
                if state.anti_creator_part01_charge {
                    Some(4) // Skill05 神的冠冕将要粉碎
                } else {
                    Some(0) // Skill01
                }
            }
            3 => {
                state.ai_flag = 4;
                if state.anti_creator_part00_charge {
                    Some(5) // Skill06 灵的囚笼必遭焚毁
                } else {
                    Some(0) // Skill01
                }
            }
            _ => {
                state.ai_flag = 1;
                Some(0) // Skill01
            }
        }
    } else {
        match state.ai_flag {
            0 => {
                state.ai_flag = 1;
                if state.anti_creator_skill07_charging {
                    Some(7) // Skill08 烧尽神国，弃绝世界
                } else {
                    Some(1) // Skill02
                }
            }
            1 => {
                state.ai_flag = 2;
                Some(1) // Skill02
            }
            2 => {
                state.ai_flag = 3;
                if state.anti_creator_part01_charge {
                    Some(4) // Skill05
                } else {
                    Some(0) // Skill01
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(6) // Skill07 去反抗，去毁灭
            }
            4 => {
                state.ai_flag = 5;
                if state.anti_creator_skill07_charging {
                    Some(7) // Skill08
                } else {
                    Some(1) // Skill02
                }
            }
            5 => {
                state.ai_flag = 6;
                Some(1) // Skill02
            }
            6 => {
                state.ai_flag = 7;
                if state.anti_creator_part00_charge {
                    Some(5) // Skill06
                } else {
                    Some(0) // Skill01
                }
            }
            _ => {
                state.ai_flag = 0;
                Some(6) // Skill07
            }
        }
    }
}

fn select_irontomb_phantom(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.irontomb_linked_to_core {
        None
    } else {
        Some(0)
    }
}

fn select_zandar(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if !state.zandar_phase2 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 天球偏移论
            }
            2 => {
                state.ai_flag = 3;
                if ctx.living_teammates < 1 {
                    Some(3) // Skill04 虚数几何演绎法
                } else {
                    Some(1) // Skill02 潜能实现猜想
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(3) // Skill04 虚数几何演绎法
            }
            _ => {
                if ctx.has_more_actions {
                    state.ai_flag = 4;
                    Some(0) // Skill01 天球偏移论
                } else {
                    state.ai_flag = 1;
                    Some(2) // Skill03 智识的二律背反
                }
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(6) // Skill12 DEFRAG 生命优化
            }
            2 if ctx.has_more_actions => {
                state.ai_flag = 2;
                Some(8) // Skill14 FORMAT 故障空间
            }
            3 => {
                state.ai_flag = 4;
                Some(5) // Skill11 DEL 入侵变量
            }
            4 => {
                state.ai_flag = 5;
                Some(8) // Skill14 FORMAT 故障空间
            }
            5 => {
                state.ai_flag = 6;
                Some(5) // Skill11 DEL 入侵变量
            }
            _ => {
                state.ai_flag = 3;
                Some(7) // Skill13 创生&&毁灭
            }
        }
    }
}
