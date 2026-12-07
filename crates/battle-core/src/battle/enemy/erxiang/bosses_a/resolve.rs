//! Erxiang bosses (SparkleCon, PomPomKing, MurataPainter) skill resolution.

use crate::{
    Element, EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{EnemyTurnFlow, OfficialEnemyKit},
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::erxiang) fn resolve_erxiang_bosses_a_skill(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::SparkleConOpenPk { .. }
            | Skill::SparkleConPushStream { .. }
            | Skill::PomPomKingAoEPunchline { .. }
            | Skill::PomPomKingSteamWash { .. }
            | Skill::PomPomKingSoapBubbles { .. } => {
                self.resolve_erxiang_bosses_a_skill_part1(actor, skill)
            }
            Skill::PomPomKingPrepareDuty
            | Skill::PomPomKingSaturatedClean { .. }
            | Skill::MurataPainterEmberSingle { .. } => {
                self.resolve_erxiang_bosses_a_skill_part2(actor, skill)
            }
            Skill::MurataPainterInfernoSingle { .. } | Skill::MurataPainterInfernoDual { .. } => {
                self.resolve_erxiang_bosses_a_skill_part3(actor, skill)
            }
            Skill::MurataPainterSummonEnhance { .. } => {
                self.resolve_erxiang_bosses_a_skill_part4(actor, skill)
            }
            Skill::MurataPainterSkyTowerAoe { .. } => {
                self.resolve_erxiang_bosses_a_skill_part5(actor, skill)
            }
        }
    }

    fn resolve_erxiang_bosses_a_skill_part1(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::SparkleConOpenPk { main_dr_bp } => {
                self.sparkle_con_open_pk(actor, main_dr_bp);
                EnemyTurnFlow::Continue
            }
            Skill::SparkleConPushStream {
                advance_bp,
                dmg_boost_bp,
                turns,
            } => {
                self.sparkle_con_push_stream(actor, advance_bp, dmg_boost_bp, turns);
                EnemyTurnFlow::Continue
            }
            Skill::PomPomKingAoEPunchline {
                element,
                multiplier_bp,
                sp_hit_milli,
                punchline,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                self.grant_punchline_from_enemy(actor, punchline);
                EnemyTurnFlow::Continue
            }
            Skill::PomPomKingSteamWash {
                dmg_boost_bp,
                stacks,
                dr_bp,
            } => {
                let state = &mut self.units[actor].enemy_state;
                state.pom_pom_king_steam_active = true;
                state.pom_pom_king_antibacterial_stacks = stacks;
                state.enhanced_state = true;
                state.enhanced_damage_bonus_bp = dmg_boost_bp;
                state.damage_reduction_bp = dr_bp;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }
            Skill::PomPomKingSoapBubbles {
                element,
                multiplier_bp,
                sp_hit_milli,
                punchline,
                labor_turns,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                for unit in self.party_units() {
                    if self.units[unit].hp > 0 && self.can_enemy_target(unit) {
                        self.units[unit].pom_pom_king_labor_joy_turns = labor_turns.max(1);
                    }
                }
                self.grant_punchline_from_enemy(actor, punchline);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_bosses_a_skill_part2(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::PomPomKingPrepareDuty => {
                let state = &mut self.units[actor].enemy_state;
                state.pom_pom_king_charged = true;
                state.toughness_locked = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                EnemyTurnFlow::Continue
            }
            Skill::PomPomKingSaturatedClean {
                element,
                multiplier_bp,
                sp_hit_milli,
                punchline,
            } => {
                let was_charged = std::mem::replace(
                    &mut self.units[actor].enemy_state.pom_pom_king_charged,
                    false,
                );
                self.units[actor].enemy_state.toughness_locked = false;
                if was_charged {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                self.grant_punchline_from_enemy(actor, punchline);
                EnemyTurnFlow::Continue
            }
            Skill::MurataPainterEmberSingle {
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let hits = [(target, multiplier_bp, sp_hit_milli)];
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        target,
                        &hits,
                        Element::Fire,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_bosses_a_skill_part3(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::MurataPainterInfernoSingle {
                multiplier_bp,
                inferno_turns,
                inferno_chance_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    let hits = [(target, multiplier_bp, sp_hit_milli)];
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        target,
                        &hits,
                        Element::Fire,
                        None,
                    );
                    self.murata_painter_apply_inferno(
                        actor,
                        target,
                        inferno_turns,
                        inferno_chance_bp,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::MurataPainterInfernoDual {
                multiplier_bp,
                inferno_turns,
                inferno_chance_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                let mut candidates: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let mut chosen = Vec::new();
                while !candidates.is_empty() && chosen.len() < 2 {
                    let idx = self.rng.below(candidates.len() as u64) as usize;
                    chosen.push(candidates.swap_remove(idx));
                }
                if let Some(&primary) = chosen.first() {
                    let hits: Vec<_> = chosen
                        .iter()
                        .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                        .collect();
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &hits,
                        Element::Fire,
                        None,
                    );
                    for &unit in &chosen {
                        self.murata_painter_apply_inferno(
                            actor,
                            unit,
                            inferno_turns,
                            inferno_chance_bp,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_bosses_a_skill_part4(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::MurataPainterSummonEnhance {
                hp_per_stack_bp,
                dmg_per_stack_bp,
                death_boss_hp_bp,
                death_sp_gain,
            } => {
                self.notify_active_ability(actor);
                self.summon_specific_enemy(actor, "502302001", None);
                let summons: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(actor)
                            && self.is_official_enemy_id(unit, "502302001")
                    })
                    .collect();
                for summon in summons {
                    let (new_stacks, old_max_hp) = {
                        let old_max = self.effective_max_hp(summon);
                        let state = &mut self.units[summon].enemy_state;
                        state.murata_painter_enhance_stacks =
                            state.murata_painter_enhance_stacks.saturating_add(1).min(9);
                        state.murata_painter_enhance_hp_bp = hp_per_stack_bp;
                        state.murata_painter_enhance_dmg_bp = dmg_per_stack_bp;
                        state.murata_painter_enhance_death_boss_hp_bp = death_boss_hp_bp;
                        state.murata_painter_enhance_death_sp = death_sp_gain;
                        state.max_hp_scale_bp = 10_000_u32.saturating_add(
                            u32::from(state.murata_painter_enhance_stacks)
                                .saturating_mul(hp_per_stack_bp),
                        );
                        (state.murata_painter_enhance_stacks, old_max)
                    };
                    let new_max = self.effective_max_hp(summon);
                    let hp_gain = new_max.saturating_sub(old_max_hp);
                    if hp_gain > 0 {
                        let after_hp = self.units[summon].hp.saturating_add(hp_gain).min(new_max);
                        self.units[summon].hp = after_hp;
                    }
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(summon),
                    );
                    if new_stacks >= 2 {
                        self.advance_ally_immediate(actor, summon);
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_bosses_a_skill_part5(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::MurataPainterSkyTowerAoe {
                multiplier_bp,
                inferno_turns,
                inferno_chance_bp,
                sp_hit_milli,
            } => {
                self.notify_active_ability(actor);
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if let Some(&primary) = targets.first() {
                    let hits: Vec<_> = targets
                        .iter()
                        .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                        .collect();
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &hits,
                        Element::Fire,
                        None,
                    );
                    for &unit in &targets {
                        self.murata_painter_apply_inferno(
                            actor,
                            unit,
                            inferno_turns,
                            inferno_chance_bp,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
