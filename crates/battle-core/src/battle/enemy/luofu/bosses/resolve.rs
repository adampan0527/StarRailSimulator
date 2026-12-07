//! Battle skill resolution for Xianzhou Luofu bosses (Kafka, Yanqing, Xuanlu, Hoolay).
//! Split by boss into concise helper methods under the function length limit.

use crate::{
    Action, EventKind, StatusKind,
    battle::{
        Battle, Kit,
        combat_status::DebuffKind,
        enemy::{EnemyDotScale, EnemyOnHit, EnemyTurnFlow},
    },
    fixture::Element,
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::luofu) fn resolve_luofu_boss_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::KafkaSingleShock { .. } | Skill::KafkaBlastShockSpread { .. } => {
                self.resolve_kafka_attack_skill(actor, skill)
            }
            Skill::KafkaAoEDetonate { .. } | Skill::KafkaSpiritWhisper { .. } => {
                self.resolve_kafka_control_skill(actor, skill)
            }
            Skill::YanqingSummonSwords { .. } | Skill::YanqingCharge => {
                self.resolve_yanqing_skill(actor, skill)
            }
            Skill::XuanluSummonTwig { .. }
            | Skill::XuanluDefenseLock { .. }
            | Skill::XuanluFlamboyantGore { .. } => self.resolve_xuanlu_skill(actor, skill),
            Skill::HoolayDevastation { .. } => self.resolve_hoolay_skill(actor, skill),
        }
    }

    fn resolve_kafka_attack_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::KafkaSingleShock {
                element,
                multiplier_bp,
                sp_hit_milli,
                shock_chance_bp,
                shock_turns,
                shock_dot_bp,
            } => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let had_shock = self.unit_has_shock(target);
                    self.resolve_official_enemy_ratio_split_single(
                        actor,
                        target,
                        element,
                        &[5_000, 5_000],
                        multiplier_bp,
                        sp_hit_milli,
                        Some(EnemyOnHit::Dot {
                            element: Element::Thunder,
                            scale: EnemyDotScale::Attack(shock_dot_bp),
                            base_chance_bp: shock_chance_bp,
                            turns: shock_turns,
                        }),
                    );
                    if had_shock && self.units[target].hp > 0 {
                        self.detonate_dots(actor, target, Element::Thunder, 10_000, Action::Skill);
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::KafkaBlastShockSpread {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                shock_turns,
                shock_dot_bp,
            } => {
                // Prioritize a Shocked ally (AIModifierNameSelector: MCommon_DOT_Electric).
                let shocked_candidates: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit) && self.unit_has_shock(unit))
                    .collect();
                let main_target = if !shocked_candidates.is_empty() {
                    let idx = self.rng.below(shocked_candidates.len() as u64) as usize;
                    Some(shocked_candidates[idx])
                } else {
                    self.select_official_enemy_target(actor)
                };
                if let Some(primary) = main_target {
                    let targets = self.blast_enemy_targets(
                        primary,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        sp_hit_milli,
                    );
                    let main_had_shock = self.unit_has_shock(primary);
                    let adj_had_shock: Vec<(usize, bool)> = targets
                        .iter()
                        .filter(|&&(unit, _, _)| unit != primary)
                        .map(|&(unit, _, _)| (unit, self.unit_has_shock(unit)))
                        .collect();
                    self.resolve_official_enemy_split_blast(
                        actor,
                        primary,
                        &targets,
                        element,
                        &[2_000, 3_000, 5_000],
                    );
                    if main_had_shock {
                        for &(adj, _) in &adj_had_shock {
                            if self.units[adj].hp > 0 {
                                self.apply_enemy_on_hit_effect(
                                    actor,
                                    adj,
                                    EnemyOnHit::Dot {
                                        element: Element::Thunder,
                                        scale: EnemyDotScale::Attack(shock_dot_bp),
                                        base_chance_bp: 10_000,
                                        turns: shock_turns,
                                    },
                                    false,
                                );
                            }
                        }
                        if self.units[primary].hp > 0 {
                            self.detonate_dots(
                                actor,
                                primary,
                                Element::Thunder,
                                10_000,
                                Action::Skill,
                            );
                        }
                    }
                    for (adj, had_shock) in adj_had_shock {
                        if had_shock && self.units[adj].hp > 0 {
                            self.detonate_dots(actor, adj, Element::Thunder, 10_000, Action::Skill);
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_kafka_control_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::KafkaAoEDetonate {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        primary,
                        &targets,
                        element,
                        &[10_000],
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                    for &target in &targets {
                        if self.units[target].hp > 0 && self.unit_has_shock(target) {
                            self.detonate_dots(
                                actor,
                                target,
                                Element::Thunder,
                                10_000,
                                Action::Skill,
                            );
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::KafkaSpiritWhisper {
                chance_bp,
                turns,
                damage_ratio_bp,
                sp_hit_milli,
            } => {
                let non_dominated: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.can_enemy_target(unit) && self.dominated_info(unit).is_none()
                    })
                    .collect();
                let target = if !non_dominated.is_empty() {
                    let idx = self.rng.below(non_dominated.len() as u64) as usize;
                    Some(non_dominated[idx])
                } else {
                    self.select_official_enemy_target(actor)
                };
                if let Some(target) = target {
                    self.notify_active_ability(actor);
                    if sp_hit_milli > 0 {
                        self.gain_energy(actor, target, sp_hit_milli);
                    }
                    if self.roll_status(actor, target, chance_bp, true) {
                        self.apply_debuff(
                            actor,
                            target,
                            DebuffKind::Dominated { damage_ratio_bp },
                            0,
                            turns,
                        );
                    }
                    self.advance(target, 10_000);
                    self.finish_enemy_action();
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_yanqing_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::YanqingSummonSwords {
                speed_bonus_micros,
                break_hp_loss_bp: _,
            } => {
                self.notify_active_ability(actor);
                // ForceKill any existing Yanqing Flying Swords before summoning a fresh formation.
                let old_swords: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && matches!(
                                &self.plan.units[unit].kit,
                                Kit::OfficialEnemy(other)
                                    if other.enemy_id == "2002020" || other.enemy_id == "2002021"
                            )
                    })
                    .collect();
                for sword in old_swords {
                    self.units[sword].enemy_state.summon_owner = None;
                    self.confirm_defeat(actor, sword);
                }
                let mut summoned = Vec::new();
                for (enemy_id, delay_bp) in [("2002020", 0_u32), ("2002021", 5_000_u32)] {
                    let slots: Vec<_> = self
                        .enemies()
                        .filter(|&unit| {
                            self.units[unit].hp == 0
                                && self.units[unit].enemy_state.dormant_summon
                                && matches!(
                                    &self.plan.units[unit].kit,
                                    Kit::OfficialEnemy(other) if other.enemy_id == enemy_id
                                )
                        })
                        .take(2)
                        .collect();
                    for slot in slots {
                        self.activate_dormant_summon(actor, slot, false, Some(delay_bp));
                        if delay_bp == 0 {
                            self.units[slot].gauge_quanta = 0;
                        }
                        summoned.push(slot);
                    }
                }
                // Distribute secret weaknesses {Wind, Thunder, Imaginary} as {1, 1, 2} across the 4 swords.
                let doubled = match self.rng.below(3) {
                    0 => Element::Wind,
                    1 => Element::Thunder,
                    _ => Element::Imaginary,
                };
                let mut pool = vec![Element::Wind, Element::Thunder, Element::Imaginary, doubled];
                for sword in summoned {
                    if pool.is_empty() {
                        break;
                    }
                    let idx = self.rng.below(pool.len() as u64) as usize;
                    let elem = pool.swap_remove(idx);
                    let st = &mut self.units[sword].enemy_state;
                    st.yanqing_sword_secret_weakness = Some(elem);
                    st.dynamic_weaknesses = [false; Element::COUNT];
                }
                let state = &mut self.units[actor].enemy_state;
                state.yanqing_sword_formation_active = true;
                state.toughness_locked = true;
                state.speed_bonus_micros = speed_bonus_micros;
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::YanqingCharge => {
                self.notify_active_ability(actor);
                self.units[actor].enemy_state.enhanced_state = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_xuanlu_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::XuanluSummonTwig {
                enemy_id,
                delay_ratio_bp,
            } => {
                self.notify_active_ability(actor);
                let slot = self.enemies().find(|&unit| {
                    self.units[unit].hp == 0
                        && self.units[unit].enemy_state.dormant_summon
                        && matches!(
                            &self.plan.units[unit].kit,
                            Kit::OfficialEnemy(other) if other.enemy_id == enemy_id
                        )
                });
                if let Some(slot) = slot {
                    self.activate_dormant_summon(actor, slot, false, Some(delay_ratio_bp));
                    if delay_ratio_bp == 0 {
                        self.units[slot].gauge_quanta = 0;
                    }
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::XuanluDefenseLock {
                def_bonus_bp,
                turns,
            } => {
                self.notify_active_ability(actor);
                let normal_turns = self.units[actor].normal_turns;
                let state = &mut self.units[actor].enemy_state;
                state.temp_defense_bonus_bp = def_bonus_bp;
                state.temp_defense_expires_after_turn = normal_turns.saturating_add(turns);
                state.toughness_locked = true;
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::XuanluFlamboyantGore {
                base_multiplier_bp,
                per_minion_bonus_bp,
                sp_hit_milli,
            } => {
                let minion_count = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                    })
                    .count() as u32;
                let total_mult = u32::try_from(
                    u64::from(base_multiplier_bp).saturating_mul(10_000_u64.saturating_add(
                        u64::from(minion_count).saturating_mul(u64::from(per_minion_bonus_bp)),
                    )) / 10_000,
                )
                .unwrap_or(u32::MAX);
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        primary,
                        &targets,
                        Element::Thunder,
                        &[1_500, 1_700, 1_700, 1_700, 1_700, 1_700],
                        total_mult,
                        sp_hit_milli,
                        None,
                    );
                }
                self.units[actor].enemy_state.extra_action_enabled = false;
                let twigs: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                for twig in twigs {
                    self.confirm_defeat(actor, twig);
                }
                EnemyTurnFlow::EndTurn
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_hoolay_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::HoolayDevastation {
                ally_delay_bp,
                enemy_delay_bp,
                ally_multiplier_bp,
                enemy_multiplier_bp,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for &target in &targets {
                    self.delay_action(actor, target, ally_delay_bp as u16);
                }
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                    .collect();
                for &mate in &teammates {
                    self.delay_action(actor, mate, enemy_delay_bp as u16);
                }
                if let Some(&primary) = targets.first() {
                    self.resolve_official_enemy_split_aoe(
                        actor,
                        primary,
                        &targets,
                        Element::Thunder,
                        &[10_000],
                        ally_multiplier_bp,
                        0,
                        None,
                    );
                }
                // Massive Thunder damage to Hoolay's own wolf teammates (Skill04 params[3]=1000).
                if enemy_multiplier_bp > 0 {
                    for mate in teammates {
                        if self.units[mate].hp > 0 {
                            let dmg = u32::try_from(
                                u64::from(self.effective_attack(actor))
                                    .saturating_mul(u64::from(enemy_multiplier_bp))
                                    / 10_000,
                            )
                            .unwrap_or(u32::MAX);
                            let dealt = dmg.min(self.units[mate].hp);
                            self.units[mate].hp = self.units[mate].hp.saturating_sub(dealt);
                            if self.units[mate].hp == 0 {
                                self.confirm_defeat(actor, mate);
                            }
                        }
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
