//! Amphoreus boss: Aquila skill resolution.

use crate::{
    Element, EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{EnemyOnHit, EnemyTurnFlow, OfficialEnemyKit},
    },
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::amphoreus) fn resolve_aquila_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::AquilaP1SweepAttack { .. } | Skill::AquilaP1AoeAttack { .. } => {
                self.resolve_aquila_p1_attacks(actor, skill)
            }
            Skill::AquilaP1ChargeHelium { .. } | Skill::AquilaP1UnleashHelium { .. } => {
                self.resolve_aquila_p1_helium(actor, skill)
            }
            Skill::AquilaP2SweepAttack { .. } | Skill::AquilaP2AoeAttack { .. } => {
                self.resolve_aquila_p2_attacks(actor, skill)
            }
            Skill::AquilaP2ChargeIonized { .. } | Skill::AquilaP2UnleashThunder { .. } => {
                self.resolve_aquila_p2_thunder(actor, skill)
            }
            Skill::AquilaP3SingleCorrupt { .. } => self.resolve_aquila_p3(actor, kit, skill),
            Skill::AquilaP3SharedAoe { .. } => self.resolve_aquila_p3(actor, kit, skill),
            Skill::AquilaP3ChargeDarkTide => self.resolve_aquila_p3(actor, kit, skill),
            Skill::AquilaP3UnleashDarkTide { .. } => self.resolve_aquila_p3(actor, kit, skill),
        }
    }

    fn resolve_aquila_p1_attacks(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::AquilaP1SweepAttack {
                base_bp,
                temp_scale_bp,
                temp_add,
                sp_hit_milli,
            } => {
                self.aquila_add_temperature(actor, temp_add);
                self.aquila_repair_part(actor, false);
                let mult_bp = base_bp.saturating_add(
                    temp_scale_bp.saturating_mul(self.units[actor].enemy_state.aquila_temperature),
                );
                let living: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for &target in &living {
                    if self.can_enemy_target(target) {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Fire,
                            mult_bp,
                            sp_hit_milli,
                            None,
                        );
                    }
                }
                for _ in 0..2 {
                    if let Some(target) = self.select_official_enemy_target(actor) {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Fire,
                            mult_bp,
                            sp_hit_milli,
                            None,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::AquilaP1AoeAttack {
                base_bp,
                temp_scale_bp,
                temp_add,
                delay_bp,
                repair_both,
                sp_hit_milli,
            } => {
                self.aquila_add_temperature(actor, temp_add);
                if repair_both {
                    self.aquila_repair_part(actor, false);
                    self.aquila_repair_part(actor, true);
                } else {
                    self.aquila_repair_part(actor, true);
                }
                let temp = self.units[actor].enemy_state.aquila_temperature;
                let mult_bp = base_bp.saturating_add(temp_scale_bp.saturating_mul(temp));
                let on_hit = (delay_bp > 0).then(|| {
                    let scaled_delay = delay_bp
                        .saturating_add(u16::try_from(temp.saturating_mul(50)).unwrap_or(2_500))
                        .min(5_000);
                    EnemyOnHit::ActionDelay {
                        base_chance_bp: 10_000,
                        delay_bp: scaled_delay,
                    }
                });
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, mult_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Fire,
                        on_hit,
                    );
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_aquila_p1_helium(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::AquilaP1ChargeHelium { initial_helium } => {
                self.notify_active_ability(actor);
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.enhanced_state = true;
                    state.aquila_helium_flash = initial_helium;
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                for _ in 0..2 {
                    self.summon_specific_enemy(actor, "4012080", None);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::AquilaP1UnleashHelium {
                base_bp,
                sp_hit_milli,
            } => {
                let helium = std::mem::take(&mut self.units[actor].enemy_state.aquila_helium_flash);
                self.units[actor].enemy_state.enhanced_state = false;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if !targets.is_empty() {
                    let total_bp = base_bp
                        .saturating_mul(10_000_u32.saturating_add(u32::from(helium) * 1_000))
                        / 10_000;
                    let per_target_bp =
                        (total_bp / u32::try_from(targets.len()).unwrap_or(1)).max(1);
                    let hits: Vec<_> = targets
                        .iter()
                        .map(|&unit| (unit, per_target_bp, sp_hit_milli))
                        .collect();
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        targets[0],
                        &hits,
                        Element::Fire,
                        None,
                    );
                }
                self.aquila_add_temperature(actor, u32::from(helium));
                self.aquila_repair_part(actor, false);
                self.aquila_repair_part(actor, true);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_aquila_p2_attacks(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::AquilaP2SweepAttack {
                base_bp,
                thunder_add,
                sp_hit_milli,
            } => {
                self.aquila_add_thunder(actor, thunder_add);
                self.aquila_repair_part(actor, false);
                let living: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                for &target in &living {
                    if self.can_enemy_target(target) {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Thunder,
                            base_bp,
                            sp_hit_milli,
                            None,
                        );
                    }
                }
                for _ in 0..2 {
                    if let Some(target) = self.select_official_enemy_target(actor) {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Thunder,
                            base_bp,
                            sp_hit_milli,
                            None,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::AquilaP2AoeAttack {
                base_bp,
                thunder_add,
                repair_both,
                sp_hit_milli,
            } => {
                self.aquila_add_thunder(actor, thunder_add);
                if repair_both {
                    self.aquila_repair_part(actor, false);
                    self.aquila_repair_part(actor, true);
                } else {
                    self.aquila_repair_part(actor, true);
                }
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, base_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Thunder,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_aquila_p2_thunder(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::AquilaP2ChargeIonized { thunder_add } => {
                self.notify_active_ability(actor);
                self.aquila_add_thunder(actor, thunder_add);
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.enhanced_state = true;
                    state.aquila_ionized = true;
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                for _ in 0..2 {
                    self.summon_specific_enemy(actor, "4012080", None);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::AquilaP2UnleashThunder {
                base_bp,
                max_consume,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .map(|unit| (unit, base_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Thunder,
                        None,
                    );
                }
                let consumed = {
                    let dark = &mut self.units[actor].enemy_state.aquila_thunder_dark;
                    let take = (*dark).min(max_consume);
                    *dark = dark.saturating_sub(take);
                    take
                };
                for _ in 0..consumed {
                    if let Some(target) = self.select_official_enemy_target(actor) {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Thunder,
                            5_000,
                            0,
                            None,
                        );
                    }
                }
                self.aquila_repair_part(actor, false);
                self.aquila_repair_part(actor, true);
                let contested =
                    std::mem::take(&mut self.units[actor].enemy_state.aquila_thunder_light);
                self.units[actor].enemy_state.aquila_ionized = false;
                self.units[actor].enemy_state.enhanced_state = false;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                if contested > 0 && self.units[actor].hp > 0 {
                    self.aquila_deal_thunder_self_damage(actor, actor, contested);
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_aquila_p3(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::AquilaP3SingleCorrupt {
                base_bp,
                corruption,
                sp_hit_milli,
            } => {
                self.aquila_add_black_tide_sync(actor, 10);
                self.aquila_repair_part(actor, true);
                let sync = self.units[actor].enemy_state.aquila_black_tide_sync;
                let mult_bp =
                    base_bp.saturating_mul(10_000_u32.saturating_add(sync * 100)) / 10_000;
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Imaginary,
                        mult_bp,
                        sp_hit_milli,
                        None,
                    );
                    self.aquila_apply_corruption(target, corruption);
                }
                EnemyTurnFlow::Continue
            }
            Skill::AquilaP3SharedAoe {
                base_bp,
                sp_hit_milli,
            } => {
                self.aquila_add_black_tide_sync(actor, 10);
                self.aquila_repair_part(actor, false);
                let sync = self.units[actor].enemy_state.aquila_black_tide_sync;
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if !targets.is_empty() {
                    let total_bp =
                        base_bp.saturating_mul(10_000_u32.saturating_add(sync * 100)) / 10_000;
                    let per_target_bp =
                        (total_bp / u32::try_from(targets.len()).unwrap_or(1)).max(1);
                    let hits: Vec<_> = targets
                        .iter()
                        .map(|&unit| (unit, per_target_bp, sp_hit_milli))
                        .collect();
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        targets[0],
                        &hits,
                        Element::Imaginary,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::AquilaP3ChargeDarkTide => {
                self.notify_active_ability(actor);
                self.aquila_add_black_tide_sync(actor, 10);
                self.units[actor].enemy_state.enhanced_state = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.aquila_repair_part(actor, false);
                self.aquila_repair_part(actor, true);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::AquilaP3UnleashDarkTide {
                base_bp,
                corruption,
                sp_hit_milli,
            } => {
                self.aquila_add_black_tide_sync(actor, 10);
                self.units[actor].enemy_state.enhanced_state = false;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                let sync = self.units[actor].enemy_state.aquila_black_tide_sync;
                let mult_bp =
                    base_bp.saturating_mul(10_000_u32.saturating_add(sync * 100)) / 10_000;
                let targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if !targets.is_empty() {
                    let hits: Vec<_> = targets
                        .iter()
                        .map(|&unit| (unit, mult_bp, sp_hit_milli))
                        .collect();
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        targets[0],
                        &hits,
                        Element::Imaginary,
                        None,
                    );
                    for target in targets {
                        self.aquila_apply_corruption(target, corruption);
                    }
                }
                self.aquila_repair_part(actor, false);
                self.aquila_repair_part(actor, true);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
