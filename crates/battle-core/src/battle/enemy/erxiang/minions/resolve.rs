//! Erxiang minions skill resolution.

use crate::{
    DamageKind, EventKind, StatusKind,
    battle::{
        Battle, Kit,
        enemy::{EnemyOnHit, EnemyPassiveKind, EnemyTurnFlow, OfficialEnemyKit},
        resolve::{DamageScale, Hit},
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::erxiang) fn resolve_erxiang_minions_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::LoyalGuard { .. } | Skill::CivilianMechCharge => {
                self.resolve_erxiang_minions_skill_part1(actor, kit, skill)
            }
            Skill::CivilianMechWindmillPunch { .. } => {
                self.resolve_erxiang_minions_skill_part2(actor, kit, skill)
            }
        }
    }

    fn resolve_erxiang_minions_skill_part1(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::LoyalGuard { punchline_gain } => {
                self.notify_active_ability(actor);
                let mut best: Option<(usize, u8)> = None;
                for unit in self.enemies() {
                    if unit == actor
                        || self.units[unit].hp == 0
                        || self.units[unit].enemy_state.dormant_summon
                        || self.units[unit].enemy_state.guarded_by.is_some()
                    {
                        continue;
                    }
                    let rank = match &self.plan.units[unit].kit {
                        Kit::OfficialEnemy(other) => other.rank_tier,
                        _ => 1,
                    };
                    if rank > 3 {
                        continue;
                    }
                    if best.is_none_or(|(_, best_rank)| rank > best_rank) {
                        best = Some((unit, rank));
                    }
                }
                if let Some((chosen, _)) = best {
                    let state = &mut self.units[chosen].enemy_state;
                    state.guarded_by = Some((actor, punchline_gain));
                    state.guard_triggered_in_attack = false;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(chosen),
                    );
                }
                self.finish_enemy_action();
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            Skill::CivilianMechCharge => {
                self.notify_active_ability(actor);
                let state = &mut self.units[actor].enemy_state;
                let was_enhanced = state.enhanced_state;
                state.enhanced_state = true;
                state.aux_flag = false;
                state.aux_counter = 0;
                if !was_enhanced {
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                self.resolve_follow_ups();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_erxiang_minions_skill_part2(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::CivilianMechWindmillPunch {
                element,
                multiplier_bp,
                sp_hit_milli,
                shake_chance_bp,
                shake_delay_bp,
                normal_punchline,
            } => {
                let (was_enhanced, was_attacked, is_traitor) = {
                    let state = &mut self.units[actor].enemy_state;
                    let enhanced = std::mem::replace(&mut state.enhanced_state, false);
                    let attacked = std::mem::replace(&mut state.aux_flag, false);
                    let traitor = std::mem::replace(&mut state.aux_counter, 0) >= 1;
                    (enhanced, attacked, traitor)
                };
                if was_enhanced {
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
                let living_teammates = self
                    .enemies()
                    .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                    .count();
                let adjacent_enemies: Vec<_> = self
                    .adjacent_enemies(actor)
                    .filter(|&unit| self.is_targetable(unit))
                    .collect();
                let friendly_fire_spec = match &self.plan.units[actor].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::CivilianMechFoeMalfunction {
                            friendly_fire_max_hp_bp,
                            friendly_fire_toughness,
                            friendly_fire_punchline,
                            ..
                        } => Some((
                            friendly_fire_max_hp_bp,
                            friendly_fire_toughness,
                            friendly_fire_punchline,
                        )),
                        _ => None,
                    },
                    _ => None,
                };
                if was_attacked
                    && is_traitor
                    && living_teammates >= 1
                    && !adjacent_enemies.is_empty()
                    && let Some((max_hp_bp, toughness, punchline)) = friendly_fire_spec
                {
                    let slot = self.rng.below(adjacent_enemies.len() as u64) as usize;
                    let victim = adjacent_enemies[slot];
                    self.notify_active_ability(actor);
                    self.begin_attack();
                    self.emit(EventKind::EnemyAttack, Some(actor), Some(victim));
                    self.enemy_action = Some(actor);
                    self.strike(
                        actor,
                        victim,
                        DamageKind::Direct,
                        Hit {
                            element,
                            multiplier_bp: max_hp_bp,
                            toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                    self.finish_enemy_action();
                    if punchline > 0 {
                        self.add_punchline(actor, punchline);
                    }
                    self.resolve_follow_ups();
                } else if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        Some(EnemyOnHit::StrongReverberation {
                            base_chance_bp: shake_chance_bp,
                            delay_bp: shake_delay_bp,
                            turns: 1,
                        }),
                    );
                    if normal_punchline > 0 {
                        self.add_punchline(actor, normal_punchline);
                    }
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
