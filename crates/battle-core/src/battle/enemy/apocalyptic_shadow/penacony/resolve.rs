//! Apocalyptic Shadow Penacony boss and summon skill resolution.

use crate::{
    EventKind, StatusKind,
    battle::{
        Battle,
        enemy::{EnemyDotScale, EnemyOnHit, EnemyTurnFlow, OfficialEnemyKit},
        resolve::gauge_for,
        support::percentage_of,
    },
    fixture::Element,
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::apocalyptic_shadow) fn resolve_as_penacony_skill(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::BanacademicPerformance { .. } | Skill::BanacademicStaffAction { .. } => {
                self.resolve_as_banacademic_skill(actor, skill)
            }
            Skill::ArgentiSummonStance { .. }
            | Skill::ArgentiSpearSweep { .. }
            | Skill::ArgentiShieldReturn { .. }
            | Skill::ArgentiAwardCharge
            | Skill::ArgentiUnstoppableFate { .. }
            | Skill::ArgentiSoulReclaim { .. }
            | Skill::ArgentiStatueAction { .. } => self.resolve_as_argenti_skill(actor, skill),
            Skill::SundayCharge { .. }
            | Skill::SundayChorusAttack { .. }
            | Skill::SundayInTheLight { .. }
            | Skill::SundayAlienDream
            | Skill::SundayWordCharge
            | Skill::SundayWordUnleash { .. } => self.resolve_as_sunday_skill(actor, skill),
            Skill::AventurineBounce { .. }
            | Skill::AventurineCommission { .. }
            | Skill::AventurineActivateDice { .. }
            | Skill::AventurineAllInAttack { .. }
            | Skill::AventurineDoubleLuckDepart => self.resolve_as_aventurine_skill(actor, skill),
        }
    }

    fn resolve_as_banacademic_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::BanacademicPerformance {
                multiplier_bp,
                burn_chance_bp,
                burn_mult_bp,
                burn_turns,
                atk_buff_bp,
            } => {
                let staff: Vec<_> = self
                    .enemies()
                    .filter(|&u| u != actor && self.units[u].hp > 0)
                    .collect();
                for member in staff {
                    let max_t = self.plan.units[member].kit.max_toughness();
                    if self.units[member].toughness == 0 {
                        self.set_toughness(actor, member, max_t);
                    }
                    self.units[member].frozen = None;
                    self.units[member].entanglement = None;
                    self.units[member].enemy_state.enhanced_state = true;
                    self.units[member].enemy_state.aux_counter = 0;
                    self.units[member].enemy_state.attack_bonus_bp = self.units[member]
                        .enemy_state
                        .attack_bonus_bp
                        .saturating_add(atk_buff_bp);
                }
                self.skill_points = self.skill_points.saturating_sub(1);
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .collect();
                let targets: Vec<_> = allies.iter().map(|&u| (u, multiplier_bp, 10_000)).collect();
                let on_hit = Some(EnemyOnHit::Dot {
                    element: Element::Fire,
                    scale: EnemyDotScale::Attack(burn_mult_bp),
                    base_chance_bp: burn_chance_bp,
                    turns: burn_turns,
                });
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
            Skill::BanacademicStaffAction {
                staff_kind,
                multiplier_bp,
                adjacent_bp,
                sp_hit_milli,
                param_bp,
            } => {
                if !self.units[actor].enemy_state.enhanced_state {
                    self.units[actor].enemy_state.enhanced_state = true;
                    self.units[actor].enemy_state.aux_counter = 0;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                    self.finish_enemy_action();
                    return EnemyTurnFlow::Continue;
                }
                self.resolve_banacademic_classroom_skill(
                    actor,
                    staff_kind,
                    multiplier_bp,
                    adjacent_bp,
                    sp_hit_milli,
                    param_bp,
                );
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_banacademic_classroom_skill(
        &mut self,
        actor: usize,
        staff_kind: u8,
        multiplier_bp: u32,
        adjacent_bp: u32,
        sp_hit_milli: u32,
        param_bp: u32,
    ) {
        match staff_kind {
            0 => {
                self.skill_points = self.skill_points.saturating_sub(1);
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        Element::Physical,
                        multiplier_bp,
                        sp_hit_milli,
                        None,
                    );
                }
            }
            1 => {
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .collect();
                let targets: Vec<_> = allies.iter().map(|&u| (u, multiplier_bp, 0)).collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Quantum,
                        None,
                    );
                }
                for ally in allies {
                    self.units[ally].energy_milli =
                        self.units[ally].energy_milli.saturating_sub(param_bp);
                }
            }
            2 => {
                if let Some(primary) = self.select_official_enemy_target(actor) {
                    let mut targets = vec![(primary, multiplier_bp, sp_hit_milli)];
                    for adj in self.as_adjacent_allies(primary) {
                        targets.push((adj, adjacent_bp, sp_hit_milli));
                    }
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Fire,
                        None,
                    );
                }
            }
            _ => {
                let delta = gauge_for(u16::try_from(param_bp).unwrap_or(5_000));
                let enemies: Vec<_> = self
                    .enemies()
                    .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
                    .collect();
                for enemy in enemies {
                    let next = self.units[enemy].gauge_quanta.saturating_sub(delta);
                    self.shift_gauge(actor, enemy, next, true);
                }
                self.finish_enemy_action();
            }
        }
    }

    fn resolve_as_argenti_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::ArgentiSummonStance { stance, statue_id } => {
                self.units[actor].enemy_state.as_argenti_stance = stance;
                let alive = self
                    .enemies()
                    .filter(|&u| u != actor && self.units[u].hp > 0)
                    .count();
                let to_spawn = 4usize.saturating_sub(alive);
                let phase2 = self.units[actor].enemy_state.boss_phase >= 2;
                for i in 0..to_spawn {
                    let before_len = self.units.len();
                    self.summon_specific_enemy(actor, statue_id, None);
                    if self.units.len() > before_len && (phase2 || i == 0) {
                        self.units[before_len].enemy_state.enhanced_state = true;
                    }
                }
                self.as_argenti_refresh_crowd_buff(actor);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::ArgentiSpearSweep {
                multiplier_bp,
                sp_hit_milli,
            }
            | Skill::ArgentiShieldReturn {
                multiplier_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .map(|u| (u, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Physical,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::ArgentiAwardCharge => {
                self.units[actor].departed = true;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::ArgentiUnstoppableFate {
                base_mult_bp,
                per_laurel_bp,
                sp_hit_milli,
            } => {
                self.units[actor].departed = false;
                let laurels = u32::from(self.units[actor].enemy_state.as_argenti_laurels);
                self.units[actor].enemy_state.as_argenti_laurels = 0;
                let total_mult = base_mult_bp.saturating_add(per_laurel_bp.saturating_mul(laurels));
                let targets: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .map(|u| (u, total_mult, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Physical,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            Skill::ArgentiSoulReclaim { per_statue_dmg_bp } => {
                let statues: Vec<_> = self
                    .enemies()
                    .filter(|&u| {
                        u != actor
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.enhanced_state
                    })
                    .collect();
                let count = u32::try_from(statues.len()).unwrap_or(4);
                for statue in statues {
                    self.units[statue].enemy_state.enhanced_state = false;
                }
                if count > 0 {
                    let bonus = per_statue_dmg_bp.saturating_mul(count);
                    self.units[actor].enemy_state.enhanced_damage_bonus_bp = self.units[actor]
                        .enemy_state
                        .enhanced_damage_bonus_bp
                        .saturating_add(bonus);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::ArgentiStatueAction {
                statue_kind,
                normal_bp,
                soulfreed_bp,
                sp_hit_milli,
            } => {
                self.resolve_as_argenti_statue_action(
                    actor,
                    statue_kind,
                    normal_bp,
                    soulfreed_bp,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_argenti_statue_action(
        &mut self,
        actor: usize,
        statue_kind: u8,
        normal_bp: u32,
        soulfreed_bp: u32,
        sp_hit_milli: u32,
    ) {
        let val = if self.units[actor].enemy_state.enhanced_state {
            soulfreed_bp
        } else {
            normal_bp
        };
        match statue_kind {
            1 => {
                let targets: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .map(|u| (u, val, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Physical,
                        None,
                    );
                }
            }
            2 => {
                self.units[actor].enemy_state.barrier_active = true;
                self.finish_enemy_action();
            }
            _ => {
                if let Some(boss) = self.units[actor].enemy_state.summon_owner
                    && self.units[boss].hp > 0
                {
                    self.units[boss].enemy_state.as_argenti_laurels = self.units[boss]
                        .enemy_state
                        .as_argenti_laurels
                        .saturating_add(1);
                }
                self.finish_enemy_action();
            }
        }
    }

    fn resolve_as_sunday_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::SundayCharge { recover_echoes } => {
                if recover_echoes {
                    self.as_sunday_recover_echoes(actor);
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::SundayChorusAttack {
                aoe,
                boss_mult_bp,
                echo_mult_bp,
                fail_toughness,
                sp_hit_milli,
            } => {
                self.resolve_as_sunday_chorus(
                    actor,
                    aoe,
                    boss_mult_bp,
                    echo_mult_bp,
                    fail_toughness,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            Skill::SundayInTheLight {
                shield_hp_bp,
                dmg_bonus_bp,
            } => {
                let shield = percentage_of(self.effective_max_hp(actor), shield_hp_bp).max(1);
                self.units[actor].enemy_state.barrier_active = shield > 0;
                self.units[actor].enemy_state.enhanced_damage_bonus_bp = self.units[actor]
                    .enemy_state
                    .enhanced_damage_bonus_bp
                    .saturating_add(dmg_bonus_bp);
                self.as_sunday_recover_echoes(actor);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::SundayAlienDream => {
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.apply_enemy_on_hit_effect(
                        actor,
                        target,
                        EnemyOnHit::Imprisonment {
                            base_chance_bp: 10_000,
                            delay_bp: 2_000,
                            slow_bp: 1_000,
                        },
                        false,
                    );
                }
                self.as_sunday_recover_echoes(actor);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::SundayWordCharge => {
                self.units[actor].enemy_state.aux_counter =
                    self.units[actor].enemy_state.aux_counter.saturating_sub(1);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::SundayWordUnleash {
                multiplier_bp,
                sp_hit_milli,
            } => {
                let targets: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .map(|u| (u, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Imaginary,
                        None,
                    );
                }
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_aventurine_skill(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::AventurineBounce {
                multiplier_bp,
                p1_hits,
                p2_hits,
                sp_hit_milli,
            } => {
                let hits = if self.units[actor].enemy_state.boss_phase >= 2 {
                    p2_hits
                } else {
                    p1_hits
                };
                for _ in 0..hits {
                    if let Some(target) = self.select_official_enemy_target(actor) {
                        self.resolve_official_enemy_single_hit(
                            actor,
                            target,
                            Element::Imaginary,
                            multiplier_bp,
                            sp_hit_milli,
                            None,
                        );
                    }
                }
                EnemyTurnFlow::Continue
            }
            Skill::AventurineCommission {
                multiplier_bp,
                energy_drain_milli,
            } => {
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&u| self.can_enemy_target(u))
                    .collect();
                let targets: Vec<_> = allies.iter().map(|&u| (u, multiplier_bp, 0)).collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        actor,
                        primary,
                        &targets,
                        Element::Imaginary,
                        None,
                    );
                }
                for ally in allies {
                    self.units[ally].energy_milli = self.units[ally]
                        .energy_milli
                        .saturating_sub(energy_drain_milli);
                }
                if self.units[actor].enemy_state.boss_phase >= 2 {
                    self.units[actor].enemy_state.as_party_points = self.units[actor]
                        .enemy_state
                        .as_party_points
                        .saturating_sub(5);
                    self.as_aventurine_refresh_points_state(actor);
                }
                EnemyTurnFlow::Continue
            }
            Skill::AventurineActivateDice { all } => {
                let dice: Vec<_> = self
                    .enemies()
                    .filter(|&u| {
                        u != actor
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.summon_owner == Some(actor)
                    })
                    .collect();
                let limit = if all { dice.len() } else { 2.min(dice.len()) };
                for &die in dice.iter().take(limit) {
                    self.units[die].enemy_state.as_dice_activated = true;
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::AventurineAllInAttack {
                aoe,
                multiplier_bp,
                imprison_chance_bp,
                imprison_delay_bp,
                sp_hit_milli,
            } => {
                self.resolve_as_aventurine_all_in(
                    actor,
                    aoe,
                    multiplier_bp,
                    imprison_chance_bp,
                    imprison_delay_bp,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            Skill::AventurineDoubleLuckDepart => {
                self.units[actor].hp = 0;
                self.units[actor].departed = true;
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_sunday_chorus(
        &mut self,
        actor: usize,
        aoe: bool,
        boss_mult_bp: u32,
        echo_mult_bp: u32,
        fail_toughness: u16,
        sp_hit_milli: u32,
    ) {
        let active_echoes = self
            .enemies()
            .filter(|&u| {
                u != actor
                    && self.units[u].hp > 0
                    && self.units[u].toughness > 0
                    && self.is_official_enemy_id(u, "3022011")
            })
            .count();
        if active_echoes == 0 {
            let next_t = self.units[actor].toughness.saturating_sub(fail_toughness);
            self.set_toughness(actor, actor, next_t);
            if next_t == 0 {
                self.on_enemy_weakness_broken(actor, actor);
            }
            self.finish_enemy_action();
            return;
        }
        let total_mult = boss_mult_bp
            .saturating_add(echo_mult_bp.saturating_mul(u32::try_from(active_echoes).unwrap_or(1)));
        if aoe {
            let targets: Vec<_> = self
                .allies()
                .filter(|&u| self.can_enemy_target(u))
                .map(|u| (u, total_mult, sp_hit_milli))
                .collect();
            if let Some(&(primary, _, _)) = targets.first() {
                self.resolve_official_enemy_multi_hit(
                    actor,
                    primary,
                    &targets,
                    Element::Imaginary,
                    None,
                );
            }
        } else if let Some(target) = self.select_official_enemy_target(actor) {
            self.resolve_official_enemy_single_hit(
                actor,
                target,
                Element::Imaginary,
                total_mult,
                sp_hit_milli,
                None,
            );
        }
        self.as_sunday_recover_echoes(actor);
    }

    fn resolve_as_aventurine_all_in(
        &mut self,
        actor: usize,
        aoe: bool,
        multiplier_bp: u32,
        imprison_chance_bp: u32,
        imprison_delay_bp: u16,
        sp_hit_milli: u32,
    ) {
        let active_dice = self
            .enemies()
            .filter(|&u| {
                u != actor && self.units[u].hp > 0 && self.units[u].enemy_state.as_dice_activated
            })
            .count();
        if active_dice == 0 {
            let allies: Vec<_> = self
                .allies()
                .filter(|&u| self.units[u].hp > 0 && !self.units[u].departed)
                .collect();
            let count = if aoe {
                allies.len()
            } else {
                1.min(allies.len())
            };
            for &ally in allies.iter().take(count) {
                let cap = self.energy_capacity_milli(ally);
                if cap > self.units[ally].energy_milli {
                    self.restore_energy_flat(actor, ally, cap - self.units[ally].energy_milli);
                }
            }
            self.finish_enemy_action();
            return;
        }
        for u in self.enemies().collect::<Vec<_>>() {
            self.units[u].enemy_state.as_dice_activated = false;
        }
        let on_hit = Some(EnemyOnHit::Imprisonment {
            base_chance_bp: imprison_chance_bp,
            delay_bp: imprison_delay_bp,
            slow_bp: 1_000,
        });
        if aoe {
            let targets: Vec<_> = self
                .allies()
                .filter(|&u| self.can_enemy_target(u))
                .map(|u| (u, multiplier_bp, sp_hit_milli))
                .collect();
            if let Some(&(primary, _, _)) = targets.first() {
                self.resolve_official_enemy_multi_hit(
                    actor,
                    primary,
                    &targets,
                    Element::Imaginary,
                    on_hit,
                );
            }
        } else if let Some(target) = self.select_official_enemy_target(actor) {
            self.resolve_official_enemy_single_hit(
                actor,
                target,
                Element::Imaginary,
                multiplier_bp,
                sp_hit_milli,
                on_hit,
            );
        }
    }
}
