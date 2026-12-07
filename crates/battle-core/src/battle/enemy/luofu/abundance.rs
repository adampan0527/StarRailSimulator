//! Xianzhou Luofu Abundance enemy family: kit construction, AI selection, and skill resolution.
//! Does not contain non-Luofu enemies or shared combat formulas.

use crate::{
    BattleError, EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{
            EliteAiKind, EnemyActionSelector, EnemyDotScale, EnemyDotSpec, EnemyOnHit,
            EnemyPassiveKind, EnemySkillAction, EnemySkillPlan, EnemyTurnFlow,
            catalog::{RawEnemy, RawSkill},
            kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
            runtime::{EnemyRuntimeState, EnemySelectContext},
        },
        support::percentage_of,
    },
    fixture::Element,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    DisciplesShapeShifter,
    MaleficApe,
    TheAscended,
    MaraStruckSoldier,
    InternalAlchemist,
    WoodenLupus,
    MaraStruckWarden,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    ShapeShifterSummon {
        self_hp_cost_bp: u32,
        count: u8,
    },
    MaleficApeSlam {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        enter_weak_after: bool,
    },
    InflictPranaSiphon {
        base_chance_bp: u32,
        max_hp_reduction_bp: u32,
        turns: u32,
    },
    InflictAlchemistMark,
}

fn family_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Luofu(super::Skill::Abundance(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match ai {
        Ai::DisciplesShapeShifter => select_disciples_shape_shifter(state, ctx),
        Ai::MaleficApe => select_malefic_ape(state),
        Ai::TheAscended => select_the_ascended(state, ctx),
        Ai::MaraStruckSoldier => select_mara_struck_soldier(state),
        Ai::InternalAlchemist => select_internal_alchemist(state, ctx),
        Ai::WoodenLupus => select_wooden_lupus(state, ctx),
        Ai::MaraStruckWarden => select_mara_struck_warden(state),
    }
}

fn select_disciples_shape_shifter(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    {
        if ctx.has_more_actions {
            return Some(0); // Skill01 震击
        }
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(3) // Skill04 召遣
            }
            2 => {
                state.ai_flag = 3;
                Some(2) // Skill03 劫雷
            }
            3 => {
                state.ai_flag = 4;
                Some(1) // Skill02 霆罚
            }
            4 => {
                state.ai_flag = 5;
                Some(2) // Skill03 劫雷
            }
            5 => {
                state.ai_flag = 6;
                Some(3) // Skill04 召遣
            }
            6 => {
                state.ai_flag = 7;
                Some(1) // Skill02 霆罚
            }
            _ => {
                state.ai_flag = 6;
                Some(2) // Skill03 劫雷
            }
        }
    }
}
fn select_malefic_ape(state: &mut EnemyRuntimeState) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(3) // Skill04 怒啸 (3 Gusto charges + lock + end turn)
        }
        2 | 4 | 6 => {
            state.ai_flag += 1;
            Some(2) // Skill03 奋威 (+20% DMG buff, continues to slam)
        }
        3 | 5 => {
            state.ai_flag += 1;
            Some(0) // Skill01 猱击 (slam locked target, end turn)
        }
        7 => {
            state.ai_flag = 8;
            Some(1) // Skill02 猱击 (final slam + enter Weak, end turn)
        }
        _ => {
            state.ai_flag = 1;
            Some(4) // Skill05 (clear Weak, continues to Skill04)
        }
    }
}
fn select_the_ascended(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(2) // Skill03 若木棘
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 导引巽风
        }
        3 => {
            state.ai_flag = 4;
            Some(0) // Skill01 若木化生仪祷
        }
        4 => {
            if ctx.has_more_actions {
                Some(2) // Skill03 若木棘
            } else {
                state.ai_flag = 5;
                Some(3) // Skill04 玄气咒厌法 (Charge)
            }
        }
        5 => {
            state.ai_flag = 6;
            Some(4) // Skill05 玄气噬身 (AoE Prana Siphon)
        }
        _ => {
            state.ai_flag = if ctx.has_more_actions { 2 } else { 1 };
            Some(2) // Skill03 若木棘
        }
    }
}
fn select_mara_struck_soldier(state: &mut EnemyRuntimeState) -> Option<usize> {
    {
        if state.has_rebirth() {
            Some(0)
        } else {
            Some(1)
        }
    }
}
fn select_internal_alchemist(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    {
        if state.aux_counter < 2 && ctx.has_unmarked_party_target {
            Some(0) // Skill01 种丹
        } else {
            Some(1) // Skill02 役雷
        }
    }
}
fn select_wooden_lupus(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 狼餐
        }
        _ => {
            state.ai_flag = 1;
            if ctx.living_teammates >= 4 {
                Some(0) // Skill01 狼餐 (field full at 5 enemies)
            } else {
                Some(1) // Skill02 啸聚 (summon Shadow Jackhyena 2022051)
            }
        }
    }
}
fn select_mara_struck_warden(state: &mut EnemyRuntimeState) -> Option<usize> {
    {
        if state.has_valkyrie_wrath() {
            Some(1) // Skill02 锯恶•斩
        } else {
            Some(0) // Skill01 锯恶•斫
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "2023010" => build_2023010(raw),
        "2023020" => build_2023020(raw),
        "2023030" => build_2023030(raw),
        "2022010" => build_2022010(raw),
        "2022020" => build_2022020(raw),
        "2022040" => build_2022040(raw),
        "2022050" => build_2022050(raw),
        "2022110" => build_2022110(raw),
        _ => Ok(None),
    }
}

fn build_2023010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "202301001")?; // 震击 params=[3.5], spHit=15
    let s2 = find_skill(raw, "202301002")?; // 霆罚 params=[3], spHit=10
    let s3 = find_skill(raw, "202301003")?; // 劫雷 params=[5], spHit=20 (7x0.1 + 0.3)
    let s4 = find_skill(raw, "202301004")?; // 召遣 params=[0.1]
    let sp = find_skill(raw, "202301005")?; // 采气 params=[0.025]
    let s2_mult = param_bp(raw, s2, 0)?;
    let s2_sp = sp_milli(raw, s2)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Thunder,
                main_multiplier_bp: s2_mult,
                adjacent_multiplier_bp: s2_mult,
                sp_hit_milli: s2_sp,
                adjacent_sp_hit_milli: s2_sp,
                on_hit: None,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::SplitSingleTailAttack {
                element: Element::Thunder,
                hit_count: 8,
                per_hit_split_bp: 1_000,
                final_hit_split_bp: 3_000,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: family_action(Skill::ShapeShifterSummon {
                self_hp_cost_bp: param_bp(raw, s4, 0)?,
                count: 2,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Abundance(
            Ai::DisciplesShapeShifter,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["2022010".into(), "2022010".into()],
        passive: EnemyPassiveKind::DrainingHit {
            heal_per_hit_max_hp_bp: param_bp(raw, sp, 0)?,
        },
        skills,
    }))
}
fn build_2023020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "202302001")?; // 猱击 params=[4.75], spHit=15
    let s2 = find_skill(raw, "202302002")?; // 猱击(终结) params=[4.75], spHit=15
    let s3 = find_skill(raw, "202302003")?; // 奋威 params=[0.2, 2, 3]
    let s4 = find_skill(raw, "202302004")?; // 怒啸
    let s5 = find_skill(raw, "202302005")?; // 恢复
    let max_dmg_stacks = u8::try_from(param_turns(raw, s3, 2)?).unwrap_or(3);
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: family_action(Skill::MaleficApeSlam {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                enter_weak_after: false,
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: family_action(Skill::MaleficApeSlam {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                enter_weak_after: true,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::SelfTempDamageBuff {
                damage_bonus_bp: param_bp(raw, s3, 0)?,
                max_stacks: max_dmg_stacks,
                turns: param_turns(raw, s3, 1)?,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::LockSingleTarget {
                disable_extra_action: false,
                gusto_charges: 3,
                end_turn: true,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: EnemySkillAction::ClearWeakState,
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Abundance(
            Ai::MaleficApe,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::MaleficApeGustoMonitor,
        skills,
    }))
}
fn build_2023030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "202303001")?; // 若木化生仪祷 params=[1, 1, 3, 0.7], spHit=5 (5 hits)
    let s2 = find_skill(raw, "202303002")?; // 导引巽风 params=[2, 1, 3, 0.7], spHit=10 (adj spRatio=0.5)
    let s3 = find_skill(raw, "202303003")?; // 若木棘 params=[3, 1, 3, 0.7], spHit=15
    let s4 = find_skill(raw, "202303004")?; // 玄气咒厌法 (charge)
    let s5 = find_skill(raw, "202303005")?; // 玄气噬身 params=[0.3, 2, 1]
    let wind_shear = |skill: &RawSkill| -> Result<EnemyOnHit, BattleError> {
        Ok(EnemyOnHit::Dot {
            element: Element::Wind,
            scale: EnemyDotScale::Attack(param_u16_bp(raw, skill, 3)?),
            base_chance_bp: param_bp(raw, skill, 1)?,
            turns: param_turns(raw, skill, 2)?,
        })
    };
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::BounceAttack {
                element: Element::Wind,
                primary_multiplier_bp: param_bp(raw, s1, 0)?,
                primary_sp_hit_milli: sp_milli(raw, s1)?,
                bounce_count: 4,
                bounce_multiplier_bp: param_bp(raw, s1, 0)?,
                bounce_sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: Some(wind_shear(s1)?),
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Wind,
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                adjacent_sp_hit_milli: sp_milli(raw, s2)? / 2,
                on_hit: Some(wind_shear(s2)?),
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Wind,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
                on_hit: Some(wind_shear(s3)?),
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::ChargeSkill,
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: family_action(Skill::InflictPranaSiphon {
                base_chance_bp: param_bp(raw, s5, 2)?,
                max_hp_reduction_bp: param_bp(raw, s5, 0)?,
                turns: param_turns(raw, s5, 1)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Abundance(
            Ai::TheAscended,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    }))
}
fn build_2022010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "202201001")?; // 梢杀 params=[2, 2, 3, 0.5, 1], spHit=15
    let s2 = find_skill(raw, "202201003")?; // 梢杀 params=[2, 2, 3, 0.5, 1], spHit=15
    let sp = find_skill(raw, "202201002")?; // 复起 params=[0.5, 0, 0.5]
    let make_slash = |skill: &RawSkill| -> Result<EnemySkillPlan, BattleError> {
        let total_mult = param_bp(raw, skill, 0)?;
        let total_sp = sp_milli(raw, skill)?;
        let stacks = u8::try_from(param_turns(raw, skill, 1)?).unwrap_or(2);
        let dot = EnemyDotSpec {
            element: Element::Wind,
            scale: EnemyDotScale::Attack(param_u16_bp(raw, skill, 3)?),
            base_chance_bp: param_bp(raw, skill, 4)?,
            turns: param_turns(raw, skill, 2)?,
            max_stacks: 5,
        };
        Ok(EnemySkillPlan {
            id: skill.id.clone(),
            action: EnemySkillAction::SplitSingleAttackPostDot {
                element: Element::Wind,
                hit_multipliers_bp: [total_mult / 4, total_mult / 4, total_mult / 2],
                hit_sp_milli: [total_sp / 4, total_sp / 4, total_sp / 2],
                hit_count: 3,
                post_dot: Some((dot, stacks)),
            },
        })
    };
    let skills = vec![make_slash(s1)?, make_slash(s2)?];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Abundance(
            Ai::MaraStruckSoldier,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::MaraRebirth {
            heal_max_hp_bp: param_bp(raw, sp, 0)?,
            speed_bonus_bp: param_bp(raw, sp, 2)?,
        },
        skills,
    }))
}
fn build_2022020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "202202001")?; // 种丹 params=[]
    let s2 = find_skill(raw, "202202002")?; // 役雷 params=[2.5], spHit=10
    let sp = find_skill(raw, "202202003")?; // 丹毁 params=[4.5], spHit=15
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: family_action(Skill::InflictAlchemistMark),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: None,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Abundance(
            Ai::InternalAlchemist,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DeathrattleDetonateMarked {
            element: Element::Thunder,
            multiplier_bp: param_bp(raw, sp, 0)?,
            sp_hit_milli: sp_milli(raw, sp)?,
        },
        skills,
    }))
}
fn build_2022040(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "202204001")?; // 角牴 params=[2.5], spHit=10
    let _sp = find_skill(raw, "202204002")?; // 嗥吠 params=[]
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SingleAttack {
            element: Element::Wind,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            on_hit: None,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DeathrattleAdvanceAdjacent,
        skills,
    }))
}
fn build_2022050(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "202205001")?; // 狼餐 params=[2, 1.5, 3], spHit=10
    let s2 = find_skill(raw, "202205002")?; // 啸聚 params=[0.8]
    let _sp = find_skill(raw, "202205003")?; // SkillP01 (visual EffectController)
    let summon_delay = param_bp(raw, s2, 0)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Thunder,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: Some(EnemyOnHit::Dot {
                    element: Element::Thunder,
                    scale: EnemyDotScale::Attack(param_u16_bp(raw, s1, 1)?),
                    base_chance_bp: 10_000,
                    turns: param_turns(raw, s1, 2)?,
                }),
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::SummonAllies {
                count: 1,
                grant_extra_action: false,
                inherit_current_hp: true,
                delay_ratios_bp: [summon_delay, summon_delay],
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Abundance(
            Ai::WoodenLupus,
        ))),
        actions_per_turn: 1,
        summon_specs: vec![
            "2022051".into(),
            "2022051".into(),
            "2022051".into(),
            "2022051".into(),
        ],
        passive: EnemyPassiveKind::None,
        skills,
    }))
}
fn build_2022110(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "202211001")?; // 锯恶•斫 params=[2], spHit=10
    let s2 = find_skill(raw, "202211002")?; // 锯恶•斩 params=[2, 2.4], spHit=20
    let _sp = find_skill(raw, "202211003")?; // 嗔恚 params=[]
    let s2_sp = sp_milli(raw, s2)?;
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
            action: EnemySkillAction::SplitSingleAttackPostDot {
                element: Element::Wind,
                hit_multipliers_bp: [param_bp(raw, s2, 0)?, param_bp(raw, s2, 1)?, 0],
                hit_sp_milli: [s2_sp / 2, s2_sp / 2, 0],
                hit_count: 2,
                post_dot: None,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Luofu(super::Ai::Abundance(
            Ai::MaraStruckWarden,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::MaraWrath,
        skills,
    }))
}

impl Battle<'_> {
    pub(in crate::battle::enemy::luofu) fn resolve_abundance_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::ShapeShifterSummon {
                self_hp_cost_bp,
                count,
            } => {
                self.notify_active_ability(actor);
                let teammates = self
                    .enemies()
                    .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                    .count();
                if teammates <= 3 {
                    let cost = percentage_of(self.effective_max_hp(actor), self_hp_cost_bp);
                    let hp_before = self.units[actor].hp;
                    let hp_after = hp_before.saturating_sub(cost).max(1);
                    let loss = hp_before.saturating_sub(hp_after);
                    if loss > 0 {
                        self.units[actor].hp = hp_after;
                        self.enemy_hp_lost = self.enemy_hp_lost.saturating_add(loss);
                    }
                    self.summon_official_enemies(actor, count, false, &[]);
                }
                let any_rebirth_teammate = self.enemies().any(|unit| {
                    unit != actor
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.has_rebirth()
                });
                if any_rebirth_teammate {
                    let was_enhanced =
                        std::mem::replace(&mut self.units[actor].enemy_state.enhanced_state, true);
                    if !was_enhanced {
                        self.emit(
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::MaleficApeSlam {
                element,
                multiplier_bp,
                sp_hit_milli,
                enter_weak_after,
            } => {
                let target = self.select_official_enemy_target(actor);
                if let Some(target) = target {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                let state = &mut self.units[actor].enemy_state;
                state.aux_counter = state.aux_counter.saturating_sub(1);
                if enter_weak_after {
                    state.aux_flag = true;
                }
                let cleared_lock = if state.aux_counter == 0 {
                    state.locked_target.take()
                } else {
                    None
                };
                if let Some(locked) = cleared_lock {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(actor),
                        Some(locked),
                    );
                }
                EnemyTurnFlow::EndTurn
            }
            Skill::InflictPranaSiphon {
                base_chance_bp,
                max_hp_reduction_bp,
                turns,
            } => {
                self.notify_active_ability(actor);
                if self.units[actor].enemy_state.enhanced_state {
                    self.units[actor].enemy_state.enhanced_state = false;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for target in targets {
                    if self.roll_status(actor, target, base_chance_bp, false) {
                        self.apply_prana_siphon(actor, target, max_hp_reduction_bp, turns);
                    }
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::InflictAlchemistMark => {
                self.notify_active_ability(actor);
                let candidates: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit) && !self.has_thunderwoe_mark(unit))
                    .collect();
                if let Some(&chosen) = candidates.get(self.random_index(candidates.len())) {
                    self.apply_thunderwoe_mark(actor, chosen);
                    let state = &mut self.units[actor].enemy_state;
                    state.aux_counter = state.aux_counter.saturating_add(1).min(2);
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
        }
    }
}
