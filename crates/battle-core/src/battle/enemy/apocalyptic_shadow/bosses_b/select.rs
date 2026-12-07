//! Apocalyptic Shadow bosses_b AI selection (Immortal, Hoolay, Feixiao, Instigator).

use crate::rng::Rng;

use super::super::super::runtime::{EnemyRuntimeState, EnemySelectContext};
use super::Ai;

pub(in crate::battle::enemy::apocalyptic_shadow) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::Immortal => select_immortal(state, ctx, rng),
        Ai::Hoolay => select_hoolay(state, ctx, rng),
        Ai::Feixiao => select_feixiao(state, ctx, rng),
        Ai::Instigator => select_instigator(state, ctx, rng),
    }
}

fn select_immortal(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.boss_phase >= 2 && state.as_immortal_can_use_ultra {
        state.as_immortal_can_use_ultra = false;
        state.as_immortal_ultra_charge = 0;
        return Some(3); // Skill08 斑龙触
    }
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill05 呦鸣
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill06 绾风
        }
        3 => {
            state.ai_flag = 4;
            Some(0) // Skill05 呦鸣
        }
        4 => {
            state.ai_flag = 5;
            Some(2) // Skill07 蕉覆
        }
        5 => {
            state.ai_flag = 6;
            Some(1) // Skill06 绾风
        }
        _ => {
            state.ai_flag = 1;
            Some(4) // Skill09 回生
        }
    }
}

fn select_hoolay(
    state: &mut EnemyRuntimeState,
    _ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.ai_flag == 0 {
        state.ai_flag = 2;
        return Some(5); // Skill08 孤战
    }
    if !state.moon_rage {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                if state.boss_phase <= 1 {
                    Some(1) // Skill02 斩铁成爪
                } else {
                    Some(3) // Skill04 裂地三舍，寸草不留
                }
            }
            2 => {
                state.ai_flag = 3;
                Some(2) // Skill03 雷动风咆，摧枯灭朽
            }
            3 => {
                state.ai_flag = 4;
                if state.boss_phase <= 1 {
                    Some(0) // Skill01 碎剑为牙
                } else {
                    Some(3) // Skill04 裂地三舍，寸草不留
                }
            }
            _ => {
                state.ai_flag = 1;
                Some(2) // Skill03 雷动风咆，摧枯灭朽
            }
        }
    } else {
        match state.ai_flag {
            2 => {
                state.ai_flag = 3;
                Some(0) // Skill01 碎剑为牙
            }
            3 => {
                state.ai_flag = 4;
                Some(1) // Skill02 斩铁成爪
            }
            4 => {
                state.ai_flag = 1;
                if state.boss_phase <= 1 {
                    Some(4) // Skill05 贪狼逐驰，血色临照
                } else {
                    Some(2) // Skill03 雷动风咆，摧枯灭朽
                }
            }
            5 => {
                state.ai_flag = 1;
                Some(4) // Skill05 贪狼逐驰，血色临照
            }
            _ => {
                if state.boss_phase <= 1 {
                    state.ai_flag = 2;
                    Some(2) // Skill03 雷动风咆，摧枯灭朽
                } else {
                    state.ai_flag = 5;
                    Some(0) // Skill01 碎剑为牙
                }
            }
        }
    }
}

fn select_feixiao(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.boss_phase <= 1 {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                if state.as_feixiao_skill09_prepare {
                    Some(5) // Skill09 蚀心厉咒
                } else {
                    Some(0) // Skill01 枪刃•剑牙
                }
            }
            2 => {
                state.ai_flag = 3;
                Some(2) // Skill03 束身天除
            }
            3 => {
                state.ai_flag = 4;
                if state.as_feixiao_skill09_prepare {
                    Some(5) // Skill09 蚀心厉咒
                } else {
                    Some(0) // Skill01 枪刃•剑牙
                }
            }
            _ => {
                state.ai_flag = 1;
                Some(1) // Skill02 巨钺•铁爪
            }
        }
    } else {
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                if state.as_feixiao_skill09_prepare {
                    Some(5) // Skill09 蚀心厉咒
                } else {
                    Some(1) // Skill02 巨钺•铁爪
                }
            }
            2 => {
                state.ai_flag = 3;
                Some(2) // Skill03 束身天除
            }
            3 => {
                state.ai_flag = 4;
                if state.as_feixiao_skill09_prepare {
                    Some(5) // Skill09 蚀心厉咒
                } else {
                    Some(0) // Skill01 枪刃•剑牙
                }
            }
            4 => {
                if ctx.has_more_actions || state.extra_action_enabled {
                    state.ai_flag = 4;
                    Some(0) // Skill01 枪刃•剑牙
                } else {
                    state.ai_flag = 5;
                    Some(3) // Skill07 风胄雷鞮
                }
            }
            5 => {
                state.ai_flag = 1;
                Some(4) // Skill08 席卷乾圜，气吞坤矩
            }
            _ => {
                state.ai_flag = 1;
                if state.as_feixiao_skill09_prepare {
                    Some(5)
                } else {
                    Some(0)
                }
            }
        }
    }
}

fn select_instigator(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    if state.boss_phase <= 1 {
        if state.ai_flag == 0 {
            state.ai_flag = 1;
            Some(7) // Skill08 双生
        } else if state.as_instigator_form <= 1 {
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(0) // Skill01 弹指•成风
                }
                2 => {
                    state.ai_flag = 3;
                    Some(1) // Skill02 扫尽尘云
                }
                3 => {
                    state.ai_flag = 4;
                    Some(0) // Skill01 弹指•成风
                }
                4 => {
                    state.ai_flag = 5;
                    Some(2) // Skill03 虬根•丰饶之势
                }
                _ => {
                    state.ai_flag = 0;
                    Some(6) // Skill07 悬星碎月•毁灭之势
                }
            }
        } else {
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(4) // Skill05 弹指•鸣雷
                }
                2 => {
                    state.ai_flag = 3;
                    Some(3) // Skill04 虬根•破灭之势
                }
                3 => {
                    state.ai_flag = 4;
                    Some(4) // Skill05 弹指•鸣雷
                }
                4 => {
                    state.ai_flag = 5;
                    Some(3) // Skill04 虬根•破灭之势
                }
                _ => {
                    state.ai_flag = 0;
                    Some(5) // Skill06 悬星碎月•丰饶之势
                }
            }
        }
    } else {
        match state.ai_flag {
            0 => {
                state.ai_flag = if state.as_instigator_summon_times == 0 {
                    1
                } else {
                    5
                };
                Some(10) // Skill11 双生
            }
            1 => {
                state.ai_flag = 2;
                Some(12) // Skill13 空劫
            }
            2 => {
                state.ai_flag = 3;
                Some(8) // Skill09 盛怒
            }
            3 => {
                state.ai_flag = 4;
                Some(9) // Skill10 玄根化生
            }
            4 => {
                if ctx.living_own_summons == 0 {
                    state.ai_flag = if state.as_instigator_summon_times == 0 {
                        1
                    } else {
                        5
                    };
                    Some(10) // Skill11 双生
                } else {
                    state.ai_flag = 3;
                    Some(8) // Skill09 盛怒
                }
            }
            _ => {
                state.ai_flag = 1;
                Some(11) // Skill12 虬根•万曲
            }
        }
    }
}
