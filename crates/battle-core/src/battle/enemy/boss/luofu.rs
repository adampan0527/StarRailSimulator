//! Hoolay Moon Rage boss mechanic helpers.

use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn summon_hoolay_wolves(
        &mut self,
        actor: usize,
        wolf_delay_bp: [u32; 2],
    ) {
        for (idx, enemy_id) in ["2032010", "2032020"].into_iter().enumerate() {
            let living_enemies = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .count();
            if living_enemies >= 5 {
                break;
            }
            let slot = self.enemies().find(|&unit| {
                self.units[unit].hp == 0
                    && self.units[unit].enemy_state.dormant_summon
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(other) if other.enemy_id == enemy_id
                    )
            });
            if let Some(slot) = slot {
                self.activate_dormant_summon(actor, slot, false, Some(wolf_delay_bp[idx]));
                if self.enemy_moon_rage_active {
                    let st = &mut self.units[slot].enemy_state;
                    st.moon_rage = true;
                    st.speed_ratio_bonus_bp = 4_000;
                }
            }
        }
    }

    pub(in crate::battle) fn on_hoolay_enemy_attack_in_moon_rage(&mut self) {
        let hoolays: Vec<(usize, u8, u32, u32)> = self
            .enemies()
            .filter_map(|enemy| {
                if self.units[enemy].hp == 0 || !self.units[enemy].enemy_state.moon_rage {
                    return None;
                }
                let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit else {
                    return None;
                };
                match kit.passive {
                    EnemyPassiveKind::HoolayWarhead {
                        max_bloodlust,
                        lupine_chase_multiplier_bp,
                        lupine_chase_sp_hit_milli,
                        ..
                    } => Some((
                        enemy,
                        max_bloodlust,
                        lupine_chase_multiplier_bp,
                        lupine_chase_sp_hit_milli,
                    )),
                    _ => None,
                }
            })
            .collect();
        for (hoolay, max_bloodlust, chase_mult_bp, chase_sp_milli) in hoolays {
            if self.units[hoolay].hp == 0 {
                continue;
            }
            let count = self.units[hoolay]
                .enemy_state
                .hoolay_bloodlust
                .saturating_add(1)
                .min(max_bloodlust);
            self.units[hoolay].enemy_state.hoolay_bloodlust = count;
            if count >= max_bloodlust
                && self.units[hoolay].toughness > 0
                && !self.is_crowd_controlled(hoolay)
            {
                self.units[hoolay].enemy_state.hoolay_bloodlust = 0;
                if let Some(target) = self.select_official_enemy_target(hoolay) {
                    self.resolve_official_enemy_single_hit(
                        hoolay,
                        target,
                        Element::Thunder,
                        chase_mult_bp,
                        chase_sp_milli,
                        None,
                    );
                }
            }
        }
    }

    pub(in crate::battle) fn on_hoolay_ally_attack_in_moon_rage(&mut self, attacker: usize) {
        if !self.enemy_moon_rage_active {
            return;
        }
        let hoolays: Vec<(usize, u8, u16, u32)> = self
            .enemies()
            .filter_map(|enemy| {
                if self.units[enemy].hp == 0
                    || !self.units[enemy].enemy_state.moon_rage
                    || self.units[enemy].enemy_state.hoolay_bloodlust == 0
                {
                    return None;
                }
                let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit else {
                    return None;
                };
                match kit.passive {
                    EnemyPassiveKind::HoolayWarhead {
                        reset_bloodlust,
                        zero_bloodlust_toughness_damage,
                        zero_bloodlust_delay_bp,
                        ..
                    } => Some((
                        enemy,
                        reset_bloodlust,
                        zero_bloodlust_toughness_damage,
                        zero_bloodlust_delay_bp,
                    )),
                    _ => None,
                }
            })
            .collect();
        for (hoolay, reset_bloodlust, toughness_dmg, delay_bp) in hoolays {
            if self.units[hoolay].hp == 0 {
                continue;
            }
            let next = self.units[hoolay]
                .enemy_state
                .hoolay_bloodlust
                .saturating_sub(1);
            self.units[hoolay].enemy_state.hoolay_bloodlust = next;
            if next == 0 {
                self.units[hoolay].enemy_state.hoolay_bloodlust = reset_bloodlust;
                self.delay_action(attacker, hoolay, delay_bp as u16);
                let current_toughness = self.units[hoolay].toughness;
                if current_toughness > 0 && !self.units[hoolay].enemy_state.toughness_locked {
                    let next_toughness = current_toughness.saturating_sub(toughness_dmg);
                    self.set_toughness(attacker, hoolay, next_toughness);
                    if next_toughness == 0 {
                        self.on_enemy_weakness_broken(attacker, hoolay);
                    }
                }
            }
        }
    }
}
