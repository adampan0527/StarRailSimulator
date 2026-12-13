//! Official enemy turn lifecycle and shared mechanic helpers (batch 7).

use crate::Action;
use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EliteAiKind;
use crate::battle::enemy::EnemyActionSelector;
use crate::battle::enemy::EnemyBuffKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::resolve::gauge_for;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn clear_scholar_preach_from(&mut self, source: usize) {
        if matches!(
            &self.plan.units[source].kit,
            Kit::OfficialEnemy(kit)
                if matches!(kit.selector, EnemyActionSelector::Elite(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::Minions(crate::battle::enemy::amphoreus::minions::Ai::Scholar))))
        ) {
            self.units[source].enemy_state.enhanced_state = false;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            let before = self.units[enemy].enemy_state.dispellable_buffs.len();
            self.units[enemy].enemy_state.dispellable_buffs.retain(|buff| {
                !matches!(buff, EnemyBuffKind::ScholarPreach { source: s, .. } if *s == source)
            });
            if self.units[enemy].enemy_state.dispellable_buffs.len() < before
                && self.units[enemy].hp > 0
            {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(source),
                    Some(enemy),
                );
            }
        }
    }

    pub(in crate::battle) fn on_enemy_dot_hit(&mut self, enemy: usize) {
        if self.units[enemy].hp == 0 {
            return;
        }
        let passive = match &self.plan.units[enemy].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => return,
        };
        match passive {
            EnemyPassiveKind::StoveHeating { .. } => {
                self.advance_stove_heating(enemy);
            }
            EnemyPassiveKind::DeathrattleLuckyDraw { .. } => {
                self.units[enemy].enemy_state.aux_counter = 0;
            }
            _ => {}
        }
    }

    pub(in crate::battle) fn advance_stove_heating(&mut self, enemy: usize) {
        let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit else {
            return;
        };
        let EnemyPassiveKind::StoveHeating {
            heat_threshold,
            overload_threshold,
            self_damage_max_hp_bp,
            teammate_damage_max_hp_bp,
            self_defense_down_bp,
            charge_delay_bp,
        } = kit.passive
        else {
            return;
        };
        if self.units[enemy].hp == 0 || self.units[enemy].enemy_state.aux_flag {
            return;
        }
        if !self.units[enemy].enemy_state.enhanced_state {
            let count = self.units[enemy]
                .enemy_state
                .aux_counter
                .saturating_add(1)
                .min(heat_threshold);
            self.units[enemy].enemy_state.aux_counter = count;
            if count == heat_threshold {
                self.cleanse_crowd_control(enemy, enemy);
                if self.enemy_turn == Some(enemy) {
                    self.units[enemy].enemy_state.ai_flag = 7;
                } else if self.units[enemy].toughness > 0 && !self.is_crowd_controlled(enemy) {
                    let state = &mut self.units[enemy].enemy_state;
                    state.enhanced_state = true;
                    state.aux_counter = 0;
                    state.extra_action_enabled = false;
                    state.ai_flag = 8;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(enemy),
                        Some(enemy),
                    );
                    self.shift_gauge(enemy, enemy, gauge_for(charge_delay_bp), false);
                }
            }
        } else {
            let ai_flag = self.units[enemy].enemy_state.ai_flag;
            if matches!(ai_flag, 5 | 7)
                || self.units[enemy].enemy_state.aux_counter >= overload_threshold
            {
                return;
            }
            let count = self.units[enemy]
                .enemy_state
                .aux_counter
                .saturating_add(1)
                .min(overload_threshold);
            self.units[enemy].enemy_state.aux_counter = count;
            if count == overload_threshold {
                self.cleanse_crowd_control(enemy, enemy);
                if self.enemy_turn == Some(enemy) {
                    self.units[enemy].enemy_state.ai_flag = 6;
                } else {
                    self.trigger_kitchen_mishap(
                        enemy,
                        self_damage_max_hp_bp,
                        teammate_damage_max_hp_bp,
                        self_defense_down_bp,
                    );
                }
            }
        }
    }

    pub(in crate::battle) fn trigger_kitchen_mishap(
        &mut self,
        enemy: usize,
        self_damage_max_hp_bp: u32,
        teammate_damage_max_hp_bp: u32,
        self_defense_down_bp: u32,
    ) {
        self.cleanse_crowd_control(enemy, enemy);
        let was_enhanced = {
            let state = &mut self.units[enemy].enemy_state;
            state.aux_counter = 0;
            state.ai_flag = 1;
            state.extra_action_enabled = true;
            std::mem::replace(&mut state.enhanced_state, false)
        };
        if was_enhanced {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(enemy),
                Some(enemy),
            );
        }
        let caster_max_hp = self.effective_max_hp(enemy);
        let teammate_damage = percentage_of(caster_max_hp, teammate_damage_max_hp_bp);
        let self_damage = percentage_of(caster_max_hp, self_damage_max_hp_bp);
        let teammates: Vec<_> = self
            .enemies()
            .filter(|&unit| unit != enemy && self.units[unit].hp > 0)
            .collect();
        for teammate in teammates {
            if teammate_damage > 0 {
                self.deal_damage(
                    enemy,
                    teammate,
                    DamageKind::Additional,
                    teammate_damage,
                    false,
                );
            }
        }
        if self_damage > 0 && self.units[enemy].hp > 0 {
            self.deal_damage(enemy, enemy, DamageKind::Additional, self_damage, false);
        }
        if self.units[enemy].hp > 0 {
            self.apply_permanent_debuff(
                enemy,
                enemy,
                DebuffKind::DefenseDown,
                self_defense_down_bp,
            );
            if self.units[enemy].toughness == 0 {
                self.units[enemy].enemy_state.aux_flag = true;
            }
        }
    }

    pub(in crate::battle) fn strike_pre_hit_enemy_passives_a(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        origin: Option<Action>,
        is_attack: bool,
    ) -> bool {
        let mut trigger_wave_berth_advance = false;
        if self.enemies().contains(&target)
            && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
        {
            match kit.passive {
                EnemyPassiveKind::WaveBerthAndDeathrattleAll { hit_threshold, .. }
                | EnemyPassiveKind::WaveBerthAndDeathrattleAdjacent { hit_threshold, .. }
                | EnemyPassiveKind::HurricaneMother { hit_threshold, .. }
                | EnemyPassiveKind::LadyOfCrashingWaves { hit_threshold, .. } => {
                    let effective_threshold = hit_threshold
                        .saturating_sub(self.manta_passive_up_threshold_reduction)
                        .max(1);
                    let is_eligible_hit = kind == DamageKind::Direct
                        && self.is_party_unit(actor)
                        && !self.resolving_follow_up
                        && (matches!(self.plan.units[actor].kit, Kit::Memosprite { .. })
                            || matches!(
                                origin,
                                Some(
                                    Action::Basic
                                        | Action::Skill
                                        | Action::EnhancedSkill
                                        | Action::Ultimate
                                        | Action::EnhancedUltimate
                                )
                            ));
                    if is_eligible_hit
                        && self.units[target].enemy_state.last_hit_attack_index != self.attack_index
                    {
                        let state = &mut self.units[target].enemy_state;
                        state.last_hit_attack_index = self.attack_index;
                        state.aux_counter = state.aux_counter.saturating_add(1);
                        if state.aux_counter >= effective_threshold {
                            state.aux_counter = 0;
                            trigger_wave_berth_advance = true;
                        }
                    }
                }
                EnemyPassiveKind::SoulGladRevelry { max_stacks, .. } => {
                    if kind == DamageKind::DamageOverTime {
                        let state = &mut self.units[target].enemy_state;
                        state.aux_counter = state.aux_counter.saturating_add(1).min(max_stacks);
                    } else if is_attack
                        && self.is_party_unit(actor)
                        && self.units[target].enemy_state.last_hit_attack_index != self.attack_index
                    {
                        let state = &mut self.units[target].enemy_state;
                        state.last_hit_attack_index = self.attack_index;
                        state.aux_counter = state.aux_counter.saturating_add(1).min(max_stacks);
                    }
                }
                EnemyPassiveKind::DeathrattleLuckyDraw { .. } => {
                    let hit_death_type = if kind == DamageKind::DamageOverTime {
                        1
                    } else if self.is_party_unit(actor) {
                        if origin.is_some_and(Action::is_ultimate) && !self.resolving_follow_up {
                            3
                        } else if kind == DamageKind::FollowUp
                            || matches!(self.plan.units[actor].kit, Kit::Memosprite { .. })
                            || matches!(
                                origin,
                                Some(Action::Skill | Action::EnhancedSkill | Action::AssistSkill)
                            )
                        {
                            2
                        } else if matches!(origin, Some(Action::Basic)) {
                            1
                        } else {
                            0
                        }
                    } else {
                        0
                    };
                    let state = &mut self.units[target].enemy_state;
                    state.aux_counter = state.aux_counter.max(hit_death_type);
                }
                EnemyPassiveKind::CivilianMechFoeMalfunction { .. } => {
                    // Monster_W3_Clock_03_Initiate: OnBeforeBeingHitAll -> ElationDamage forces Is_Traitor = 1.
                    let state = &mut self.units[target].enemy_state;
                    if state.enhanced_state && !state.aux_flag && kind == DamageKind::Elation {
                        state.aux_counter = 1;
                        state.aux_flag = true;
                    }
                }
                EnemyPassiveKind::LimaoReporterPhoto { .. } => {
                    // MMonster_W5_Limao_00_Status: reset attack damage accumulator on each new attack.
                    let state = &mut self.units[target].enemy_state;
                    if state.last_hit_attack_index != self.attack_index {
                        state.last_hit_attack_index = self.attack_index;
                        state.limao_attack_damage = 0;
                    }
                }
                EnemyPassiveKind::PalettePeacock { .. } => {
                    let state = &mut self.units[target].enemy_state;
                    if !state.peacock_colorful && kind == DamageKind::Elation {
                        state.peacock_hit_by_elation = true;
                    }
                }
                _ => {}
            }
        }
        trigger_wave_berth_advance
    }

    pub(in crate::battle) fn strike_pre_hit_enemy_passives_b(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        kind: DamageKind,
    ) {
        if self.enemies().contains(&target)
            && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
        {
            match kit.passive {
                EnemyPassiveKind::DawnRanger {
                    own_element,
                    max_charge,
                    hit_charge,
                } => {
                    let mut should_advance = false;
                    let attacker_is_party = self.is_party_unit(actor);
                    let state = &mut self.units[target].enemy_state;
                    if state.enhanced_state && attacker_is_party {
                        if state.last_hit_attack_index != self.attack_index {
                            state.last_hit_attack_index = self.attack_index;
                            state.ranger_hit_this_attack = false;
                            state.ranger_special_this_attack = false;
                        }
                        if !state.ranger_hit_this_attack {
                            state.ranger_hit_this_attack = true;
                            state.aux_counter =
                                state.aux_counter.saturating_add(hit_charge).min(max_charge);
                        }
                        if !state.ranger_special_this_attack
                            && element == own_element
                            && !matches!(kind, DamageKind::DamageOverTime | DamageKind::Additional)
                        {
                            state.ranger_special_this_attack = true;
                            should_advance = true;
                        }
                        if state.aux_counter >= max_charge {
                            state.ai_flag = 6;
                            should_advance = true;
                        }
                    }
                    if should_advance && self.units[target].toughness > 0 {
                        self.shift_gauge(target, target, 0, true);
                    }
                }
                EnemyPassiveKind::AsStarcrusherBoss { .. } => {
                    let attacker_is_party = self.is_party_unit(actor);
                    let target_unbroken = self.units[target].toughness > 0;
                    let summon_id = {
                        let state = &mut self.units[target].enemy_state;
                        if attacker_is_party
                            && target_unbroken
                            && !matches!(kind, DamageKind::DamageOverTime | DamageKind::Additional)
                            && state.last_hit_attack_index != self.attack_index
                        {
                            state.last_hit_attack_index = self.attack_index;
                            if state.boss_phase >= 2 {
                                let next_idx = state.aux_counter;
                                state.aux_counter = state.aux_counter.wrapping_add(1);
                                Some(if next_idx.is_multiple_of(2) {
                                    "8022031"
                                } else {
                                    "8022021"
                                })
                            } else {
                                Some("8022031")
                            }
                        } else {
                            None
                        }
                    };
                    if let Some(enemy_id) = summon_id {
                        self.summon_specific_enemy(target, enemy_id, None);
                    }
                }
                EnemyPassiveKind::StarcrusherCarapace { .. } => {
                    let attacker_is_party = self.is_party_unit(actor);
                    let target_unbroken = self.units[target].toughness > 0;
                    let summon_id = {
                        let state = &mut self.units[target].enemy_state;
                        if attacker_is_party
                            && state.enhanced_state
                            && target_unbroken
                            && !matches!(kind, DamageKind::DamageOverTime | DamageKind::Additional)
                            && state.last_hit_attack_index != self.attack_index
                        {
                            state.last_hit_attack_index = self.attack_index;
                            if state.aux_flag {
                                // Phase 2 孕灾虫甲: alternates summoning 蚀蛰虫 (8022030) and 次蛰虫 (8022020).
                                let next_idx = state.aux_counter;
                                state.aux_counter = state.aux_counter.wrapping_add(1);
                                Some(if next_idx.is_multiple_of(2) {
                                    "8022030"
                                } else {
                                    "8022020"
                                })
                            } else {
                                // Phase 1 孳孽虫甲: summons 蚀蛰虫 (8022030).
                                Some("8022030")
                            }
                        } else {
                            None
                        }
                    };
                    if let Some(enemy_id) = summon_id {
                        self.summon_specific_enemy(target, enemy_id, None);
                    }
                }
                _ => {}
            }
        }
    }
}
