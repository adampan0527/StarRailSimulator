//! Aquila boss temperature, thunder, and part-repair helpers.

use crate::DamageKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;

impl Battle<'_> {
    pub(in crate::battle) fn aquila_init_wave(&mut self, boss: usize) {
        self.summon_specific_enemy(boss, "4012090", None);
        self.summon_specific_enemy(boss, "4012091", None);
    }

    pub(in crate::battle) fn aquila_find_living_boss(&self) -> Option<usize> {
        self.enemies().find(|&unit| {
            self.units[unit].hp > 0
                && matches!(
                    &self.plan.units[unit].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, EnemyPassiveKind::AquilaBoss { .. })
                )
        })
    }

    pub(in crate::battle) fn aquila_temperature_damage_bonus_bp(&self) -> u32 {
        let Some(boss) = self.aquila_find_living_boss() else {
            return 0;
        };
        if self.units[boss].enemy_state.boss_phase > 1 {
            return 0;
        }
        let per_deg = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AquilaBoss {
                    temp_dmg_bonus_per_deg_bp,
                    ..
                } => temp_dmg_bonus_per_deg_bp,
                _ => 0,
            },
            _ => 0,
        };
        self.units[boss]
            .enemy_state
            .aquila_temperature
            .saturating_mul(per_deg)
    }

    pub(in crate::battle) fn aquila_on_any_turn_started(&mut self, actor: usize) {
        let Some(boss) = self.aquila_find_living_boss() else {
            return;
        };
        if self.units[boss].enemy_state.boss_phase > 1 {
            return;
        }
        self.aquila_add_temperature(boss, 1);
        if self.is_party_unit(actor) && self.units[actor].hp > 1 {
            let temp = self.units[boss].enemy_state.aquila_temperature;
            let dot_bp = match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AquilaBoss {
                        temp_dot_atk_bp, ..
                    } => temp_dot_atk_bp,
                    _ => 0,
                },
                _ => 0,
            };
            if temp > 0 && dot_bp > 0 {
                // 401501114 酷阳 / 太阳风暴: non-lethal Fire DoT based on Temperature (preserves >= 1 HP).
                let raw =
                    percentage_of(self.effective_attack(boss), dot_bp.saturating_mul(temp)).max(1);
                let max_loss = self.units[actor].hp.saturating_sub(1);
                let dmg = raw.min(max_loss);
                if dmg > 0 {
                    self.deal_damage(boss, actor, DamageKind::DamageOverTime, dmg, false);
                }
            }
        }
    }

    pub(in crate::battle) fn aquila_add_temperature(&mut self, boss: usize, delta: u32) {
        let temp = &mut self.units[boss].enemy_state.aquila_temperature;
        *temp = temp.saturating_add(delta).min(100);
    }

    pub(in crate::battle) fn aquila_add_thunder(&mut self, boss: usize, delta: u8) {
        let dark = &mut self.units[boss].enemy_state.aquila_thunder_dark;
        *dark = dark.saturating_add(delta).min(60);
    }

    pub(in crate::battle) fn aquila_add_black_tide_sync(&mut self, boss: usize, delta: u32) {
        let sync = &mut self.units[boss].enemy_state.aquila_black_tide_sync;
        *sync = sync.saturating_add(delta).min(100);
    }

    pub(in crate::battle) fn aquila_apply_corruption(&mut self, target: usize, amount: u32) {
        if !self.is_party_unit(target) || self.units[target].hp == 0 || amount == 0 {
            return;
        }
        let max_hp = self.effective_max_hp(target);
        let cap = max_hp.saturating_sub(1);
        let corr = &mut self.units[target].aquila_corruption;
        *corr = corr.saturating_add(amount).min(cap);
    }

    pub(in crate::battle) fn aquila_repair_part(&mut self, boss: usize, is_right: bool) {
        let target_id = if is_right { "4012090" } else { "4012091" };
        let part = self.enemies().find(|&unit| {
            self.units[unit].enemy_state.summon_owner == Some(boss)
                && self.is_official_enemy_id(unit, target_id)
        });
        if let Some(part) = part {
            let max_hp = self.effective_max_hp(part).max(1);
            let max_toughness = self.plan.units[part].kit.max_toughness();
            self.units[part].departed = false;
            self.units[part].hp = max_hp;
            self.units[part].enemy_state.aquila_part_disabled = false;
            self.units[part].enemy_state.dormant_summon = false;
            self.set_toughness(boss, part, max_toughness);
        }
    }

    pub(in crate::battle) fn aquila_on_enemy_hit_by_ally(&mut self, actor: usize) {
        let Some(boss) = self.aquila_find_living_boss() else {
            return;
        };
        let phase = self.units[boss].enemy_state.boss_phase;
        if phase <= 1 && self.units[boss].enemy_state.aquila_helium_flash > 0 {
            self.units[boss].enemy_state.aquila_helium_flash = self.units[boss]
                .enemy_state
                .aquila_helium_flash
                .saturating_sub(1);
        } else if phase == 2 && self.units[boss].enemy_state.aquila_ionized {
            self.aquila_contest_thunder(actor, boss, 1);
        }
    }

    pub(in crate::battle) fn aquila_on_ally_action_finished(&mut self, actor: usize) {
        let Some(boss) = self.aquila_find_living_boss() else {
            return;
        };
        if self.units[boss].enemy_state.boss_phase < 3 {
            return;
        }
        let sync = self.units[boss].enemy_state.aquila_black_tide_sync;
        if sync == 0 || !self.is_party_unit(actor) || self.units[actor].hp <= 1 {
            return;
        }
        let hit_any = self.enemies().any(|unit| {
            self.units[unit].enemy_state.aquila_last_hit_attack_index == self.attack_index
        });
        if !hit_any {
            return;
        }
        // 401501122 至暗潮汐: non-lethal True DMG backlash based on Black Tide Sync Rate (preserves >= 1 HP).
        let raw = percentage_of(self.effective_max_hp(actor), sync.saturating_mul(20)).max(1);
        let dmg = raw.min(self.units[actor].hp.saturating_sub(1));
        if dmg > 0 {
            self.deal_damage(boss, actor, DamageKind::Additional, dmg, false);
        }
    }

    pub(in crate::battle) fn aquila_contest_thunder(
        &mut self,
        actor: usize,
        boss: usize,
        amount: u8,
    ) {
        let shifted = {
            let state = &mut self.units[boss].enemy_state;
            let take = state.aquila_thunder_dark.min(amount);
            state.aquila_thunder_dark = state.aquila_thunder_dark.saturating_sub(take);
            state.aquila_thunder_light = state.aquila_thunder_light.saturating_add(take);
            take
        };
        if shifted > 0 && self.units[boss].enemy_state.aquila_thunder_dark == 0 {
            // 401501109: when all Thundercloud stacks are contested, Aquila immediately suffers Weakness Break.
            let current_toughness = self.units[boss].toughness;
            if current_toughness > 0 {
                self.set_toughness(actor, boss, 0);
                self.on_enemy_weakness_broken(actor, boss);
            } else {
                let total = std::mem::take(&mut self.units[boss].enemy_state.aquila_thunder_light);
                self.units[boss].enemy_state.aquila_ionized = false;
                self.units[boss].enemy_state.enhanced_state = false;
                self.units[boss].enemy_state.ai_flag = 1;
                if total > 0 && self.units[boss].hp > 0 {
                    self.aquila_deal_thunder_self_damage(actor, boss, total);
                }
            }
        }
    }

    pub(in crate::battle) fn aquila_deal_thunder_self_damage(
        &mut self,
        actor: usize,
        boss: usize,
        stacks: u8,
    ) {
        let self_dmg_bp = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AquilaBoss {
                    thunder_self_dmg_bp,
                    ..
                } => thunder_self_dmg_bp,
                _ => 50,
            },
            _ => 50,
        };
        let dmg = percentage_of(
            self.effective_max_hp(boss),
            self_dmg_bp.saturating_mul(u32::from(stacks)),
        )
        .max(1);
        self.deal_damage(actor, boss, DamageKind::Additional, dmg, false);
    }

    pub(in crate::battle) fn aquila_try_disable_part(
        &mut self,
        actor: usize,
        target: usize,
    ) -> bool {
        if !matches!(
            &self.plan.units[target].kit,
            Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::AquilaPart { .. })
        ) {
            return false;
        }
        let max_hp = self.effective_max_hp(target).max(1);
        self.units[target].hp = max_hp;
        self.units[target].departed = true;
        self.units[target].enemy_state.aquila_part_disabled = true;
        if let Some(owner) = self.units[target].enemy_state.summon_owner
            && self.units[owner].hp > 0
        {
            self.aquila_on_part_or_crow_fatal(actor, owner);
        }
        true
    }

    pub(in crate::battle) fn aquila_on_part_or_crow_fatal(&mut self, actor: usize, boss: usize) {
        let (part_break_toughness, thunder_kill_shift) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AquilaBoss {
                    part_break_toughness,
                    thunder_kill_shift,
                    ..
                } => (part_break_toughness, thunder_kill_shift),
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].toughness > 0 && !self.units[boss].enemy_state.toughness_locked {
            let next = self.units[boss]
                .toughness
                .saturating_sub(part_break_toughness);
            self.set_toughness(actor, boss, next);
            if next == 0 {
                self.on_enemy_weakness_broken(actor, boss);
            }
        }
        if self.units[boss].hp == 0 {
            return;
        }
        let phase = self.units[boss].enemy_state.boss_phase;
        if phase <= 1 {
            self.units[boss].enemy_state.aquila_temperature = self.units[boss]
                .enemy_state
                .aquila_temperature
                .saturating_sub(10);
        } else if phase == 2 {
            if self.units[boss].enemy_state.aquila_ionized {
                self.aquila_contest_thunder(actor, boss, thunder_kill_shift);
            } else {
                let removed = self.units[boss]
                    .enemy_state
                    .aquila_thunder_dark
                    .min(thunder_kill_shift);
                self.units[boss].enemy_state.aquila_thunder_dark = self.units[boss]
                    .enemy_state
                    .aquila_thunder_dark
                    .saturating_sub(removed);
                if removed > 0 {
                    self.aquila_deal_thunder_self_damage(actor, boss, removed);
                }
            }
        } else {
            self.units[boss].enemy_state.aquila_black_tide_sync = self.units[boss]
                .enemy_state
                .aquila_black_tide_sync
                .saturating_sub(10);
        }
    }

    pub(in crate::battle) fn aquila_try_black_erosion(&mut self, target: usize) -> bool {
        let Some(boss) = self.aquila_find_living_boss() else {
            return false;
        };
        if self.units[boss].enemy_state.boss_phase < 3 || self.units[target].aquila_black_erosion {
            return false;
        }
        let has_other_active_ally = self.allies().any(|unit| {
            unit != target && self.units[unit].hp > 0 && !self.units[unit].aquila_black_erosion
        });
        if has_other_active_ally {
            // 401501121 黑潮: lethal hit puts ally into 黑蚀 (1 HP, untargetable, cannot act) while others remain.
            self.units[target].hp = 1;
            self.units[target].aquila_black_erosion = true;
            self.units[target].departed = true;
            true
        } else {
            // All allies are now in 黑蚀 or defeated -> defeat.
            false
        }
    }
}
