//! Official enemy turn lifecycle and shared mechanic helpers (batch 5).

use crate::Action;
use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::SummonTurn;
use crate::battle::combat_status::DebuffKind;
use crate::battle::combat_status::EdictRule;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::battle::resolve::MOON_RAGE_COUNTDOWN_SPEED_MICROS;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn clear_mirage_command(&mut self, caster: usize) {
        let state = &mut self.units[caster].enemy_state;
        if !state.enhanced_state && !state.action_suspended {
            return;
        }
        state.enhanced_state = false;
        state.action_suspended = false;
        let locked = state.locked_target.take();
        if self.units[caster].hp > 0 {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(caster),
                Some(caster),
            );
        }
        if let Some(target) = locked {
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(caster),
                Some(target),
            );
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp > 0 {
                self.units[enemy].enemy_state.command_mark_cd = 1;
            }
        }
    }

    pub(in crate::battle) fn check_clear_mirage_command_if_alone(&mut self) {
        let living_mirage = self
            .enemies()
            .filter(|&enemy| {
                self.units[enemy].hp > 0 && self.is_official_enemy_id(enemy, "4052020")
            })
            .count();
        if living_mirage < 2 {
            let active: Vec<_> = self
                .enemies()
                .filter(|&enemy| {
                    self.units[enemy].hp > 0
                        && self.is_official_enemy_id(enemy, "4052020")
                        && self.units[enemy].enemy_state.enhanced_state
                })
                .collect();
            for enemy in active {
                self.clear_mirage_command(enemy);
            }
        }
    }

    pub(in crate::battle) fn check_clear_mirage_command_for_dead_target(
        &mut self,
        dead_party: usize,
    ) {
        let active: Vec<_> = self
            .enemies()
            .filter(|&enemy| {
                self.units[enemy].hp > 0
                    && self.is_official_enemy_id(enemy, "4052020")
                    && self.units[enemy].enemy_state.enhanced_state
                    && self.units[enemy].enemy_state.locked_target == Some(dead_party)
            })
            .collect();
        for enemy in active {
            self.clear_mirage_command(enemy);
        }
    }

    pub(in crate::battle) fn notify_enemies_sanction_rate_on_ally_attack(
        &mut self,
        origin: Action,
    ) {
        if !matches!(
            origin,
            Action::Skill | Action::EnhancedSkill | Action::Ultimate | Action::EnhancedUltimate
        ) {
            return;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let is_sanction = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, EnemyPassiveKind::SanctionRate { .. })
            );
            if !is_sanction {
                continue;
            }
            if !self.units[enemy].enemy_state.enhanced_state
                && self.units[enemy].toughness > 0
                && !self.is_crowd_controlled(enemy)
            {
                self.advance_sanction_rate(enemy);
            }
        }
    }

    pub(in crate::battle) fn advance_sanction_rate(&mut self, enemy: usize) {
        if self.units[enemy].hp == 0 || self.units[enemy].enemy_state.enhanced_state {
            return;
        }
        let next = self.units[enemy]
            .enemy_state
            .aux_counter
            .saturating_add(1)
            .min(3);
        self.units[enemy].enemy_state.aux_counter = next;
        if next >= 3 {
            if self.units[enemy].toughness > 0 && !self.is_crowd_controlled(enemy) {
                self.enter_sanction_mode(enemy);
            } else {
                self.units[enemy].enemy_state.aux_flag = true;
            }
        }
    }

    pub(in crate::battle) fn enter_sanction_mode(&mut self, enemy: usize) {
        let speed_bonus_micros = match &self.plan.units[enemy].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SanctionRate { speed_bonus_micros } => speed_bonus_micros,
                _ => return,
            },
            _ => return,
        };
        let state = &mut self.units[enemy].enemy_state;
        state.aux_counter = 0;
        state.aux_flag = false;
        state.enhanced_state = true;
        state.toughness_locked = true;
        state.speed_bonus_micros = speed_bonus_micros;
        state.extra_action_enabled = true;
        state.ai_flag = 2;
        state.ai_phase = 2;
        self.emit(
            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
            Some(enemy),
            Some(enemy),
        );
        self.shift_gauge(enemy, enemy, 0, true);
        self.summon_official_enemies(enemy, 2, false, &[0, 0]);
    }

    pub(in crate::battle) fn exit_sanction_mode(&mut self, enemy: usize) {
        let state = &mut self.units[enemy].enemy_state;
        if !state.enhanced_state {
            return;
        }
        state.enhanced_state = false;
        state.toughness_locked = false;
        state.speed_bonus_micros = 0;
        state.extra_action_enabled = false;
        state.ai_flag = 1;
        state.ai_phase = 1;
        self.emit(
            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
            Some(enemy),
            Some(enemy),
        );
    }

    pub(in crate::battle) fn apply_sweet_gorilla_soda_bounce(
        &mut self,
        actor: usize,
        element: Element,
        bounce_max_hp_bp: u32,
        def_down_chance_bp: u32,
        def_down_bp: u32,
        def_down_turns: u32,
    ) {
        if self.units[actor].hp == 0 {
            return;
        }
        self.strike(
            actor,
            actor,
            DamageKind::Direct,
            Hit {
                element,
                multiplier_bp: bounce_max_hp_bp,
                toughness: 0,
                origin: None,
                scale: DamageScale::MaxHp,
            },
        );
        if self.units[actor].hp > 0 && self.roll_status(actor, actor, def_down_chance_bp, false) {
            self.apply_debuff(
                actor,
                actor,
                DebuffKind::DefenseDown,
                def_down_bp,
                def_down_turns,
            );
        }
    }

    pub(in crate::battle) fn resolve_sweet_gorilla_quad_toss(
        &mut self,
        actor: usize,
        primary: usize,
        element: Element,
        hit_count: u8,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    ) -> u8 {
        let mut hit_records: Vec<(usize, bool, u32)> = Vec::new();
        let mut record_hit = |battle: &mut Self, target: usize, sp_milli: u32| {
            if let Some((_, _, total_sp)) = hit_records
                .iter_mut()
                .find(|(recorded, _, _)| *recorded == target)
            {
                *total_sp = total_sp.saturating_add(sp_milli);
            } else {
                hit_records.push((target, battle.shield_amount(target) > 0, sp_milli));
            }
        };
        let mut bounced_count = 0_u8;
        if let Some(rules) = self.mechanics(primary) {
            rules.on_enemy_targeted(self, primary);
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(primary));
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.before_enemy_attack_seen(self, owner, primary);
            }
        }
        for hit_idx in 0..hit_count {
            let target = if hit_idx == 0 {
                if self.can_enemy_target(primary) {
                    primary
                } else {
                    let living: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.can_enemy_target(unit))
                        .collect();
                    let Some(&chosen) = living.get(self.random_index(living.len().max(1))) else {
                        break;
                    };
                    chosen
                }
            } else {
                let living: Vec<_> = self
                    .party_units()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                if living.is_empty() {
                    break;
                }
                living[self.random_index(living.len())]
            };
            if self.shield_amount(target) > 0 {
                bounced_count = bounced_count.saturating_add(1);
            }
            record_hit(self, target, sp_hit_milli);
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            self.apply_enemy_post_hit_effects(actor, target, None);
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        for (target, was_shielded, total_sp) in hit_records {
            let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
            if self.units[energy_recipient].hp > 0 && total_sp > 0 {
                self.gain_energy(actor, energy_recipient, total_sp);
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
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
        bounced_count
    }

    pub(in crate::battle) fn on_enemy_punchline_gained(
        &mut self,
        source: Option<usize>,
        current: u32,
    ) {
        let targets: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.enhanced_state
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit)
                            if matches!(
                                kit.passive,
                                EnemyPassiveKind::CurseOfKnowledge {
                                    punchline_threshold,
                                    ..
                                } if current >= punchline_threshold
                            )
                    )
            })
            .collect();
        for unit in targets {
            let state = &mut self.units[unit].enemy_state;
            state.enhanced_state = false;
            state.enhanced_damage_bonus_bp = 0;
            state.damage_reduction_bp = 0;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                source,
                Some(unit),
            );
        }
    }

    pub(in crate::battle) fn trigger_enemy_action_edicts(
        &mut self,
        attacker: usize,
        action: Action,
    ) {
        let rule = match action {
            Action::Basic => EdictRule::Basic,
            Action::Skill | Action::EnhancedSkill => EdictRule::Skill,
            _ => return,
        };
        let sources = self.active_edict_sources(attacker, rule);
        for enemy in sources {
            if !self.consume_edict(attacker, enemy, rule) {
                continue;
            }
            if self.units[attacker].hp == 0
                || !self.can_enemy_target(attacker)
                || self.units[enemy].hp == 0
                || self.units[enemy].toughness == 0
                || self.is_crowd_controlled(enemy)
            {
                continue;
            }
            let counter = match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::GuardianShadowEdicts { counter, .. } => Some(counter),
                    _ => None,
                },
                _ => None,
            };
            if let Some(counter) = counter {
                self.resolve_official_enemy_single_hit(
                    enemy,
                    attacker,
                    counter.element,
                    counter.multiplier_bp,
                    counter.sp_hit_milli,
                    None,
                );
            }
        }
    }

    pub(in crate::battle) fn notify_enemies_enemy_attacked(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        let mut entered_moon_rage = false;
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let (threshold, moon_rage_speed_bp) = match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::HowlingCasketBloodlust {
                        threshold,
                        moon_rage_speed_bp,
                    } => (threshold, moon_rage_speed_bp),
                    _ => continue,
                },
                _ => continue,
            };
            if self.units[enemy].enemy_state.enhanced_state {
                continue;
            }
            self.units[enemy].enemy_state.aux_counter =
                self.units[enemy].enemy_state.aux_counter.saturating_add(1);
            if self.units[enemy].enemy_state.aux_counter >= threshold {
                self.units[enemy].enemy_state.aux_counter = 0;
                if self.units[enemy].toughness > 0 && !self.is_crowd_controlled(enemy) {
                    let state = &mut self.units[enemy].enemy_state;
                    state.enhanced_state = true;
                    state.speed_ratio_bonus_bp = moon_rage_speed_bp;
                    state.extra_action_enabled = false;
                    state.ai_phase = 2;
                    state.ai_flag = 4;
                    entered_moon_rage = true;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(enemy),
                        Some(enemy),
                    );
                }
            }
        }
        if entered_moon_rage && self.enemy_moon_rage_countdown.is_none() {
            self.enemy_moon_rage_countdown = Some(SummonTurn::with_action_advance(
                "moon_rage",
                MOON_RAGE_COUNTDOWN_SPEED_MICROS,
                false,
            ));
        }
    }

    pub(in crate::battle) fn resolve_moon_rage_countdown_end(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let is_bloodlust = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, EnemyPassiveKind::HowlingCasketBloodlust { .. })
            );
            if !is_bloodlust || !self.units[enemy].enemy_state.enhanced_state {
                continue;
            }
            let state = &mut self.units[enemy].enemy_state;
            state.enhanced_state = false;
            state.speed_ratio_bonus_bp = 0;
            state.extra_action_enabled = true;
            state.ai_phase = 1;
            state.ai_flag = 1;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(enemy),
                Some(enemy),
            );
        }
    }

    pub(in crate::battle) fn refresh_moon_rage_countdown(&mut self) {
        if self.enemy_moon_rage_countdown.is_none() {
            return;
        }
        let any_in_moon_rage = self.enemies().any(|enemy| {
            self.units[enemy].hp > 0
                && (self.units[enemy].enemy_state.moon_rage
                    || (self.units[enemy].enemy_state.enhanced_state
                        && matches!(
                            &self.plan.units[enemy].kit,
                            Kit::OfficialEnemy(kit)
                                if matches!(kit.passive, EnemyPassiveKind::HowlingCasketBloodlust { .. })
                        )))
        });
        if !any_in_moon_rage {
            self.enemy_moon_rage_active = false;
            self.enemy_moon_rage_countdown = None;
        }
    }

    pub(in crate::battle) fn trigger_enemy_counter_stances(
        &mut self,
        attacker: usize,
        attacked_enemies: &[usize],
    ) {
        if self.units[attacker].hp == 0 || !self.can_enemy_target(attacker) {
            return;
        }
        for &enemy in attacked_enemies {
            if self.units[attacker].hp == 0 || !self.can_enemy_target(attacker) {
                break;
            }
            if self.units[enemy].hp == 0
                || self.units[enemy].toughness == 0
                || self.is_crowd_controlled(enemy)
                || !self.units[enemy].enemy_state.counter_stance
            {
                continue;
            }
            let Some(counter) = self.units[enemy].enemy_state.counter_attack else {
                continue;
            };
            self.resolve_official_enemy_single_hit(
                enemy,
                attacker,
                counter.element,
                counter.multiplier_bp,
                counter.sp_hit_milli,
                None,
            );
        }
        self.trigger_serpent_retaliations(attacker, attacked_enemies);
    }

    pub(in crate::battle) fn trigger_serpent_retaliations(
        &mut self,
        attacker: usize,
        attacked_enemies: &[usize],
    ) {
        if !self.is_party_unit(attacker) {
            return;
        }
        for &enemy in attacked_enemies {
            if self.units[enemy].hp == 0
                || self.units[enemy].toughness == 0
                || self.is_crowd_controlled(enemy)
                || !self.units[enemy].enemy_state.enhanced_state
                || self.units[enemy].enemy_state.aux_counter == 0
            {
                continue;
            }
            let (counter_mult, counter_sp, transfer_bp, heal_bp, strongth_bp) =
                match &self.plan.units[enemy].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::GoldenBloodSerpent {
                            counter_multiplier_bp,
                            counter_sp_hit_milli,
                            corrosion_transfer_bp,
                            corrosion_heal_bp,
                            corrosion_strongth_bp,
                        } => (
                            counter_multiplier_bp,
                            counter_sp_hit_milli,
                            corrosion_transfer_bp,
                            corrosion_heal_bp,
                            corrosion_strongth_bp,
                        ),
                        _ => continue,
                    },
                    _ => continue,
                };
            let marker = self.memosprite_owner(attacker).unwrap_or(attacker);
            if self.units[enemy]
                .enemy_state
                .serpent_retaliated_this_turn
                .contains(&marker)
            {
                continue;
            }
            self.units[enemy]
                .enemy_state
                .serpent_retaliated_this_turn
                .push(marker);
            self.units[enemy].enemy_state.aux_counter =
                self.units[enemy].enemy_state.aux_counter.saturating_sub(1);
            let targets: Vec<_> = self
                .party_units()
                .filter(|&unit| self.can_enemy_target(unit))
                .collect();
            let hp_before: Vec<_> = targets
                .iter()
                .map(|&unit| (unit, self.units[unit].hp))
                .collect();
            if let Some(&primary) = targets.first() {
                self.resolve_official_enemy_split_aoe(
                    enemy,
                    primary,
                    &targets,
                    Element::Imaginary,
                    &[10_000],
                    counter_mult,
                    counter_sp,
                    None,
                );
            }
            self.apply_corrosion_with_params(enemy, &hp_before, transfer_bp, heal_bp, strongth_bp);
            if self.units[enemy].enemy_state.aux_counter == 0 {
                self.clear_serpent_charge(enemy);
            }
        }
    }

    pub(in crate::battle) fn clear_serpent_charge(&mut self, enemy: usize) {
        let state = &mut self.units[enemy].enemy_state;
        let was_enhanced = std::mem::replace(&mut state.enhanced_state, false);
        state.aux_counter = 0;
        state.extra_action_enabled = true;
        state.ai_flag = if matches!(state.ai_flag, 3 | 4) { 4 } else { 1 };
        if was_enhanced {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(enemy),
                Some(enemy),
            );
        }
    }
}
