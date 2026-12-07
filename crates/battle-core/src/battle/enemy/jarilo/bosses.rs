//! Jarilo-VI Belobog bosses: Cocolia, Gepard, Bronya, and Svarog.
//! Handles kit construction and AI selection; skill resolution lives in bosses/resolve.rs.

mod resolve;

use crate::{BattleError, fixture::Element};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyOnHit, EnemyPassiveKind, EnemySkillAction,
    EnemySkillPlan,
    catalog::RawEnemy,
    kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Cocolia,
    Gepard,
    Bronya,
    Svarog,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    CocoliaChillingSpikes {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    CocoliaSummonIceEdges,
    CocoliaCharge {
        damage_bonus_bp: u32,
    },
    CocoliaPunishment {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    GepardSummonAndLock {
        lock_turns: u32,
    },
    GepardBarrierAllTeammates,
    GepardFrigidWaterfall {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    BronyaRedeployTeammate,
    BronyaSummonGuards,
    SvarogSummonArm,
    SvarogBombardment {
        element: Element,
        hit_count: u8,
        per_hit_multiplier_bp: u32,
        per_hit_sp_milli: u32,
        def_down_chance_bp: u32,
        def_down_bp: u32,
        def_down_turns: u32,
    },
}

fn boss_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Jarilo(super::Skill::Boss(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match ai {
        Ai::Cocolia => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill06 刺骨凝血的寒芒
            }
            2 => {
                state.ai_flag = 3;
                Some(0) // Skill06 刺骨凝血的寒芒
            }
            3 => {
                state.ai_flag = 4;
                if ctx.living_teammates < 1 {
                    Some(1) // Skill02 漫长冰期的预兆
                } else {
                    Some(0) // Skill06 刺骨凝血的寒芒
                }
            }
            4 => {
                state.ai_flag = 5;
                Some(3) // Skill04 永囚于此的白霜
            }
            5 => {
                state.ai_flag = 6;
                Some(4) // Skill05 雪国圣徒的烈怒
            }
            _ => {
                state.ai_flag = 1;
                Some(2) // Skill03 无尽长冬的绝罚
            }
        },
        // 1004020 杰帕德: 2 actions/turn (OneMorePerTurn).
        // Gepard_AICounter 1->2: Skill01; 2->3: Skill02; 3->4: Skill12 (Summon+Lock);
        // 4->5: Skill03 (Barrier all teammates); 5->1: Skill04 (AoE, ends turn).
        Ai::Gepard => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 一意之拳
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 霜之惩击
            }
            3 => {
                state.ai_flag = 4;
                Some(4) // Skill12 围攻打援
            }
            4 => {
                state.ai_flag = 5;
                Some(2) // Skill03 戍卫气场
            }
            _ => {
                state.ai_flag = 1;
                Some(3) // Skill04 极寒瀑流
            }
        },
        // 1004030 布洛妮娅: 2 actions/turn (OneMorePerTurn).
        // 1st action (OneMore present): Skill01 驭风的子弹.
        // 2nd action: Bronya_AICounter_Act2==2 -> (teammates>=1? Skill02 Redeploy : Skill03 Summon) -> 1;
        //             Bronya_AICounter_Act2==1 -> Skill04 Suppressing Shot -> 2.
        Ai::Bronya => {
            if ctx.has_more_actions {
                Some(0) // Skill01 驭风的子弹
            } else if state.ai_flag == 2 {
                state.ai_flag = 1;
                if ctx.living_teammates >= 1 {
                    Some(1) // Skill02 作战再部署
                } else {
                    Some(2) // Skill03 增援协同
                }
            } else {
                state.ai_flag = 2;
                Some(3) // Skill04 压制射击
            }
        }
        // 1014010 史瓦罗: 2 actions/turn (OneMorePerTurn).
        // DecisionFlag 1->2: Skill01; 2->(OneMore? 4 : 3): Skill02;
        // 3->4: (living_own_summons<1 && arm_cd==0 ? Skill07 Summon Arm : Skill02); 4->1: Skill04 Bombardment.
        Ai::Svarog => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 驱逐拳击
            }
            2 => {
                state.ai_flag = if ctx.has_more_actions { 4 } else { 3 };
                Some(1) // Skill02 延烧光束
            }
            3 => {
                state.ai_flag = 4;
                if ctx.living_own_summons < 1 && state.svarog_arm_summon_cd == 0 {
                    Some(3) // Skill07 增效部署
                } else {
                    Some(1) // Skill02 延烧光束
                }
            }
            _ => {
                state.ai_flag = 1;
                Some(2) // Skill04 高效轰炸
            }
        },
    }
}

#[expect(clippy::too_many_lines)]
pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "1004010" => {
            let s6 = find_skill(raw, "100401001")?;
            let s2 = find_skill(raw, "100401002")?;
            let s3 = find_skill(raw, "100401003")?;
            let s4 = find_skill(raw, "100401004")?;
            let s5 = find_skill(raw, "100401005")?;
            let skills = vec![
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: boss_action(Skill::CocoliaChillingSpikes {
                        element: Element::Ice,
                        multiplier_bp: param_bp(raw, s6, 0)?,
                        sp_hit_milli: sp_milli(raw, s6)?,
                    }),
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: boss_action(Skill::CocoliaSummonIceEdges),
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: boss_action(Skill::CocoliaPunishment {
                        element: Element::Ice,
                        multiplier_bp: param_bp(raw, s3, 0)?,
                        sp_hit_milli: sp_milli(raw, s3)?,
                    }),
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Ice,
                        multiplier_bp: param_bp(raw, s4, 0)?,
                        sp_hit_milli: sp_milli(raw, s4)?,
                        on_hit: Some(EnemyOnHit::Freeze {
                            base_chance_bp: 10_000,
                            damage_multiplier_bp: param_u16_bp(raw, s4, 2)?,
                            turns: param_turns(raw, s4, 1)?,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: boss_action(Skill::CocoliaCharge {
                        damage_bonus_bp: param_bp(raw, s5, 0)?,
                    }),
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Boss(
                    Ai::Cocolia,
                ))),
                actions_per_turn: 2,
                summon_specs: vec!["1002011".into(), "1002012".into()],
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 1004020 杰帕德 (Monster_W1_Gepard_00) — 2-phase Boss + summons 1002030 & 1002050.
        // Verified against Monster_W1_Gepard_00_AI.json & Monster_W1_Gepard_00_Ability.json:
        // 2 actions/turn (OneMorePerTurn); Skill04 ends turn.
        // Skill01 (100402001): 300% Ice Single, SP 10; Skill02 (100402002): 450% Ice Single, SP 15;
        // Skill03 (100402003): Barrier all other teammates; Skill04 (100402004): 350% Ice AoE, SP 15, ends turn;
        // Skill12 (100402005): Summon 1002030 / 2x 1002050 + Target Lock (2t).
        "1004020" => {
            let s1 = find_skill(raw, "100402001")?;
            let s2 = find_skill(raw, "100402002")?;
            let s3 = find_skill(raw, "100402003")?;
            let s4 = find_skill(raw, "100402004")?;
            let s12 = find_skill(raw, "100402005")?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Ice,
                        multiplier_bp: param_bp(raw, s1, 0)?,
                        sp_hit_milli: sp_milli(raw, s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Ice,
                        multiplier_bp: param_bp(raw, s2, 0)?,
                        sp_hit_milli: sp_milli(raw, s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: boss_action(Skill::GepardBarrierAllTeammates),
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: boss_action(Skill::GepardFrigidWaterfall {
                        element: Element::Ice,
                        multiplier_bp: param_bp(raw, s4, 0)?,
                        sp_hit_milli: sp_milli(raw, s4)?,
                    }),
                },
                EnemySkillPlan {
                    id: s12.id.clone(),
                    action: boss_action(Skill::GepardSummonAndLock {
                        lock_turns: param_turns(raw, s12, 0)?,
                    }),
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Boss(
                    Ai::Gepard,
                ))),
                actions_per_turn: 2,
                summon_specs: vec!["1002030".into(), "1002050".into(), "1002050".into()],
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 1004030 布洛妮娅 (Monster_W1_Bronya_00) — 2-phase Boss + summons 1002040 & 1002050.
        // Verified against Monster_W1_Bronya_00_AI.json & Monster_W1_Bronya_00_Ability.json:
        // 2 actions/turn (OneMorePerTurn); Weakness Lock while any teammate is alive.
        // Skill01 (100403001): 300% Wind Single, SP 10; Skill02 (100403002): Cleanse + 100% Advance teammate;
        // Skill03 (100403003): Summon 1002040 + 1002050; Skill04 (100403004): 500% Wind Single, SP 15, +50% Delay.
        "1004030" => {
            let s1 = find_skill(raw, "100403001")?;
            let s2 = find_skill(raw, "100403002")?;
            let s3 = find_skill(raw, "100403003")?;
            let s4 = find_skill(raw, "100403004")?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(raw, s1, 0)?,
                        sp_hit_milli: sp_milli(raw, s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: boss_action(Skill::BronyaRedeployTeammate),
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: boss_action(Skill::BronyaSummonGuards),
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(raw, s4, 0)?,
                        sp_hit_milli: sp_milli(raw, s4)?,
                        on_hit: Some(EnemyOnHit::ActionDelay {
                            base_chance_bp: 10_000,
                            delay_bp: param_u16_bp(raw, s4, 1)?,
                        }),
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Boss(
                    Ai::Bronya,
                ))),
                actions_per_turn: 2,
                summon_specs: vec!["1002040".into(), "1002050".into()],
                passive: EnemyPassiveKind::BronyaWeaknessLock,
                skills,
            }))
        }
        // 1014010 史瓦罗 (Monster_W1_Svarog_00) — 2-phase Boss + summon 1012040 (辅助机械臂单元).
        // Verified against Monster_W1_Svarog_00_AI.json & Monster_W1_Svarog_00_Ability.json:
        // 2 actions/turn (OneMorePerTurn).
        // Skill01 (101401001): 300% Physical Single, SP 15;
        // Skill02 (101401002): 300% Physical Single, SP 15, +30% Action Delay;
        // Skill04 (101401004): 12 random hits x 20% Physical (SP 2 each) + 100% 30% DEF Down (2t) on all allies;
        // Skill07 (101401007): Summon 1012040 (Auxiliary Robot Arm) at delay 0.
        "1014010" => {
            let s1 = find_skill(raw, "101401001")?;
            let s2 = find_skill(raw, "101401002")?;
            let s4 = find_skill(raw, "101401004")?;
            let s7 = find_skill(raw, "101401007")?;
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
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(raw, s2, 0)?,
                        sp_hit_milli: sp_milli(raw, s2)?,
                        on_hit: Some(EnemyOnHit::ActionDelay {
                            base_chance_bp: 10_000,
                            delay_bp: param_u16_bp(raw, s2, 1)?,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: boss_action(Skill::SvarogBombardment {
                        element: Element::Physical,
                        hit_count: 12,
                        per_hit_multiplier_bp: param_bp(raw, s4, 0)?,
                        per_hit_sp_milli: sp_milli(raw, s4)?,
                        def_down_chance_bp: 10_000,
                        def_down_bp: param_bp(raw, s4, 1)?,
                        def_down_turns: param_turns(raw, s4, 2)?,
                    }),
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: boss_action(Skill::SvarogSummonArm),
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Jarilo(super::Ai::Boss(
                    Ai::Svarog,
                ))),
                actions_per_turn: 2,
                summon_specs: vec!["1012040".into()],
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        _ => Ok(None),
    }
}
