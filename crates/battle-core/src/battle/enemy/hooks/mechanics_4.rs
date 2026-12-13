//! Official enemy turn lifecycle and shared mechanic helpers (batch 4).

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::enemy::EnemySkillAction;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn count_ally_buffs(&self, unit: usize) -> usize {
        let state = &self.units[unit];
        let mut count = state.ally_buffs.len() + state.shields.len() + state.heals_over_time.len();
        if state.attack_bonus.is_some() {
            count += 1;
        }
        if state.invigoration.is_some() {
            count += 1;
        }
        if state.scholar_fire_damage_bp > 0 {
            count += 1;
        }
        if state.deadlock_win_bonus_bp > 0 {
            count += 1;
        }
        if state.corrosion_strongth_active {
            count += 1;
        }
        count
    }

    pub(in crate::battle) fn finish_claymore_deadlock(&mut self, claymore: usize, party_won: bool) {
        let had_deadlock = self.units[claymore].enemy_state.deadlock_target.is_some();
        if !had_deadlock {
            return;
        }
        let target = self.units[claymore].enemy_state.deadlock_target.take();
        let win_bonus_bp = self.units[claymore].enemy_state.deadlock_win_bonus_bp;
        let enemy_state = &mut self.units[claymore].enemy_state;
        enemy_state.deadlock_hp_remaining = 0;
        enemy_state.deadlock_dr_bp = 0;
        enemy_state.deadlock_powerup_bp = 0;
        enemy_state.deadlock_win_bonus_bp = 0;
        enemy_state.speed_ratio_bonus_bp = 0;
        enemy_state.temp_damage_stacks = 0;
        enemy_state.temp_damage_per_stack_bp = 0;
        enemy_state.enhanced_state = false;
        if party_won {
            enemy_state.ai_flag = 1;
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(claymore),
            Some(claymore),
        );
        if let Some(ally) = target
            && self.units[ally].deadlock_owner == Some(claymore)
        {
            self.units[ally].deadlock_owner = None;
            self.units[ally].deadlock_speed_bp = 0;
            self.units[ally].deadlock_powerup_stacks = 0;
            self.units[ally].deadlock_powerup_bp = 0;
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(claymore),
                Some(ally),
            );
        }
        if party_won && win_bonus_bp > 0 {
            let party: Vec<_> = self
                .party_units()
                .filter(|&unit| self.units[unit].hp > 0)
                .collect();
            for ally in party {
                let expires = self.units[ally].normal_turns.saturating_add(2);
                self.units[ally].deadlock_win_bonus_bp = win_bonus_bp;
                self.units[ally].deadlock_win_expires_after_turn = expires;
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(claymore),
                    Some(ally),
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn resolve_griffin_heat_death(
        &mut self,
        actor: usize,
        element: Element,
        multiplier_bp: u32,
        hit_splits_bp: &[u16],
        sp_hit_milli: u32,
        rally_detonate_ratio_bp: u32,
    ) {
        let targets: Vec<_> = self
            .party_units()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        if targets.is_empty() {
            return;
        }
        let shielded: Vec<_> = targets
            .iter()
            .map(|&target| (target, self.shield_amount(target) > 0))
            .collect();
        for &target in &targets {
            if let Some(rules) = self.mechanics(target) {
                rules.on_enemy_targeted(self, target);
            }
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(
            EventKind::EnemyAttack,
            Some(actor),
            targets.first().copied(),
        );
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                for &target in &targets {
                    mechanics.before_enemy_attack_seen(self, owner, target);
                }
            }
        }
        let mut energy_totals = vec![0_u32; targets.len()];
        for (hit_idx, &split_bp) in hit_splits_bp.iter().enumerate() {
            let hit_mult = u32::try_from(u64::from(multiplier_bp) * u64::from(split_bp) / 10_000)
                .unwrap_or(multiplier_bp);
            let hit_sp = u32::try_from(u64::from(sp_hit_milli) * u64::from(split_bp) / 10_000)
                .unwrap_or(sp_hit_milli);
            for (idx, &target) in targets.iter().enumerate() {
                if self.units[target].hp == 0 {
                    continue;
                }
                let scale = if hit_idx == 0 && self.units[target].corrosion_rally_bp > 0 {
                    let max_hp = self.effective_max_hp(target);
                    let cur_bp = if max_hp > 0 {
                        u32::try_from(u64::from(self.units[target].hp) * 10_000 / u64::from(max_hp))
                            .unwrap_or(10_000)
                    } else {
                        10_000
                    };
                    let excess_bp = self.units[target].corrosion_rally_bp.saturating_sub(cur_bp);
                    let flat_extra = u64::from(percentage_of(
                        percentage_of(max_hp, excess_bp),
                        rally_detonate_ratio_bp,
                    ));
                    if flat_extra > 0 {
                        DamageScale::AttackAndMaxHp {
                            max_hp_bp: 0,
                            flat_base_bp: flat_extra.saturating_mul(10_000),
                        }
                    } else {
                        DamageScale::Attack
                    }
                } else {
                    DamageScale::Attack
                };
                self.strike(
                    actor,
                    target,
                    DamageKind::Direct,
                    Hit {
                        element,
                        multiplier_bp: hit_mult,
                        toughness: 0,
                        origin: None,
                        scale,
                    },
                );
                energy_totals[idx] = energy_totals[idx].saturating_add(hit_sp);
            }
        }
        for &target in &targets {
            self.on_ally_attacked_by_enemy(target);
            self.apply_enemy_post_hit_effects(actor, target, None);
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        for (idx, &target) in targets.iter().enumerate() {
            let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
            let gain = energy_totals[idx];
            if self.units[energy_recipient].hp > 0 && gain > 0 {
                self.gain_energy(actor, energy_recipient, gain);
            }
        }
        for (target, was_shielded) in shielded {
            if self.units[target].hp > 0
                && let Some(mechanics) = self.mechanics(target)
            {
                mechanics.after_enemy_attack(self, target);
            }
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.after_enemy_attack_seen(self, owner, actor, target, was_shielded);
                }
            }
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
    }

    pub(in crate::battle) fn trigger_griffin_shadow_followups(&mut self, griffin: usize) {
        let shadows: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.shadow_archer
                    && self.units[unit].enemy_state.summon_owner == Some(griffin)
            })
            .collect();
        for shadow in shadows {
            if self.units[shadow].hp == 0 {
                continue;
            }
            let is_broken = self.units[shadow].toughness == 0;
            let is_controlled = self.units[shadow].frozen.is_some()
                || self.units[shadow].entanglement.is_some()
                || self.units[shadow]
                    .debuffs
                    .iter()
                    .any(|d| d.kind.is_control());
            if is_broken || is_controlled {
                // Monster_W4_Shooter_01_Skill01_Abort: dispels control & exits Break state
                self.units[shadow].frozen = None;
                self.units[shadow].entanglement = None;
                self.units[shadow].debuffs.retain(|d| !d.kind.is_control());
                if is_broken {
                    let max_t = self.plan.units[shadow].kit.max_toughness();
                    self.units[shadow].toughness = max_t;
                }
                continue;
            }
            // Monster_W4_Shooter_01_Skill01_Phase02_Insert:
            // +10 Energy to all living allies, then 1-hit AoE 250% Physical + Corrosion
            let Kit::OfficialEnemy(shadow_kit) = self.plan.units[shadow].kit.clone() else {
                continue;
            };
            let party: Vec<_> = self
                .party_units()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect();
            for ally in &party {
                let recipient = self.memosprite_owner(*ally).unwrap_or(*ally);
                if self.units[recipient].hp > 0 {
                    self.restore_energy_flat(shadow, recipient, 10_000);
                }
            }
            if let Some(first_skill) = shadow_kit.skills.first()
                && let EnemySkillAction::Amphoreus(crate::battle::enemy::amphoreus::Skill::ElitesA(
                    crate::battle::enemy::amphoreus::elites_a::Skill::AllAttackWithCorrosion {
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                    },
                )) = first_skill.action
            {
                let targets: Vec<_> = party
                    .iter()
                    .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    let hp_before: Vec<_> = party
                        .iter()
                        .map(|&unit| (unit, self.units[unit].hp))
                        .collect();
                    self.resolve_official_enemy_multi_hit(shadow, primary, &targets, element, None);
                    self.apply_black_tide_corrosion(shadow, &shadow_kit, &hp_before);
                }
            }
        }
    }

    pub(in crate::battle) fn unicorn_summon_weakened(
        &mut self,
        actor: usize,
        max_to_summon: u8,
        weak_hp_ratio_bp: u32,
        weak_def_down_bp: u32,
        weak_delay_bp: u32,
        self_hp_loss_bp: u32,
    ) {
        let count_avail = self.units[actor].enemy_state.unicorn_summon_count;
        let attempts = usize::from(max_to_summon.min(count_avail));
        let owner_root = self.units[actor].enemy_state.summon_owner.unwrap_or(actor);
        let owner_prefix = format!("{}:summon:", self.plan.units[owner_root].id);
        for _ in 0..attempts {
            let living_teammates = self
                .enemies()
                .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                .count();
            if living_teammates < 4
                && let Some(slot) = self.enemies().find(|&unit| {
                    unit != actor
                        && self.units[unit].enemy_state.dormant_summon
                        && self.units[unit].hp == 0
                        && self.plan.units[unit].id.starts_with(&owner_prefix)
                })
            {
                self.activate_dormant_summon(actor, slot, false, Some(weak_delay_bp));
                let max_hp = self.effective_max_hp(slot);
                let start_hp = percentage_of(max_hp, weak_hp_ratio_bp).max(1);
                self.units[slot].hp = start_hp;
                self.apply_debuff(actor, slot, DebuffKind::DefenseDown, weak_def_down_bp, 99);
            }
            self.units[actor].enemy_state.unicorn_summon_count = self.units[actor]
                .enemy_state
                .unicorn_summon_count
                .saturating_sub(1);
        }
        // Lose 5% of Unicorn's Max HP (non-lethal floor 1)
        let max_hp = self.effective_max_hp(actor);
        let loss = percentage_of(max_hp, self_hp_loss_bp);
        if loss > 0 && self.units[actor].hp > 1 {
            self.units[actor].hp = self.units[actor].hp.saturating_sub(loss).max(1);
        }
        if self.units[actor].enemy_state.unicorn_summon_count == 0 {
            let state = &mut self.units[actor].enemy_state;
            state.enhanced_state = false;
            state.incoming_direct_reduction_bp = 0;
            let any_mirage = self
                .enemies()
                .any(|unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "4052020"));
            if any_mirage {
                let state = &mut self.units[actor].enemy_state;
                state.ai_flag = 6;
                state.toughness_locked = true;
            } else {
                let state = &mut self.units[actor].enemy_state;
                state.ai_flag = 1;
                state.toughness_locked = false;
                state.extra_action_enabled = true;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
        }
    }

    pub(in crate::battle) fn check_unicorn_ultra_ready_clear(&mut self) {
        let any_mirage = self
            .enemies()
            .any(|unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "4052020"));
        if any_mirage {
            return;
        }
        let unicorns: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "4053020")
                    && self.units[unit].enemy_state.toughness_locked
            })
            .collect();
        for unicorn in unicorns {
            let state = &mut self.units[unicorn].enemy_state;
            state.toughness_locked = false;
            state.ai_flag = 1;
            state.extra_action_enabled = true;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(unicorn),
                Some(unicorn),
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn resolve_mirage_child_bite(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        base_multiplier_bp: u32,
        bonus_multiplier_bp: u32,
        sp_hit_milli: u32,
        command_active: bool,
    ) {
        let was_shielded = self.shield_amount(target) > 0;
        if let Some(rules) = self.mechanics(target) {
            rules.on_enemy_targeted(self, target);
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(target));
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.before_enemy_attack_seen(self, owner, target);
            }
        }
        self.strike(
            actor,
            target,
            DamageKind::Direct,
            Hit {
                element,
                multiplier_bp: base_multiplier_bp,
                toughness: 0,
                origin: None,
                scale: DamageScale::Attack,
            },
        );
        if command_active && self.units[target].hp > 0 {
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: bonus_multiplier_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
        }
        self.on_ally_attacked_by_enemy(target);
        self.apply_enemy_post_hit_effects(actor, target, None);
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
        if self.units[energy_recipient].hp > 0 && sp_hit_milli > 0 {
            self.gain_energy(actor, energy_recipient, sp_hit_milli);
        }
        if self.units[target].hp > 0
            && let Some(mechanics) = self.mechanics(target)
        {
            mechanics.after_enemy_attack(self, target);
        }
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.after_enemy_attack_seen(self, owner, actor, target, was_shielded);
            }
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
        self.trigger_supporting_fire(actor, target);
        if self.enemies().contains(&actor) && self.is_party_unit(target) {
            self.trigger_kafka_pursuit_on_target(target, Some(actor));
        }
    }

    pub(in crate::battle) fn reset_all_black_tide_revenge_flags(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
            ) {
                self.units[enemy].enemy_state.aux_counter = 0;
            }
        }
    }

    pub(in crate::battle) fn abort_black_tide_revenge_if_triggered(&mut self, target: usize) {
        if !self.enemies().contains(&target) {
            return;
        }
        let is_revenge = matches!(
            &self.plan.units[target].kit,
            Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
        );
        if !is_revenge || self.units[target].enemy_state.aux_counter != 1 {
            return;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
            ) {
                self.units[enemy].enemy_state.aux_counter = 0;
                self.units[enemy].enemy_state.ai_flag = 1;
            }
        }
    }

    pub(in crate::battle) fn trigger_black_tide_revenge_on_enemy_death(
        &mut self,
        dead_enemy: usize,
    ) {
        let dead_was_triggered = matches!(
            &self.plan.units[dead_enemy].kit,
            Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
        ) && self.units[dead_enemy].enemy_state.aux_counter == 1;
        if dead_was_triggered {
            self.units[dead_enemy].enemy_state.aux_counter = 3;
            let enemies: Vec<_> = self.enemies().collect();
            for enemy in enemies {
                if enemy != dead_enemy
                    && matches!(
                        &self.plan.units[enemy].kit,
                        Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
                    )
                    && self.units[enemy].enemy_state.aux_counter != 3
                {
                    self.units[enemy].enemy_state.aux_counter = 0;
                }
            }
        }
        let eligible: Vec<_> = self
            .enemies()
            .filter(|&enemy| {
                enemy != dead_enemy
                    && self.units[enemy].hp > 0
                    && self.units[enemy].toughness > 0
                    && !self.is_crowd_controlled(enemy)
                    && matches!(
                        &self.plan.units[enemy].kit,
                        Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
                    )
                    && self.units[enemy].enemy_state.aux_counter == 0
            })
            .collect();
        if eligible.is_empty() {
            return;
        }
        let chosen = eligible[self.rng.below(eligible.len() as u64) as usize];
        self.units[chosen].enemy_state.aux_counter = 1;
        self.units[chosen].enemy_state.ai_flag = 2;
        self.shift_gauge(dead_enemy, chosen, 0, true);
        let others: Vec<_> = self.enemies().collect();
        for enemy in others {
            if enemy != chosen
                && self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::BlackTideRevenge
                )
                && self.units[enemy].enemy_state.aux_counter != 1
            {
                self.units[enemy].enemy_state.aux_counter = 2;
            }
        }
    }

    pub(in crate::battle) fn clear_enemy_stealth(&mut self, actor: usize, preserve_vuln: bool) {
        let state = &mut self.units[actor].enemy_state;
        if !state.stealth {
            return;
        }
        state.stealth = false;
        let cleared_vuln = !preserve_vuln && state.incoming_vulnerability_bp > 0;
        if !preserve_vuln {
            state.incoming_vulnerability_bp = 0;
            state.stealth_break_vuln_pending_clear = false;
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(actor),
            Some(actor),
        );
        if cleared_vuln {
            self.emit(
                EventKind::StatusExpired(StatusKind::Vulnerability),
                Some(actor),
                Some(actor),
            );
        }
    }

    pub(in crate::battle) fn check_clear_stealth_if_all_stealthed(&mut self) {
        let non_stealthed = self
            .enemies()
            .filter(|&enemy| self.units[enemy].hp > 0 && !self.units[enemy].enemy_state.stealth)
            .count();
        if non_stealthed == 0 {
            let stealthed: Vec<_> = self
                .enemies()
                .filter(|&enemy| self.units[enemy].hp > 0 && self.units[enemy].enemy_state.stealth)
                .collect();
            for enemy in stealthed {
                self.clear_enemy_stealth(enemy, false);
            }
        }
    }

    pub(in crate::battle) fn mirage_command_target(&self) -> Option<usize> {
        self.enemies().find_map(|enemy| {
            if self.units[enemy].hp > 0
                && self.is_official_enemy_id(enemy, "4052020")
                && self.units[enemy].enemy_state.enhanced_state
                && let Some(target) = self.units[enemy].enemy_state.locked_target
                && self.can_enemy_target(target)
            {
                Some(target)
            } else {
                None
            }
        })
    }
}
