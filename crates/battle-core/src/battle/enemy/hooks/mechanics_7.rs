//! Official enemy turn lifecycle and shared mechanic helpers (batch 7).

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
}
