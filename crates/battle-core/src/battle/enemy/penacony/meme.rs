//! Penacony Meme enemy family: kit construction, AI selection, and skill resolution.
//! Does not contain non-Penacony enemies or shared combat formulas.

use crate::{
    BattleError, EventKind, StatusKind,
    battle::{
        Battle, Kit,
        enemy::{
            EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
            EnemyTurnFlow, VanityCrownState,
            catalog::RawEnemy,
            kit::{EliteKitSpec, find_skill, param_bp, param_turns, param_u16_bp, sp_milli},
            runtime::{EnemyRuntimeState, EnemySelectContext},
        },
        support::percentage_of,
    },
    fixture::Element,
    rng::Rng,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    ShellOfFadedRage,
    MirrorMeme,
    InsatiableVanity,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    MirrorMemeCopy {
        elite_chance_bp: u32,
    },
    MirrorMemeMimicAttack,
    PossessTeammateVanity {
        heal_ratio_bp: u32,
        break_vulnerability_bp: u32,
    },
}

fn family_action(skill: Skill) -> EnemySkillAction {
    EnemySkillAction::Penacony(super::Skill::Meme(skill))
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    _rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::ShellOfFadedRage => select_shell_of_faded_rage(state, ctx),
        Ai::MirrorMeme => select_mirror_meme(state),
        Ai::InsatiableVanity => select_insatiable_vanity(state, ctx),
    }
}

fn select_shell_of_faded_rage(
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    {
        if !ctx.has_more_actions {
            return Some(3); // Skill07 痛恶如刺剔骨
        }
        match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 怀恨礼 (+1 无明火)
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill06 宿怨如浪翻涌 (+1 无明火)
            }
            _ => {
                state.ai_flag = 1;
                Some(2) // Skill04 怒叱如雷轰鸣 (+3 无明火)
            }
        }
    }
}
fn select_mirror_meme(state: &mut EnemyRuntimeState) -> Option<usize> {
    match state.ai_flag {
        1 => {
            state.ai_flag = 2;
            Some(0) // Skill01 镜像认同
        }
        _ => Some(1), // Skill02 copied attack
    }
}
fn select_insatiable_vanity(
    _state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    {
        if ctx.has_vanity_possess_target {
            Some(0) // Skill01 浮名加封
        } else {
            Some(1) // Skill02 (NoOp)
        }
    }
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    match raw.id.as_str() {
        "3013010" => build_3013010(raw),
        "3012010" => build_3012010(raw),
        "3012020" => build_3012020(raw),
        "3012040" => build_3012040(raw),
        _ => Ok(None),
    }
}

fn build_3013010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "301301001")?; // 怀恨礼 params=[3], spHit=10
    let s4 = find_skill(raw, "301301002")?; // 怒叱如雷轰鸣 params=[]
    let s6 = find_skill(raw, "301301003")?; // 宿怨如浪翻涌 params=[1.8], spHit=10
    let s7 = find_skill(raw, "301301004")?; // 痛恶如刺剔骨 params=[2, 3], spHit=5
    let sp = find_skill(raw, "301301005")?; // 癔症身壳 params=[0.6, 0.75, 0.5]
    let base_hits = u8::try_from(param_turns(raw, s7, 1)?).unwrap_or(3);
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: EnemySkillAction::SingleAttackGainStack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s1, 0)?,
                sp_hit_milli: sp_milli(raw, s1)?,
                stack_gain: 1,
                max_stacks: 5,
            },
        },
        EnemySkillPlan {
            id: s6.id.clone(),
            action: EnemySkillAction::AllAttackGainStack {
                element: Element::Quantum,
                multiplier_bp: param_bp(raw, s6, 0)?,
                sp_hit_milli: sp_milli(raw, s6)?,
                stack_gain: 1,
                max_stacks: 5,
            },
        },
        EnemySkillPlan {
            id: s4.id.clone(),
            action: EnemySkillAction::SelfGainStack {
                stack_gain: 3,
                max_stacks: 5,
            },
        },
        EnemySkillPlan {
            id: s7.id.clone(),
            action: EnemySkillAction::StackScaledBounceAttack {
                element: Element::Quantum,
                base_hits,
                multiplier_bp: param_bp(raw, s7, 0)?,
                sp_hit_milli: sp_milli(raw, s7)?,
            },
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::Meme(
            Ai::ShellOfFadedRage,
        ))),
        actions_per_turn: 2,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::Safeguard {
            damage_reduction_bp: param_bp(raw, sp, 0)?,
            extra_break_delay_bp: param_u16_bp(raw, sp, 1)?,
            broken_vulnerability_bp: param_bp(raw, sp, 2)?,
        },
        skills,
    }))
}
fn build_3012010(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "301201001")?;
    let s2 = find_skill(raw, "301201002")?;
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: family_action(Skill::MirrorMemeCopy {
                elite_chance_bp: param_bp(raw, s1, 0)?,
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: family_action(Skill::MirrorMemeMimicAttack),
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::Meme(
            Ai::MirrorMeme,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::MirrorMemeCopy,
        skills,
    }))
}
fn build_3012020(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "301202001")?; // 排异 params=[3], spHit=10
    let sp = find_skill(raw, "301202002")?; // 刚愎盾甲 params=[0.6, 0.75, 0.5]
    let skills = vec![EnemySkillPlan {
        id: s1.id.clone(),
        action: EnemySkillAction::SingleAttack {
            element: Element::Physical,
            multiplier_bp: param_bp(raw, s1, 0)?,
            sp_hit_milli: sp_milli(raw, s1)?,
            on_hit: None,
        },
    }];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Sequence(vec![0]),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::Safeguard {
            damage_reduction_bp: param_bp(raw, sp, 0)?,
            extra_break_delay_bp: param_u16_bp(raw, sp, 1)?,
            broken_vulnerability_bp: param_bp(raw, sp, 2)?,
        },
        skills,
    }))
}
fn build_3012040(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let s1 = find_skill(raw, "301204001")?; // 浮名加封 params=[]
    let s2 = find_skill(raw, "301204002")?; // (empty NoOp) params=[]
    let sp = find_skill(raw, "301204003")?; // 本真沉沦 params=[0.35, 1]
    let skills = vec![
        EnemySkillPlan {
            id: s1.id.clone(),
            action: family_action(Skill::PossessTeammateVanity {
                heal_ratio_bp: param_bp(raw, sp, 0)?,
                break_vulnerability_bp: param_bp(raw, sp, 1)?,
            }),
        },
        EnemySkillPlan {
            id: s2.id.clone(),
            action: EnemySkillAction::NoOp,
        },
    ];
    Ok(Some(EliteKitSpec {
        selector: EnemyActionSelector::Elite(EliteAiKind::Penacony(super::Ai::Meme(
            Ai::InsatiableVanity,
        ))),
        actions_per_turn: 1,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::VanitySelfDestruct,
        skills,
    }))
}

impl Battle<'_> {
    pub(in crate::battle::enemy::penacony) fn resolve_meme_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::MirrorMemeCopy { .. } | Skill::MirrorMemeMimicAttack => {
                self.resolve_meme_skill_a(actor, skill)
            }
            Skill::PossessTeammateVanity { .. } => self.resolve_meme_skill_b(actor, skill),
        }
    }

    fn resolve_meme_skill_a(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::MirrorMemeCopy { elite_chance_bp } => {
                self.notify_active_ability(actor);
                // 3012010 镜像认同: copy a living teammate's weaknesses & attack profile if present;
                // otherwise roll elite vs minion mimic profile (params[0]=0.1), keeping own base stats.
                let other_enemies: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && !self.is_official_enemy_id(unit, "3012010")
                    })
                    .collect();
                let mut copied_weakness = [false; Element::COUNT];
                let (copied_el, copied_mult, copied_sp, copied_blast) = if !other_enemies.is_empty()
                {
                    let source = other_enemies[self.random_index(other_enemies.len())];
                    if let Kit::OfficialEnemy(other_kit) = &self.plan.units[source].kit {
                        copied_weakness = other_kit.weakness;
                        let mut found = (Element::Physical, 25_000_u32, 10_000_u32, false);
                        for sk in &other_kit.skills {
                            match sk.action {
                                EnemySkillAction::SingleAttack {
                                    element,
                                    multiplier_bp,
                                    sp_hit_milli,
                                    ..
                                } => {
                                    found = (element, multiplier_bp, sp_hit_milli, false);
                                    break;
                                }
                                EnemySkillAction::BlastAttack {
                                    element,
                                    main_multiplier_bp,
                                    sp_hit_milli,
                                    ..
                                } => {
                                    found = (element, main_multiplier_bp, sp_hit_milli, true);
                                    break;
                                }
                                EnemySkillAction::AllAttack {
                                    element,
                                    multiplier_bp,
                                    sp_hit_milli,
                                    ..
                                } => {
                                    found = (element, multiplier_bp, sp_hit_milli, false);
                                    break;
                                }
                                _ => {}
                            }
                        }
                        found
                    } else {
                        (Element::Physical, 25_000, 10_000, false)
                    }
                } else {
                    let is_elite = self.rng.below(10_000) < u64::from(elite_chance_bp);
                    if is_elite {
                        copied_weakness[Element::Fire.index()] = true;
                        copied_weakness[Element::Thunder.index()] = true;
                        copied_weakness[Element::Imaginary.index()] = true;
                        (Element::Fire, 30_000, 15_000, true)
                    } else {
                        copied_weakness[Element::Ice.index()] = true;
                        copied_weakness[Element::Wind.index()] = true;
                        (Element::Wind, 25_000, 10_000, false)
                    }
                };
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.dynamic_weaknesses = copied_weakness;
                state.mirror_copied_element = Some(copied_el);
                state.mirror_copied_multiplier_bp = copied_mult;
                state.mirror_copied_sp_milli = copied_sp;
                state.mirror_copied_blast = copied_blast;
                // Monster_W3_TV_01_Skill01_Phase02: ModifyActionDelay(+1) -> full normal AV next turn.
                state.next_turn_delay_ratio_bp = Some(10_000);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::MirrorMemeMimicAttack => {
                let state = &self.units[actor].enemy_state;
                let element = state.mirror_copied_element.unwrap_or(Element::Physical);
                let mult = if state.mirror_copied_multiplier_bp > 0 {
                    state.mirror_copied_multiplier_bp
                } else {
                    25_000
                };
                let sp = if state.mirror_copied_sp_milli > 0 {
                    state.mirror_copied_sp_milli
                } else {
                    10_000
                };
                let is_blast = state.mirror_copied_blast;
                if let Some(target) = self.select_official_enemy_target(actor) {
                    if is_blast {
                        let adj_mult = percentage_of(mult, 6_000);
                        let targets = self.blast_enemy_targets(target, mult, adj_mult, sp, sp);
                        self.resolve_official_enemy_multi_hit(
                            actor, target, &targets, element, None,
                        );
                    } else {
                        self.resolve_official_enemy_single_hit(
                            actor, target, element, mult, sp, None,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_meme_skill_b(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::PossessTeammateVanity {
                heal_ratio_bp,
                break_vulnerability_bp,
            } => {
                self.notify_active_ability(actor);
                let chosen = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && !self.is_official_enemy_id(unit, "3012040")
                            && self.units[unit].enemy_state.vanity_crown.is_none()
                    })
                    .max_by(|&left, &right| {
                        let left_rank = match &self.plan.units[left].kit {
                            Kit::OfficialEnemy(kit) => kit.rank_tier,
                            _ => 0,
                        };
                        let right_rank = match &self.plan.units[right].kit {
                            Kit::OfficialEnemy(kit) => kit.rank_tier,
                            _ => 0,
                        };
                        left_rank.cmp(&right_rank).then_with(|| right.cmp(&left))
                    });
                if let Some(target) = chosen {
                    if self.units[actor].hp > 0 {
                        self.confirm_defeat(actor, actor);
                    }
                    if self.units[target].hp > 0 {
                        self.cleanse_crowd_control(actor, target);
                        let was_broken = self.units[target].toughness == 0;
                        let max_toughness = self.plan.units[target].kit.max_toughness();
                        self.set_toughness(actor, target, max_toughness);
                        if was_broken {
                            self.on_enemy_toughness_recovered(target);
                            self.on_enemy_break_recovered(target);
                        }
                        self.units[target].enemy_state.vanity_crown = Some(VanityCrownState {
                            heal_ratio_bp,
                            break_vulnerability_bp,
                        });
                        self.units[target].enemy_state.vanity_attack_damage = 0;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                            Some(actor),
                            Some(target),
                        );
                    }
                    self.finish_enemy_action();
                    EnemyTurnFlow::EndTurn
                } else {
                    self.finish_enemy_action();
                    EnemyTurnFlow::Continue
                }
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
