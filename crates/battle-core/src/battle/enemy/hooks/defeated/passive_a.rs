//! Official enemy defeat deathrattle handlers (part A).

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

impl Battle<'_> {
    pub(super) fn on_enemy_defeated_passive_part_1(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::WaveBerthAndDeathrattleAll {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element,
                            multiplier_bp: caster_max_hp_ratio_bp,
                            toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                }
                true
            }
            EnemyPassiveKind::DeathrattleExplodeAllTeammates {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                def_down_chance_bp,
                def_down_bp,
                def_down_turns,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element,
                            multiplier_bp: caster_max_hp_ratio_bp,
                            toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                    if self.units[mate].hp > 0
                        && self.roll_status(dead_enemy, mate, def_down_chance_bp, false)
                    {
                        self.apply_debuff(
                            dead_enemy,
                            mate,
                            DebuffKind::DefenseDown,
                            def_down_bp,
                            def_down_turns,
                        );
                    }
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn on_enemy_defeated_passive_part_2(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::DeathrattleStingBurst {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                vuln_stacks_added,
                vuln_per_stack_bp,
                vuln_max_stacks,
                vuln_turns,
            }
            | EnemyPassiveKind::JuvenileStingSplit {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                vuln_stacks_added,
                vuln_per_stack_bp,
                vuln_max_stacks,
                vuln_turns,
                ..
            }
            | EnemyPassiveKind::SamJuvenileSting {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                vuln_stacks_added,
                vuln_per_stack_bp,
                vuln_max_stacks,
                vuln_turns,
                ..
            }
            | EnemyPassiveKind::TrueStingSwarm {
                deathrattle_element: element,
                deathrattle_max_hp_ratio_bp: caster_max_hp_ratio_bp,
                deathrattle_toughness: toughness,
                deathrattle_vuln_stacks: vuln_stacks_added,
                deathrattle_vuln_per_stack_bp: vuln_per_stack_bp,
                deathrattle_vuln_max_stacks: vuln_max_stacks,
                deathrattle_vuln_turns: vuln_turns,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element,
                            multiplier_bp: caster_max_hp_ratio_bp,
                            toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                    if self.units[mate].hp > 0 {
                        self.apply_swarm_vulnerability(
                            dead_enemy,
                            mate,
                            vuln_stacks_added,
                            vuln_per_stack_bp,
                            vuln_max_stacks,
                            vuln_turns,
                        );
                    }
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn on_enemy_defeated_passive_part_3(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::StarcrusherCarapace {
                deathrattle_max_hp_ratio_bp,
                deathrattle_toughness,
                deathrattle_vuln_stacks,
                deathrattle_vuln_per_stack_bp,
                deathrattle_vuln_max_stacks,
                deathrattle_vuln_turns,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element: Element::Quantum,
                            multiplier_bp: deathrattle_max_hp_ratio_bp,
                            toughness: deathrattle_toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                    if self.units[mate].hp > 0 {
                        self.apply_swarm_vulnerability(
                            dead_enemy,
                            mate,
                            deathrattle_vuln_stacks,
                            deathrattle_vuln_per_stack_bp,
                            deathrattle_vuln_max_stacks,
                            deathrattle_vuln_turns,
                        );
                    }
                }
                true
            }
            EnemyPassiveKind::AsDoomsdayPart { .. } => {
                if let Some(owner) = self.units[dead_enemy].enemy_state.summon_owner
                    && self.units[owner].hp > 0
                {
                    let any_part_alive = self.enemies().any(|unit| {
                        unit != dead_enemy
                            && self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(owner)
                            && matches!(
                                &self.plan.units[unit].kit,
                                Kit::OfficialEnemy(k)
                                    if matches!(k.passive, EnemyPassiveKind::AsDoomsdayPart { .. })
                            )
                    });
                    if !any_part_alive {
                        self.as_doomsday_expose_core(killer, owner);
                    }
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn on_enemy_defeated_passive_part_4(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::AsStarcrusherBoss {
                deathrattle_max_hp_ratio_bp,
                deathrattle_toughness,
                deathrattle_vuln_stacks,
                deathrattle_vuln_per_stack_bp,
                deathrattle_vuln_max_stacks,
                deathrattle_vuln_turns,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element: Element::Quantum,
                            multiplier_bp: deathrattle_max_hp_ratio_bp,
                            toughness: deathrattle_toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                    if self.units[mate].hp > 0 {
                        self.apply_swarm_vulnerability(
                            dead_enemy,
                            mate,
                            deathrattle_vuln_stacks,
                            deathrattle_vuln_per_stack_bp,
                            deathrattle_vuln_max_stacks,
                            deathrattle_vuln_turns,
                        );
                    }
                }
                true
            }
            EnemyPassiveKind::AsStarcrusherGnawSting {
                death_hp_ratio_bp,
                death_vuln_per_stack_bp,
                death_vuln_turns,
                death_vuln_max_stacks,
                death_party_heal_bp,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                self.as_starcrusher_minion_deathrattle(
                    dead_enemy,
                    Element::Quantum,
                    death_hp_ratio_bp,
                    death_vuln_per_stack_bp,
                    death_vuln_turns,
                    death_vuln_max_stacks,
                );
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for ally in allies {
                    let heal = percentage_of(self.effective_max_hp(ally), death_party_heal_bp);
                    if heal > 0 {
                        self.heal_unit(dead_enemy, ally, heal);
                    }
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn on_enemy_defeated_passive_part_5(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::AsStarcrusherLesserSting {
                death_hp_ratio_bp,
                death_vuln_per_stack_bp,
                death_vuln_turns,
                death_vuln_max_stacks,
                death_party_sp,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                self.as_starcrusher_minion_deathrattle(
                    dead_enemy,
                    Element::Wind,
                    death_hp_ratio_bp,
                    death_vuln_per_stack_bp,
                    death_vuln_turns,
                    death_vuln_max_stacks,
                );
                if death_party_sp > 0 {
                    let cap = self.skill_point_cap();
                    self.skill_points = self.skill_points.saturating_add(death_party_sp).min(cap);
                }
                true
            }
            EnemyPassiveKind::AsCocoliaGepard { .. } => {
                self.units[dead_enemy]
                    .enemy_state
                    .as_cocolia_gepard_guard_active = false;
                self.as_cocolia_unlock_boss_toughness(dead_enemy);
                true
            }
            EnemyPassiveKind::AsCocoliaIceEdge { is_first, .. } => {
                self.as_cocolia_on_ice_edge_defeated(killer, dead_enemy, is_first);
                true
            }
            EnemyPassiveKind::ArgentiHonoredStatue {
                deathrattle_dmg_bp,
                normal_stacks,
                soulfreed_stacks,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                if self.is_party_unit(killer) && self.units[killer].hp > 0 {
                    let stacks = if self.units[dead_enemy].enemy_state.enhanced_state {
                        soulfreed_stacks
                    } else {
                        normal_stacks
                    };
                    let bonus = u32::from(stacks).saturating_mul(deathrattle_dmg_bp);
                    let state = &mut self.units[killer].enemy_state;
                    state.enhanced_damage_bonus_bp =
                        state.enhanced_damage_bonus_bp.saturating_add(bonus);
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn on_enemy_defeated_passive_part_6(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::ArgentiSpeartipStatue {
                normal_max_hp_ratio_bp,
                normal_toughness,
                soulfreed_max_hp_ratio_bp,
                soulfreed_toughness,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let (ratio_bp, toughness) = if self.units[dead_enemy].enemy_state.enhanced_state {
                    (soulfreed_max_hp_ratio_bp, soulfreed_toughness)
                } else {
                    (normal_max_hp_ratio_bp, normal_toughness)
                };
                let teammates: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != dead_enemy && self.is_targetable(unit))
                    .collect();
                for mate in teammates {
                    if self.units[mate].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        mate,
                        DamageKind::Direct,
                        Hit {
                            element: Element::Physical,
                            multiplier_bp: ratio_bp,
                            toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                }
                true
            }
            EnemyPassiveKind::ArgentiShieldStatue => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let soulfreed = self.units[dead_enemy].enemy_state.enhanced_state;
                let recipients: Vec<_> = if soulfreed {
                    self.party_units()
                        .filter(|&unit| self.units[unit].hp > 0)
                        .collect()
                } else if self.is_party_unit(killer) && self.units[killer].hp > 0 {
                    vec![killer]
                } else {
                    Vec::new()
                };
                for recipient in recipients {
                    if !self.units[recipient].enemy_state.barrier_active {
                        self.units[recipient].enemy_state.barrier_active = true;
                        self.emit(
                            EventKind::StatusApplied(StatusKind::Barrier),
                            Some(dead_enemy),
                            Some(recipient),
                        );
                    }
                }
                true
            }
            EnemyPassiveKind::WarArmor {
                scholar_death_buff: Some((speed_up_bp, damage_up_bp, turns)),
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                if killer < self.plan.ally_count && self.units[killer].hp > 0 {
                    self.apply_speed_up(dead_enemy, killer, speed_up_bp, turns);
                    let expires = self.units[killer].normal_turns.saturating_add(turns);
                    self.units[killer].scholar_fire_damage_bp = damage_up_bp;
                    self.units[killer].scholar_fire_expires_after_turn = expires;
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn on_enemy_defeated_passive_part_7(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::DeathrattleAdvanceAdjacent => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let neighbors: Vec<_> = self
                    .adjacent_enemies(dead_enemy)
                    .filter(|&unit| self.is_targetable(unit))
                    .collect();
                for neighbor in neighbors {
                    self.shift_gauge(dead_enemy, neighbor, 0, true);
                }
                true
            }
            EnemyPassiveKind::DeathrattleExplodeAdjacent {
                element,
                caster_max_hp_ratio_bp,
                toughness,
            }
            | EnemyPassiveKind::WaveBerthAndDeathrattleAdjacent {
                element,
                caster_max_hp_ratio_bp,
                toughness,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let neighbors: Vec<_> = self
                    .adjacent_enemies(dead_enemy)
                    .filter(|&unit| self.is_targetable(unit))
                    .collect();
                for neighbor in neighbors {
                    if self.units[neighbor].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        neighbor,
                        DamageKind::Direct,
                        Hit {
                            element,
                            multiplier_bp: caster_max_hp_ratio_bp,
                            toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                }
                true
            }
            EnemyPassiveKind::DeathrattleGrantPartyEnergy { energy_milli } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .collect();
                for ally in allies {
                    self.gain_energy(dead_enemy, ally, energy_milli);
                }
                true
            }
            _ => false,
        }
    }
}
