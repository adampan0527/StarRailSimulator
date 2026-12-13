//! Official enemy on-attacked-by-ally lifecycle hook.

use crate::Action;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::combat_status::EdictRule;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::resolve::gauge_for;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn on_enemies_attacked_by_ally(
        &mut self,
        attacker: usize,
        attacked_enemies: &[usize],
    ) {
        self.dispatch_enemies_attacked_by_ally(attacker, attacked_enemies);
        self.cleanse_terrified_on_attack(attacker, attacked_enemies);
        for &enemy in attacked_enemies {
            if std::mem::take(&mut self.units[enemy].enemy_state.guard_triggered_in_attack)
                && let Some((guardian, punchline_gain)) =
                    self.units[enemy].enemy_state.guarded_by.take()
            {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(guardian),
                    Some(enemy),
                );
                self.grant_punchline_from_enemy(guardian, punchline_gain);
            }
            if self.units[enemy].hp == 0 {
                continue;
            }
            if let Some(crown) = self.units[enemy].enemy_state.vanity_crown {
                if self.units[enemy].toughness == 0 {
                    self.units[enemy].enemy_state.vanity_crown = None;
                    self.units[enemy].enemy_state.vanity_attack_damage = 0;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                        Some(attacker),
                        Some(enemy),
                    );
                } else {
                    let damage_taken = std::mem::replace(
                        &mut self.units[enemy].enemy_state.vanity_attack_damage,
                        0,
                    );
                    if damage_taken > 0 {
                        let heal = percentage_of(damage_taken, crown.heal_ratio_bp);
                        if heal > 0 {
                            self.restore_hp_unmodified(enemy, enemy, heal);
                        }
                    }
                }
            }
            let passive = match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => kit.passive,
                _ => continue,
            };
            self.trigger_reverberation_on_hit(attacker, enemy);
            if self.units[enemy].hp == 0 {
                continue;
            }
            if self.on_enemy_attacked_passive_part_1(attacker, enemy, passive) {
                continue;
            }
            if self.on_enemy_attacked_passive_part_2(attacker, enemy, passive) {
                continue;
            }
            if self.on_enemy_attacked_passive_part_3(attacker, enemy, passive) {
                continue;
            }
            if self.on_enemy_attacked_passive_part_4(attacker, enemy, passive) {
                continue;
            }
            if self.on_enemy_attacked_passive_part_5(attacker, enemy, passive) {
                continue;
            }
            if self.on_enemy_attacked_passive_part_6(attacker, enemy, passive) {
                continue;
            }
            let _ = self.on_enemy_attacked_passive_part_7(attacker, enemy, passive);
        }
    }

    fn on_enemy_attacked_passive_part_1(
        &mut self,
        attacker: usize,
        enemy: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (attacker, enemy);
        match passive {
            EnemyPassiveKind::W5EaterRumination => {
                self.on_eater_attacked_by_ally(enemy, attacker);
                true
            }
            EnemyPassiveKind::W4ClaymoreBeacon { .. } => {
                self.on_beacon_attacked_by_ally(enemy);
                true
            }
            EnemyPassiveKind::SamSecondaryCombustion { .. }
                if self.units[enemy].enemy_state.enhanced_state
                    && self.attack_sp_spent > 0
                    && !self.resolving_follow_up =>
            {
                let spent = self.attack_sp_spent;
                let remaining = self.units[enemy]
                    .enemy_state
                    .sam_molten_energy
                    .saturating_sub(spent);
                self.units[enemy].enemy_state.sam_molten_energy = remaining;
                if remaining == 0 {
                    self.exit_sam_secondary_combustion(enemy, attacker, true);
                }
                true
            }
            _ => false,
        }
    }

    fn on_enemy_attacked_passive_part_2(
        &mut self,
        attacker: usize,
        enemy: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (attacker, enemy);
        match passive {
            EnemyPassiveKind::WarArmor {
                break_damage_max_hp_bp,
                break_delay_bp,
                break_energy_ratio_bp,
                post_break_damage_max_hp_bp,
                ..
            } => {
                self.units[enemy].enemy_state.war_armor_broken_this_attack = false;
                if self.units[enemy].enemy_state.war_armor_layers > 0 {
                    self.units[enemy].enemy_state.war_armor_layers -= 1;
                    if self.units[enemy].enemy_state.war_armor_layers == 0 {
                        self.units[enemy].enemy_state.damage_reduction_bp = 0;
                        self.units[enemy].enemy_state.war_armor_broken_this_attack = true;
                        self.clear_scholar_preach_from(enemy);
                        if std::mem::replace(
                            &mut self.units[enemy].enemy_state.war_armor_halo_active,
                            false,
                        ) {
                            self.refresh_war_armor_halos(false);
                        }
                        self.emit(
                            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                            Some(attacker),
                            Some(enemy),
                        );
                        if break_energy_ratio_bp > 0 {
                            let energy_recipient =
                                self.memosprite_owner(attacker).unwrap_or(attacker);
                            if self.units[energy_recipient].hp > 0 {
                                let max_energy =
                                    self.plan.units[energy_recipient].kit.max_energy_milli();
                                let gain = percentage_of(max_energy, break_energy_ratio_bp);
                                if gain > 0 {
                                    self.gain_energy(enemy, energy_recipient, gain);
                                }
                            }
                        }
                        if break_delay_bp > 0 && self.units[enemy].hp > 0 {
                            self.delay_action(attacker, enemy, break_delay_bp);
                        }
                        if break_damage_max_hp_bp > 0 && self.units[enemy].hp > 0 {
                            let dmg =
                                percentage_of(self.effective_max_hp(enemy), break_damage_max_hp_bp);
                            if dmg > 0 {
                                self.true_damage(attacker, enemy, Action::Basic, dmg, Vec::new());
                            }
                        }
                    }
                } else if post_break_damage_max_hp_bp > 0 && self.units[enemy].hp > 0 {
                    let dmg =
                        percentage_of(self.effective_max_hp(enemy), post_break_damage_max_hp_bp);
                    if dmg > 0 {
                        self.true_damage(attacker, enemy, Action::Basic, dmg, Vec::new());
                    }
                }
                true
            }
            _ => false,
        }
    }

    fn on_enemy_attacked_passive_part_3(
        &mut self,
        attacker: usize,
        enemy: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (attacker, enemy);
        match passive {
            EnemyPassiveKind::NikadorBoss {
                dr_bp,
                break_damage_max_hp_bp,
                break_delay_bp,
                break_energy_ratio_bp,
                post_break_damage_max_hp_bp,
                titan_break_delay_bp,
                titan_break_energy_bp,
                titan_break_self_dmg_bp,
                ..
            } => {
                // 1) War Armor (战甲)
                self.units[enemy].enemy_state.war_armor_broken_this_attack = false;
                if self.units[enemy].enemy_state.war_armor_layers > 0 {
                    self.units[enemy].enemy_state.war_armor_layers -= 1;
                    if self.units[enemy].enemy_state.war_armor_layers == 0 {
                        if self.units[enemy].enemy_state.nikador_titan_body_layers == 0 {
                            self.units[enemy].enemy_state.damage_reduction_bp = 0;
                        }
                        self.units[enemy].enemy_state.war_armor_broken_this_attack = true;
                        self.emit(
                            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                            Some(attacker),
                            Some(enemy),
                        );
                        if break_energy_ratio_bp > 0 {
                            let energy_recipient =
                                self.memosprite_owner(attacker).unwrap_or(attacker);
                            if self.units[energy_recipient].hp > 0 {
                                let max_energy =
                                    self.plan.units[energy_recipient].kit.max_energy_milli();
                                let gain = percentage_of(max_energy, break_energy_ratio_bp);
                                if gain > 0 {
                                    self.gain_energy(enemy, energy_recipient, gain);
                                }
                            }
                        }
                        if break_delay_bp > 0 && self.units[enemy].hp > 0 {
                            self.delay_action(attacker, enemy, break_delay_bp);
                        }
                        if break_damage_max_hp_bp > 0 && self.units[enemy].hp > 0 {
                            let dmg =
                                percentage_of(self.effective_max_hp(enemy), break_damage_max_hp_bp);
                            if dmg > 0 {
                                self.true_damage(attacker, enemy, Action::Basic, dmg, Vec::new());
                            }
                        }
                    }
                } else if post_break_damage_max_hp_bp > 0 && self.units[enemy].hp > 0 {
                    let dmg =
                        percentage_of(self.effective_max_hp(enemy), post_break_damage_max_hp_bp);
                    if dmg > 0 {
                        self.true_damage(attacker, enemy, Action::Basic, dmg, Vec::new());
                    }
                }
                // 2) Titan Body (泰坦神躯): reduced by attacker's Glory stacks
                let glory_owner = self.memosprite_owner(attacker).unwrap_or(attacker);
                let glory = self.units[glory_owner].nikador_glory_stacks;
                if glory > 0
                    && self.units[enemy].hp > 0
                    && self.units[enemy].enemy_state.nikador_titan_body_layers > 0
                {
                    let remaining = self.units[enemy]
                        .enemy_state
                        .nikador_titan_body_layers
                        .saturating_sub(glory);
                    self.units[enemy].enemy_state.nikador_titan_body_layers = remaining;
                    if remaining == 0 {
                        self.units[enemy].enemy_state.damage_reduction_bp =
                            if self.units[enemy].enemy_state.war_armor_layers > 0 {
                                dr_bp
                            } else {
                                0
                            };
                        self.emit(
                            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                            Some(attacker),
                            Some(enemy),
                        );
                        if titan_break_delay_bp > 0 && self.units[enemy].hp > 0 {
                            self.delay_action(attacker, enemy, titan_break_delay_bp);
                        }
                        if titan_break_energy_bp > 0 {
                            let allies: Vec<_> = self
                                .party_units()
                                .filter(|&unit| self.units[unit].hp > 0)
                                .collect();
                            for ally in allies {
                                let max_energy = self.plan.units[ally].kit.max_energy_milli();
                                let gain = percentage_of(max_energy, titan_break_energy_bp);
                                if gain > 0 {
                                    self.gain_energy(enemy, ally, gain);
                                }
                            }
                        }
                        if titan_break_self_dmg_bp > 0 && self.units[enemy].hp > 0 {
                            let dmg = percentage_of(
                                self.effective_max_hp(enemy),
                                titan_break_self_dmg_bp,
                            );
                            if dmg > 0 {
                                self.true_damage(attacker, enemy, Action::Basic, dmg, Vec::new());
                            }
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }

    fn on_enemy_attacked_passive_part_4(
        &mut self,
        attacker: usize,
        enemy: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (attacker, enemy);
        match passive {
            EnemyPassiveKind::PolluxBoss { .. } => {
                self.on_pollux_fragrance_hit(enemy, attacker);
                true
            }
            EnemyPassiveKind::PolluxArmSharedHp { .. } => {
                if let Some(boss) = self.units[enemy].enemy_state.summon_owner {
                    self.on_pollux_fragrance_hit(boss, attacker);
                }
                true
            }
            EnemyPassiveKind::DecayingShadowVeil { .. } => {
                let state = &mut self.units[enemy].enemy_state;
                if state.aux_counter > 0 {
                    state.aux_counter -= 1;
                }
                true
            }
            EnemyPassiveKind::GuardianShadowEdicts { counter, .. }
                if self.consume_edict(attacker, enemy, EdictRule::AttackCaster)
                    && self.units[attacker].hp > 0
                    && self.can_enemy_target(attacker)
                    && self.units[enemy].toughness > 0
                    && !self.is_crowd_controlled(enemy) =>
            {
                self.resolve_official_enemy_single_hit(
                    enemy,
                    attacker,
                    counter.element,
                    counter.multiplier_bp,
                    counter.sp_hit_milli,
                    None,
                );
                true
            }
            EnemyPassiveKind::StoveHeating { .. } => {
                self.advance_stove_heating(enemy);
                true
            }
            EnemyPassiveKind::ChainLockCounter { max_targets, .. }
                if self.units[enemy].enemy_state.enhanced_state
                    && self.units[enemy].toughness > 0
                    && self.can_enemy_target(attacker)
                    && self.units[enemy].enemy_state.multi_locked_targets.len()
                        < usize::from(max_targets)
                    && !self.units[enemy]
                        .enemy_state
                        .multi_locked_targets
                        .contains(&attacker) =>
            {
                self.units[enemy]
                    .enemy_state
                    .multi_locked_targets
                    .push(attacker);
                self.emit(
                    EventKind::StatusApplied(StatusKind::TargetLock),
                    Some(enemy),
                    Some(attacker),
                );
                true
            }
            _ => false,
        }
    }

    fn on_enemy_attacked_passive_part_5(
        &mut self,
        attacker: usize,
        enemy: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (attacker, enemy);
        match passive {
            EnemyPassiveKind::DomescreenChannelFlip => {
                let locked_fright =
                    self.units[enemy].toughness == 0 || self.is_crowd_controlled(enemy);
                let state = &mut self.units[enemy].enemy_state;
                state.ai_flag = 0;
                if locked_fright {
                    if std::mem::replace(&mut state.enhanced_state, false) {
                        self.emit(
                            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                            Some(attacker),
                            Some(enemy),
                        );
                    }
                } else {
                    state.enhanced_state = !state.enhanced_state;
                    let event = if state.enhanced_state {
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                    } else {
                        EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                    };
                    self.emit(event, Some(attacker), Some(enemy));
                }
                true
            }
            EnemyPassiveKind::DeathrattleLuckyDraw { .. } => {
                // Non-lethal attack resets DeathType so only the lethal attack determines the prize.
                self.units[enemy].enemy_state.aux_counter = 0;
                true
            }
            _ => false,
        }
    }

    fn on_enemy_attacked_passive_part_6(
        &mut self,
        attacker: usize,
        enemy: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (attacker, enemy);
        match passive {
            EnemyPassiveKind::SmileMagic {
                punchline_gain,
                attack_bonus_bp,
                advance_bp,
                shake_delay_bp,
                weight_attack_bp,
                weight_advance_bp,
                weight_shake_bp,
            } if !self.units[enemy].enemy_state.aux_flag
                && self.units[enemy].toughness > 0
                && !self.is_crowd_controlled(enemy) =>
            {
                self.units[enemy].enemy_state.aux_flag = true;
                self.grant_punchline_from_enemy(enemy, punchline_gain);
                let total_weight = u64::from(weight_attack_bp)
                    + u64::from(weight_advance_bp)
                    + u64::from(weight_shake_bp);
                if total_weight > 0 {
                    let roll = self.rng.below(total_weight);
                    let w1 = u64::from(weight_attack_bp);
                    let w2 = w1 + u64::from(weight_advance_bp);
                    if roll < w1 {
                        self.units[enemy].enemy_state.attack_bonus_bp = self.units[enemy]
                            .enemy_state
                            .attack_bonus_bp
                            .saturating_add(attack_bonus_bp);
                        self.emit(
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                            Some(enemy),
                            Some(enemy),
                        );
                    } else if roll < w2 {
                        let teammates: Vec<_> = self
                            .enemies()
                            .filter(|&unit| self.units[unit].hp > 0)
                            .collect();
                        for mate in teammates {
                            let advanced = self
                                .gauge_quanta(mate)
                                .saturating_sub(gauge_for(advance_bp));
                            self.shift_gauge(enemy, mate, advanced, advanced == 0);
                        }
                    } else {
                        let teammates: Vec<_> = self
                            .enemies()
                            .filter(|&unit| unit != enemy && self.units[unit].hp > 0)
                            .collect();
                        for mate in teammates {
                            if self.roll_status(enemy, mate, 10_000, true)
                                && self.apply_debuff(
                                    enemy,
                                    mate,
                                    DebuffKind::StrongReverberation,
                                    0,
                                    1,
                                )
                            {
                                self.delay_action(enemy, mate, shake_delay_bp);
                            }
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }

    fn on_enemy_attacked_passive_part_7(
        &mut self,
        attacker: usize,
        enemy: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (attacker, enemy);
        match passive {
            EnemyPassiveKind::CivilianMechFoeMalfunction {
                normal_hit_traitor_chance_bp,
                ..
            } if self.units[enemy].enemy_state.enhanced_state => {
                if !self.units[enemy].enemy_state.aux_flag
                    && self.units[enemy].enemy_state.aux_counter == 0
                {
                    self.units[enemy].enemy_state.aux_flag = true;
                    if self.rng.below(10_000) < u64::from(normal_hit_traitor_chance_bp) {
                        self.units[enemy].enemy_state.aux_counter = 1;
                    }
                }
                if self.units[enemy].toughness > 0 {
                    // Monster_W3_Clock_03_Charge: OnAfterBeingAttacked -> SetActionDelay(0).
                    self.shift_gauge(enemy, enemy, 0, true);
                }
                true
            }
            EnemyPassiveKind::PalettePeacock {
                color_res_down_bp,
                elation_extra_pigments,
                punchline_per_max_color,
                ..
            } if !self.units[enemy].enemy_state.peacock_colorful
                && self.units[enemy].toughness > 0
                && self.is_party_unit(attacker) =>
            {
                if let Some(elem) = self.plan.units[attacker]
                    .combat_type
                    .map(|kind| kind.element)
                {
                    let hit_elation = std::mem::replace(
                        &mut self.units[enemy].enemy_state.peacock_hit_by_elation,
                        false,
                    );
                    let add_count = 1 + if hit_elation {
                        usize::from(elation_extra_pigments)
                    } else {
                        0
                    };
                    let state = &mut self.units[enemy].enemy_state;
                    for _ in 0..add_count {
                        if state.peacock_pigments.len() < 6 {
                            state.peacock_pigments.push(elem);
                        }
                    }
                    if state.peacock_pigments.len() >= 6 {
                        state.peacock_colorful = true;
                        state.min_toughness_one = false;
                        state.extra_action_enabled = true;
                        let mut counts = [0_u32; Element::COUNT];
                        for &pigment in &state.peacock_pigments {
                            counts[pigment.index()] += 1;
                            state.dynamic_weaknesses[pigment.index()] = true;
                            state.dynamic_res_delta_bp[pigment.index()] = -color_res_down_bp;
                        }
                        let max_count = counts.into_iter().max().unwrap_or(0);
                        self.emit(
                            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                            Some(enemy),
                            Some(enemy),
                        );
                        let punchline = punchline_per_max_color.saturating_mul(max_count);
                        if punchline > 0 {
                            self.grant_punchline_from_enemy(enemy, punchline);
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }
}
