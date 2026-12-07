//! Erxiang elites (XpElite0203, W5Eater, W5Snakeman, W4Claymore04) skill resolution.

use crate::{
    EventKind, StatusKind,
    battle::{
        Battle, Kit,
        enemy::{EnemyPassiveKind, EnemyTurnFlow, OfficialEnemyKit, runtime::EaterDevourState},
        support::percentage_of,
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::erxiang) fn resolve_erxiang_elites_b_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::XpEliteBounce { .. } => {
                self.resolve_erxiang_elites_b_skill_part1(actor, kit, skill)
            }
            Skill::XpEliteCharge | Skill::XpEliteSpiral { .. } | Skill::W5EaterBite { .. } => {
                self.resolve_erxiang_elites_b_skill_part2(actor, skill)
            }
            Skill::W5EaterDevour { .. } | Skill::W5EaterFeast { .. } => {
                self.resolve_erxiang_elites_b_skill_part3(actor, skill)
            }
            Skill::W5SnakemanBreath { .. } | Skill::W5SnakemanCharge => {
                self.resolve_erxiang_elites_b_skill_part4(actor, skill)
            }
            Skill::W5SnakemanCommunion { .. } | Skill::W4ClaymoreSummon { .. } => {
                self.resolve_erxiang_elites_b_skill_part5(actor, skill)
            }
            Skill::W4ClaymoreCharge { .. } | Skill::W4ClaymoreAnnihilate { .. } => {
                self.resolve_erxiang_elites_b_skill_part6(actor, skill)
            }
        }
    }

    fn resolve_erxiang_elites_b_skill_part1(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::XpEliteBounce {
                element,
                multiplier_bp,
                sp_hit_milli,
                elation_chance_bp,
                assist_ratio_bp,
                basic_sp_chance_bp,
            } => {
                self.notify_active_ability(actor);
                self.enemy_action = Some(actor);
                let assist_count = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].hp > 0
                            && self.units[unit].toughness > 0
                            && !self.is_crowd_controlled(unit)
                            && matches!(
                                &self.plan.units[unit].kit,
                                Kit::OfficialEnemy(other)
                                    if matches!(other.passive, EnemyPassiveKind::XpEliteSplit { .. })
                            )
                    })
                    .count()
                    .min(4);
                let assist_mult = percentage_of(multiplier_bp, assist_ratio_bp);
                let assist_sp = percentage_of(sp_hit_milli, assist_ratio_bp);
                let assist_chance = percentage_of(elation_chance_bp, assist_ratio_bp);
                let mut last_main: Option<usize> = None;
                for bounce_idx in 0..4_u8 {
                    let target = if bounce_idx == 0 {
                        if let Some(taunter) = self.taunted_enemy_source(actor)
                            && self.can_enemy_target(taunter)
                        {
                            Some(taunter)
                        } else {
                            self.random_party_target_matching(|this, unit| {
                                !this.has_elation_control(unit)
                            })
                            .or_else(|| self.random_enemy_target())
                        }
                    } else if bounce_idx < 3 {
                        self.random_party_target_matching(|this, unit| {
                            !this.has_elation_control(unit) && Some(unit) != last_main
                        })
                        .or_else(|| {
                            self.random_party_target_matching(|_, unit| Some(unit) != last_main)
                        })
                        .or_else(|| self.random_enemy_target())
                    } else {
                        self.random_enemy_target()
                    };
                    let Some(target) = target else {
                        break;
                    };
                    last_main = Some(target);
                    self.enemy_damage_hit(actor, target, element, multiplier_bp, sp_hit_milli);
                    if self.units[target].hp > 0
                        && (elation_chance_bp >= 10_000
                            || self.rng.below(10_000) < u64::from(elation_chance_bp))
                    {
                        self.apply_elation_control(actor, target, basic_sp_chance_bp);
                    }
                    for _ in 0..assist_count {
                        let assist_target = self
                            .random_party_target_matching(|_, unit| unit != target)
                            .or_else(|| self.random_enemy_target());
                        let Some(assist_target) = assist_target else {
                            break;
                        };
                        self.enemy_damage_hit(
                            actor,
                            assist_target,
                            element,
                            assist_mult,
                            assist_sp,
                        );
                        if self.units[assist_target].hp > 0
                            && (assist_chance >= 10_000
                                || self.rng.below(10_000) < u64::from(assist_chance))
                        {
                            self.apply_elation_control(actor, assist_target, basic_sp_chance_bp);
                        }
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_elites_b_skill_part2(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::XpEliteCharge => {
                self.notify_active_ability(actor);
                if !self.units[actor].enemy_state.enhanced_state {
                    self.units[actor].enemy_state.enhanced_state = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                // Skill03_Phase01 removes OneMore, ending the turn.
                EnemyTurnFlow::EndTurn
            }
            Skill::XpEliteSpiral {
                element,
                multiplier_bp,
                sp_hit_milli,
                elation_delay_bp,
                sp_drain,
            } => {
                self.notify_active_ability(actor);
                self.enemy_action = Some(actor);
                if std::mem::replace(&mut self.units[actor].enemy_state.enhanced_state, false) {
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
                    let had_elation = self.has_elation_control(target);
                    self.enemy_damage_hit(actor, target, element, multiplier_bp, sp_hit_milli);
                    if had_elation {
                        self.remove_elation_control(target);
                        self.skill_points = self.skill_points.saturating_sub(sp_drain);
                        if self.units[target].hp > 0 && elation_delay_bp > 0 {
                            self.delay_action(actor, target, elation_delay_bp);
                        }
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::W5EaterBite {
                element,
                multiplier_bp,
                hit_splits_bp,
                sp_hit_milli,
                on_hit,
            } => {
                self.notify_active_ability(actor);
                self.enemy_action = Some(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    for &split_bp in &hit_splits_bp {
                        if self.units[target].hp == 0 {
                            break;
                        }
                        let hit_mult = percentage_of(multiplier_bp, split_bp);
                        let hit_sp = percentage_of(sp_hit_milli, split_bp);
                        self.enemy_damage_hit(actor, target, element, hit_mult, hit_sp);
                    }
                    if self.units[target].hp > 0
                        && let Some(effect) = on_hit
                    {
                        self.apply_enemy_on_hit_effect(actor, target, effect, false);
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_elites_b_skill_part3(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::W5EaterDevour {
                dirty_hp_ratio_bp,
                steal_atk_ratio_bp,
                steal_atk_cap,
                max_count,
                self_atk_buff_bp,
                return_atk_ratio_bp,
                return_atk_turns,
            } => {
                self.notify_active_ability(actor);
                if let Some(victim) = self.select_eater_devour_target(actor) {
                    let base_atk = self.plan.units[victim].stats.base_attack;
                    let stolen_atk = percentage_of(base_atk, steal_atk_ratio_bp).min(steal_atk_cap);
                    self.units[actor].enemy_state.eater_devour = Some(EaterDevourState {
                        victim,
                        count: max_count,
                        max_count,
                        stolen_atk,
                        dirty_hp_ratio_bp,
                        atk_buff_bp: self_atk_buff_bp,
                        return_atk_ratio_bp,
                        return_atk_turns,
                    });
                    self.units[actor].enemy_state.attack_bonus_bp = self_atk_buff_bp;
                    let new_max = self.effective_max_hp(victim);
                    if self.units[victim].hp > new_max {
                        self.units[victim].hp = new_max;
                    }
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                    self.emit(
                        EventKind::StatusApplied(StatusKind::PranaSiphon),
                        Some(actor),
                        Some(victim),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::W5EaterFeast {
                element,
                multiplier_bp,
                hits,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                self.enemy_action = Some(actor);
                let hit_count = u32::from(hits.max(1));
                let per_hit_mult = multiplier_bp / hit_count;
                let per_hit_sp = sp_hit_milli / hit_count;
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for _ in 0..hits {
                    for &target in &targets {
                        if self.units[target].hp > 0 {
                            self.enemy_damage_hit(actor, target, element, per_hit_mult, per_hit_sp);
                        }
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_elites_b_skill_part4(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::W5SnakemanBreath {
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                hits,
                sp_hit_milli,
                fossil_chance_bp,
                fatigue_bp,
                fossil_turns,
            } => {
                self.notify_active_ability(actor);
                self.enemy_action = Some(actor);
                let main = if let Some(taunter) = self.taunted_enemy_source(actor)
                    && self.can_enemy_target(taunter)
                {
                    Some(taunter)
                } else {
                    self.random_party_target_matching(|this, unit| !this.has_beast_venom(unit))
                        .or_else(|| self.select_official_enemy_target(actor))
                };
                if let Some(main) = main {
                    let hit_count = u32::from(hits.max(1));
                    let blast_targets = self.blast_enemy_targets(
                        main,
                        main_multiplier_bp / hit_count,
                        adjacent_multiplier_bp / hit_count,
                        sp_hit_milli / hit_count,
                        sp_hit_milli / hit_count,
                    );
                    for _ in 0..hits {
                        for &(target, mult, sp) in &blast_targets {
                            if self.units[target].hp > 0 {
                                self.enemy_damage_hit(actor, target, element, mult, sp);
                            }
                        }
                    }
                    for &(target, _, _) in &blast_targets {
                        if self.units[target].hp > 0
                            && self.roll_status(actor, target, fossil_chance_bp, false)
                        {
                            self.apply_beast_venom(actor, target, fatigue_bp, fossil_turns);
                        }
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::W5SnakemanCharge => {
                self.notify_active_ability(actor);
                if !self.units[actor].enemy_state.enhanced_state {
                    self.units[actor].enemy_state.enhanced_state = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_elites_b_skill_part5(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::W5SnakemanCommunion {
                element,
                multiplier_bp,
                hits,
                sp_hit_milli,
                paralyze_turns,
                energy_drain_milli,
            } => {
                self.notify_active_ability(actor);
                self.enemy_action = Some(actor);
                if std::mem::replace(&mut self.units[actor].enemy_state.enhanced_state, false) {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                let hit_count = u32::from(hits.max(1));
                let per_hit_mult = multiplier_bp / hit_count;
                let per_hit_sp = sp_hit_milli / hit_count;
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for _ in 0..hits {
                    for &target in &targets {
                        if self.units[target].hp > 0 {
                            self.enemy_damage_hit(actor, target, element, per_hit_mult, per_hit_sp);
                        }
                    }
                }
                for target in targets {
                    if self.units[target].hp > 0 && self.has_beast_venom(target) {
                        self.remove_beast_venom(target);
                        self.apply_beast_paralyze(actor, target, paralyze_turns);
                        self.units[target].energy_milli = self.units[target]
                            .energy_milli
                            .saturating_sub(energy_drain_milli);
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::W4ClaymoreSummon { delay_ratios_bp } => {
                self.notify_active_ability(actor);
                let living = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                let to_spawn = 5_usize.saturating_sub(living).min(delay_ratios_bp.len());
                let owner_prefix = format!("{}:summon:", self.plan.units[actor].id);
                let candidates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != actor
                            && self.units[unit].enemy_state.dormant_summon
                            && self.units[unit].hp == 0
                            && self.plan.units[unit].id.starts_with(&owner_prefix)
                    })
                    .take(to_spawn)
                    .collect();
                for (spawn_idx, slot) in candidates.into_iter().enumerate() {
                    let delay_bp = delay_ratios_bp[spawn_idx];
                    self.activate_dormant_summon(actor, slot, false, Some(delay_bp));
                    if delay_bp == 0 {
                        self.units[slot].gauge_quanta = 0;
                    }
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_elites_b_skill_part6(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::W4ClaymoreCharge { honor_layers } => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                state.enhanced_state = true;
                state.beacon_honor_layers = honor_layers;
                state.beacon_max_honor_layers = honor_layers;
                self.sync_beacon_charge_buffs(actor);
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::W4ClaymoreAnnihilate {
                element,
                base_multiplier_bp,
                per_honor_bonus_bp,
                hits,
                sp_hit_milli,
                delay_bp,
            } => {
                self.notify_active_ability(actor);
                self.enemy_action = Some(actor);
                self.units[actor].enemy_state.beacon_in_skill04 = true;
                let layers = u32::from(self.units[actor].enemy_state.beacon_honor_layers);
                let total_mult_bp = u32::try_from(
                    u128::from(base_multiplier_bp)
                        * u128::from(
                            10_000_u32.saturating_add(per_honor_bonus_bp.saturating_mul(layers)),
                        )
                        / 10_000,
                )
                .unwrap_or(u32::MAX);
                let hit_count = u32::from(hits.max(1));
                let per_hit_mult = total_mult_bp / hit_count;
                let per_hit_sp = sp_hit_milli / hit_count;
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for _ in 0..hits {
                    for &target in &targets {
                        if self.units[target].hp > 0 {
                            self.enemy_damage_hit(actor, target, element, per_hit_mult, per_hit_sp);
                        }
                    }
                }
                for target in targets {
                    if self.units[target].hp > 0 && delay_bp > 0 {
                        self.delay_action(actor, target, delay_bp);
                    }
                }
                self.clear_beacon_charge_state(actor);
                self.units[actor].enemy_state.beacon_in_skill04 = false;
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
