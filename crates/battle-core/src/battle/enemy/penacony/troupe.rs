//! Penacony Troupe enemy family: kit construction, AI selection, and skill resolution.
//! Does not contain non-Penacony enemies or shared combat formulas.

use crate::{
    BattleError, EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{
            EliteAiKind, EnemyActionSelector, EnemyDebuffKind, EnemyOnHit, EnemyPassiveKind,
            EnemySkillAction, EnemySkillPlan, EnemyTurnFlow,
            catalog::{RawEnemy, scaled_u32},
            kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
            runtime::{EnemyRuntimeState, EnemySelectContext},
        },
    },
    fixture::Element,
    rng::Rng,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    BeyondOvercooked,
    SweetGorilla,
    MrDomescreen,
    WinderGoon,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    StoveIgnite,
    KitchenMishap {
        self_damage_max_hp_bp: u32,
        teammate_damage_max_hp_bp: u32,
        self_defense_down_bp: u32,
    },
    SodaSingleToss {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        bounce_max_hp_bp: u32,
        def_down_chance_bp: u32,
        def_down_bp: u32,
        def_down_turns: u32,
    },
    SodaQuadBounce {
        element: Element,
        hit_count: u8,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        bounce_max_hp_bp: u32,
        def_down_chance_bp: u32,
        def_down_bp: u32,
        def_down_turns: u32,
    },
    DomescreenSwitchToFright,
    WinderGoonChargeAlarm,
    WinderGoonWakeUpAdvance,
    WinderGoonPunch {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
}

fn family_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Penacony(super::Skill::Troupe(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::BeyondOvercooked => select_beyond_overcooked(state),
        Ai::SweetGorilla => select_sweet_gorilla(state, ctx),
        Ai::MrDomescreen => select_mr_domescreen(state),
        Ai::WinderGoon => select_winder_goon(state),
    }
}

fn select_beyond_overcooked(state: &mut EnemyRuntimeState) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 大力颠勺
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 旋风翻锅
        }
        3 => {
            state.ai_flag = 4;
            Some(1) // Skill02 旋风翻锅
        }
        4 => {
            state.ai_flag = 1;
            Some(0) // Skill01 大力颠勺
        }
        5 => {
            state.ai_flag = 7;
            Some(1) // Skill02 旋风翻锅
        }
        6 => {
            state.ai_flag = 1;
            Some(4) // Skill05 厨房事故
        }
        7 => {
            state.ai_flag = 8;
            Some(2) // Skill06 点燃炉灶
        }
        8 => {
            state.ai_flag = 1;
            Some(3) // Skill04 烈焰爆炒
        }
        _ => {
            state.ai_flag = 2;
            Some(0)
        }
    }
}
fn select_sweet_gorilla(state: &mut EnemyRuntimeState, ctx: EnemySelectContext) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 限量赠饮
        }
        2 => {
            state.ai_flag = 3;
            if ctx.living_teammates <= 3 {
                Some(2) // Skill03 苏乐达派对 (召唤2只气泡锂犬)
            } else {
                Some(0) // Skill01 限量赠饮
            }
        }
        3 => {
            state.ai_flag = 4;
            Some(0) // Skill01 限量赠饮
        }
        4 => {
            state.ai_flag = 5;
            Some(3) // Skill04 酬宾喷泉 (蓄力 + 韧性保护)
        }
        5 => {
            state.ai_flag = 1;
            Some(1) // Skill02 无限畅饮 (4次弹射 + 结束回合)
        }
        _ => {
            state.ai_flag = 4;
            if ctx.living_teammates <= 3 {
                Some(2) // Skill03 苏乐达派对
            } else {
                Some(0) // Skill01 限量赠饮
            }
        }
    }
}
fn select_mr_domescreen(state: &mut EnemyRuntimeState) -> Option<usize> {
    {
        if !state.enhanced_state {
            state.ai_flag = 2;
            Some(1) // Skill02 惊吓播报
        } else if state.ai_flag != 1 {
            state.ai_flag = 1;
            Some(0) // Skill01 惊喜综艺
        } else {
            state.ai_flag = 3;
            Some(2) // Skill03 频道切换
        }
    }
}
fn select_winder_goon(state: &mut EnemyRuntimeState) -> Option<usize> {
    match state.ai_flag {
        1 => {
            if state.aux_counter < 12 {
                state.aux_counter = state.aux_counter.saturating_add(1);
                state.ai_flag = 2;
                Some(0) // Skill01 预定闹钟 (Charge + OneMorePerTurn next turn)
            } else {
                Some(2) // Skill03 清醒铁拳 fallback after Skill01 usage limit
            }
        }
        2 => {
            state.ai_flag = 3;
            Some(1) // Skill02 起床铃声 (advance all other enemies to 0 AV)
        }
        _ => {
            state.ai_flag = 1;
            Some(2) // Skill03 清醒铁拳 (clears OneMorePerTurn)
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "3003010" => build_3003010(raw),
        "3003020" => build_3003020(raw),
        "3002010" => build_3002010(raw),
        "3002020" => build_3002020(raw),
        "3002030" => build_3002030(raw),
        "3002040" => build_3002040(raw),
        _ => Ok(None),
    }
}

fn build_3003010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "300301001")?; // 大力颠勺 params=[3.2], spHit=10
    let s2 = find_skill(raw, "300301002")?; // 旋风翻锅 params=[2.8, 2.2], spHit=10
    let s6 = find_skill(raw, "300301003")?; // 点燃炉灶 params=[1]
    let s4 = find_skill(raw, "300301004")?; // 烈焰爆炒 params=[6.2], spHit=20
    let s5 = find_skill(raw, "300301005")?; // 厨房事故 params=[6, 0.3, 0.05, 0.5]
    let s3 = find_skill(raw, "300301006")?; // 火炼佳肴 params=[6]
    let sp = find_skill(raw, "300301007")?; // 猛火炉灶 params=[0, 0.5, 0.2, 2]
    let slow_on_hit = EnemyOnHit::Debuff {
        kind: EnemyDebuffKind::Slow,
        base_chance_bp: param_bp(raw, sp, 1)?,
        magnitude_bp: param_bp(raw, sp, 2)?,
        turns: param_turns(raw, sp, 3)?,
    };
    let heat_threshold = u8::try_from(param_turns(raw, s3, 0)?).unwrap_or(6);
    let overload_threshold = u8::try_from(param_turns(raw, s5, 0)?).unwrap_or(6);
    let self_damage_max_hp_bp = param_bp(raw, s5, 1)?;
    let teammate_damage_max_hp_bp = param_bp(raw, s5, 2)?;
    let self_defense_down_bp = param_bp(raw, s5, 3)?;
    let charge_delay_bp = param_u16_bp(raw, s6, 0)?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttack {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                on_hit: Some(slow_on_hit),
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::BlastAttack {
                element: Element::Fire,
                main_multiplier_bp: param_bp(raw, s2, 0)?,
                adjacent_multiplier_bp: param_bp(raw, s2, 1)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                adjacent_sp_hit_milli: sp_milli(raw, s2)?,
                on_hit: Some(slow_on_hit),
            },
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: family_action(Skill::StoveIgnite),
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::AllAttackExitEnhanced {
                element: Element::Fire,
                multiplier_bp: param_bp(raw, s4, 0)?,
                sp_hit_milli: sp_milli(raw, s4)?,
                on_hit: Some(slow_on_hit),
                restore_extra_action: true,
            },
        },
        EnemySkillPlan {
            id: s5.id.clone(),
            action: family_action(Skill::KitchenMishap {
                self_damage_max_hp_bp,
                teammate_damage_max_hp_bp,
                self_defense_down_bp,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::Troupe(
            Ai::BeyondOvercooked,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::StoveHeating {
            heat_threshold,
            overload_threshold,
            self_damage_max_hp_bp,
            teammate_damage_max_hp_bp,
            self_defense_down_bp,
            charge_delay_bp,
        },
        skills,
    }))
}
fn build_3003020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "300302001")?; // 限量赠饮 params=[3.8, 0.08, 1.5, 0.2, 2], spHit=10
    let s2 = find_skill(raw, "300302002")?; // 无限畅饮 params=[3.6, 0.08, 1.5, 0.2, 2], spHit=10
    let s3 = find_skill(raw, "300302003")?; // 苏乐达派对 params=[0.25, 0.75]
    let s4 = find_skill(raw, "300302004")?; // 酬宾喷泉 params=[]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: family_action(Skill::SodaSingleToss {
                element: Element::Ice,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                bounce_max_hp_bp: param_bp(raw, s1, 1)?,
                def_down_chance_bp: param_bp(raw, s1, 2)?,
                def_down_bp: param_bp(raw, s1, 3)?,
                def_down_turns: param_turns(raw, s1, 4)?,
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: family_action(Skill::SodaQuadBounce {
                element: Element::Ice,
                hit_count: 4,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: sp_milli(raw, s2)?,
                bounce_max_hp_bp: param_bp(raw, s2, 1)?,
                def_down_chance_bp: param_bp(raw, s2, 2)?,
                def_down_bp: param_bp(raw, s2, 3)?,
                def_down_turns: param_turns(raw, s2, 4)?,
            }),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: EnemySkillAction::SummonAllies {
                count: 2,
                grant_extra_action: false,
                inherit_current_hp: false,
                delay_ratios_bp: [param_bp(raw, s3, 0)?, param_bp(raw, s3, 1)?],
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::ChargeWithToughnessLock,
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::Troupe(
            Ai::SweetGorilla,
        ))),
        actions_per_turn: 2,
        summon_specs: vec!["3002030".into(), "3002030".into()],
        passive: EnemyPassiveKind::None,
        skills,
    }))
}
fn build_3002010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "300201001")?; // 惊喜综艺 params=[0.5]
    let s2 = find_skill(raw, "300201002")?; // 惊吓播报 params=[1.6, 0.2], spHit=null
    let s3 = find_skill(raw, "300201003")?; // 频道切换 params=[]
    let _sp = find_skill(raw, "300201004")?; // 串台 params=[]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::GrantSingleAllyEnergyRatio {
                max_energy_ratio_bp: param_bp(raw, s1, 0)?,
            },
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::AllAttackDrainEnergyRatio {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s2, 0)?,
                sp_hit_milli: 0,
                drain_max_energy_ratio_bp: param_bp(raw, s2, 1)?,
            },
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: family_action(Skill::DomescreenSwitchToFright),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::Troupe(
            Ai::MrDomescreen,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DomescreenChannelFlip,
        skills,
    }))
}
fn build_3002020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s4 = find_skill(raw, "300202001")?; // 摇奖热身 params=[3], spHit=15
    let _sp = find_skill(raw, "300202002")?; // 惊梦蛋池 params=[]
    let s1 = find_skill(raw, "300202003")?; // 歪了！ params=[2]
    let s2 = find_skill(raw, "300202004")?; // 保底！ params=[20]
    let _s3 = find_skill(raw, "300202005")?; // 出货！ params=[2, 20]
    let sp_gain = u8::try_from(param_turns(raw, s1, 0)?).unwrap_or(2);
    let energy_milli = scaled_u32(
        s2.params.first().copied().unwrap_or(20.0) * 1_000.0,
        "energy",
        &raw.id,
    )?;
    let skills = vec![EnemySkillPlan {
        id: s4.id.clone(),
        action: EnemySkillAction::SingleAttack {
            element: Element::Physical,
            multiplier_bp: param_bp(raw, s4, 0)?,
            sp_hit_milli: sp_milli(raw, s4)?,
            on_hit: None,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::DeathrattleLuckyDraw {
            sp_gain,
            energy_milli,
        },
        skills,
    }))
}
fn build_3002030(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "300203001")?; // 邀饮 params=[2.5, 0.3], spHit=10
    let s2 = find_skill(raw, "300203002")?; // 泼洒甜蜜 params=[2, 0.3, 2, 0.025, 100, 0.01]
    let sp = find_skill(raw, "300203003")?; // 酣畅 params=[4]
    let max_stacks = u8::try_from(param_turns(raw, sp, 0)?).unwrap_or(4);
    let bleed_cap_mult = u16::try_from(param_turns(raw, s2, 4)?).unwrap_or(100);
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SingleAttackScaledByAuxStacks {
            element: Element::Physical,
            base_multiplier_bp: param_bp(raw, s1, 0)?,
            per_stack_multiplier_bp: param_bp(raw, s1, 1)?,
            sp_hit_milli: sp_milli(raw, s1)?,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::SoulGladRevelry {
            max_stacks,
            explode_caster_max_hp_ratio_bp: param_bp(raw, s2, 5)?,
            explode_toughness: 10, // StanceValue 30 / 3
            speed_up_bp: param_bp(raw, s2, 1)?,
            speed_up_turns: param_turns(raw, s2, 0)?,
            bleed_target_max_hp_bp: param_u16_bp(raw, s2, 3)?,
            bleed_caster_hp_cap_multiplier: bleed_cap_mult,
            bleed_turns: param_turns(raw, s2, 2)?,
        },
        skills,
    }))
}
fn build_3002040(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "300204001")?; // 预定闹钟 params=[]
    let s2 = find_skill(raw, "300204002")?; // 起床铃声 params=[]
    let s3 = find_skill(raw, "300204003")?; // 清醒铁拳 params=[2.5], spHit=10
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: family_action(Skill::WinderGoonChargeAlarm),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: family_action(Skill::WinderGoonWakeUpAdvance),
        },
        EnemySkillPlan {
            id: s3.id.clone(),
            action: family_action(Skill::WinderGoonPunch {
                element: Element::Physical,
                multiplier_bp: param_bp(raw, s3, 0)?,
                sp_hit_milli: sp_milli(raw, s3)?,
            }),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::Troupe(
            Ai::WinderGoon,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        skills,
    }))
}

impl Battle<'_> {
    pub(in crate::battle::enemy::penacony) fn resolve_troupe_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::StoveIgnite
            | Skill::KitchenMishap { .. }
            | Skill::SodaSingleToss { .. }
            | Skill::SodaQuadBounce { .. } => self.resolve_troupe_skill_a(actor, skill),
            Skill::DomescreenSwitchToFright
            | Skill::WinderGoonChargeAlarm
            | Skill::WinderGoonWakeUpAdvance
            | Skill::WinderGoonPunch { .. } => self.resolve_troupe_skill_b(actor, skill),
        }
    }

    fn resolve_troupe_skill_a(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::StoveIgnite => {
                self.notify_active_ability(actor);
                self.cleanse_crowd_control(actor, actor);
                let state = &mut self.units[actor].enemy_state;
                let was_enhanced = state.enhanced_state;
                state.enhanced_state = true;
                state.aux_counter = 0;
                state.extra_action_enabled = false;
                if !was_enhanced {
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            Skill::KitchenMishap {
                self_damage_max_hp_bp,
                teammate_damage_max_hp_bp,
                self_defense_down_bp,
            } => {
                self.notify_active_ability(actor);
                self.trigger_kitchen_mishap(
                    actor,
                    self_damage_max_hp_bp,
                    teammate_damage_max_hp_bp,
                    self_defense_down_bp,
                );
                self.finish_enemy_action();
                EnemyTurnFlow::EndTurn
            }
            Skill::SodaSingleToss {
                element,
                multiplier_bp,
                sp_hit_milli,
                bounce_max_hp_bp,
                def_down_chance_bp,
                def_down_bp,
                def_down_turns,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let was_shielded = self.shield_amount(target) > 0;
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    if was_shielded && self.units[actor].hp > 0 {
                        self.apply_sweet_gorilla_soda_bounce(
                            actor,
                            element,
                            bounce_max_hp_bp,
                            def_down_chance_bp,
                            def_down_bp,
                            def_down_turns,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::SodaQuadBounce {
                element,
                hit_count,
                multiplier_bp,
                sp_hit_milli,
                bounce_max_hp_bp,
                def_down_chance_bp,
                def_down_bp,
                def_down_turns,
            } => {
                let was_enhanced = {
                    let state = &mut self.units[actor].enemy_state;
                    state.toughness_locked = false;
                    std::mem::replace(&mut state.enhanced_state, false)
                };
                if was_enhanced {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let bounced_count = self.resolve_sweet_gorilla_quad_toss(
                        actor,
                        primary,
                        element,
                        hit_count,
                        multiplier_bp,
                        sp_hit_milli,
                    );
                    for _ in 0..bounced_count {
                        if self.units[actor].hp == 0 {
                            break;
                        }
                        self.apply_sweet_gorilla_soda_bounce(
                            actor,
                            element,
                            bounce_max_hp_bp,
                            def_down_chance_bp,
                            def_down_bp,
                            def_down_turns,
                        );
                    }
                }
                EnemyTurnFlow::EndTurn
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_troupe_skill_b(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::DomescreenSwitchToFright => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.ai_flag = 0;
                let was_surprise = std::mem::replace(&mut state.enhanced_state, false);
                if was_surprise {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::WinderGoonChargeAlarm => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.extra_action_enabled = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::WinderGoonWakeUpAdvance => {
                self.notify_active_ability(actor);
                let was_charging =
                    std::mem::replace(&mut self.units[actor].enemy_state.enhanced_state, false);
                if was_charging {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                    .collect();
                for mate in teammates {
                    self.shift_gauge(actor, mate, 0, true);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::WinderGoonPunch {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.units[actor].enemy_state.extra_action_enabled = false;
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
