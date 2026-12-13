//! Apocalyptic Shadow shared, Doomsday Beast, Starcrusher, and Cocolia helpers.

use crate::DamageKind;
use crate::EventKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EnemyOnHit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

use crate::battle::resolve::gauge_for;

impl Battle<'_> {
    pub(in crate::battle) fn as_grant_break_party_reward(&mut self, source: usize) {
        let cap = self.skill_point_cap();
        self.skill_points = cap;
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for ally in allies {
            let max_energy = self.energy_capacity_milli(ally);
            if max_energy > 0 && self.units[ally].energy_milli < max_energy {
                let delta = max_energy - self.units[ally].energy_milli;
                self.restore_energy_flat(source, ally, delta);
            }
        }
    }

    pub(in crate::battle) fn as_adjacent_allies(&self, primary: usize) -> Vec<usize> {
        let mut out = Vec::new();
        if let Some(left) = primary.checked_sub(1)
            && self.can_enemy_target(left)
        {
            out.push(left);
        }
        if primary + 1 < self.plan.ally_count && self.can_enemy_target(primary + 1) {
            out.push(primary + 1);
        }
        out
    }

    pub(in crate::battle) fn as_tenacity_params(&self, target: usize) -> Option<(u32, u32)> {
        let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit else {
            return None;
        };
        match kit.passive {
            EnemyPassiveKind::AsDoomsdayCore {
                tenacity_base_dr_bp,
                tenacity_per_weak_bp,
                ..
            }
            | EnemyPassiveKind::AsDoomsdayPart {
                tenacity_base_dr_bp,
                tenacity_per_weak_bp,
                ..
            }
            | EnemyPassiveKind::AsCocoliaBoss {
                tenacity_base_dr_bp,
                tenacity_per_weak_bp,
                ..
            }
            | EnemyPassiveKind::AsCocoliaGepard {
                tenacity_base_dr_bp,
                tenacity_per_weak_bp,
            }
            | EnemyPassiveKind::AsCocoliaIceEdge {
                tenacity_base_dr_bp,
                tenacity_per_weak_bp,
                ..
            } => Some((tenacity_base_dr_bp, tenacity_per_weak_bp)),
            _ => None,
        }
    }

    pub(in crate::battle) fn as_tenacity_reduction_bp(&self, target: usize) -> u32 {
        let Some((base_dr, per_weak)) = self.as_tenacity_params(target) else {
            return 0;
        };
        let bonus = self
            .count_active_weaknesses(target)
            .saturating_mul(per_weak);
        base_dr.saturating_sub(bonus)
    }

    pub(in crate::battle) fn as_tenacity_vulnerability_bp(&self, target: usize) -> u32 {
        let Some((base_dr, per_weak)) = self.as_tenacity_params(target) else {
            return 0;
        };
        let bonus = self
            .count_active_weaknesses(target)
            .saturating_mul(per_weak);
        bonus.saturating_sub(base_dr)
    }

    pub(in crate::battle) fn as_doomsday_init_wave(&mut self, boss: usize) {
        self.units[boss].departed = true;
        self.summon_specific_enemy(boss, "8012146", None);
        self.summon_specific_enemy(boss, "8013145", None);
        self.summon_specific_enemy(boss, "8012147", None);
    }

    pub(in crate::battle) fn as_doomsday_revive_parts(&mut self, boss: usize) {
        let boss_phase = self.units[boss].enemy_state.boss_phase;
        let (unbroken_dr_bp, broken_vuln_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsDoomsdayCore {
                    unbroken_dr_bp,
                    broken_vuln_bp,
                    ..
                } => (unbroken_dr_bp, broken_vuln_bp),
                _ => (0, 0),
            },
            _ => (0, 0),
        };
        self.units[boss].departed = true;
        {
            let state = &mut self.units[boss].enemy_state;
            state.damage_reduction_bp = unbroken_dr_bp;
            if state.as_doomsday_broken_vuln_active {
                state.as_doomsday_broken_vuln_active = false;
                state.incoming_vulnerability_bp = state
                    .incoming_vulnerability_bp
                    .saturating_sub(broken_vuln_bp);
            }
        }
        for part_id in ["8012146", "8013145", "8012147"] {
            let existing = self.enemies().find(|&unit| {
                self.is_official_enemy_id(unit, part_id)
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            });
            if let Some(slot) = existing {
                let max_hp = self.effective_max_hp(slot).max(1);
                let max_t = self.plan.units[slot].kit.max_toughness();
                self.units[slot].hp = max_hp;
                self.units[slot].toughness = max_t;
                self.units[slot].departed = false;
                self.units[slot].enemy_state.dormant_summon = false;
                self.units[slot].enemy_state.boss_phase = boss_phase;
                self.units[slot].enemy_state.ai_flag = 1;
                self.units[slot].enemy_state.as_doomsday_enhance_level = 0;
                self.units[slot].enemy_state.as_doomsday_charged = false;
                if let Kit::OfficialEnemy(pkit) = &self.plan.units[slot].kit
                    && let EnemyPassiveKind::AsDoomsdayPart {
                        has_safeguard: true,
                        unbroken_dr_bp: part_dr,
                        broken_vuln_bp: part_vuln,
                        ..
                    } = pkit.passive
                {
                    let st = &mut self.units[slot].enemy_state;
                    st.damage_reduction_bp = part_dr;
                    if st.as_doomsday_broken_vuln_active {
                        st.as_doomsday_broken_vuln_active = false;
                        st.incoming_vulnerability_bp =
                            st.incoming_vulnerability_bp.saturating_sub(part_vuln);
                    }
                }
            } else {
                self.summon_specific_enemy(boss, part_id, None);
            }
        }
    }

    pub(in crate::battle) fn as_doomsday_expose_core(&mut self, killer: usize, boss: usize) {
        let (broken_vuln_bp, broken_delay_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsDoomsdayCore {
                    broken_vuln_bp,
                    broken_delay_bp,
                    ..
                } => (broken_vuln_bp, broken_delay_bp),
                _ => (0, 0),
            },
            _ => (0, 0),
        };
        self.units[boss].departed = false;
        self.units[boss].toughness = 0;
        {
            let state = &mut self.units[boss].enemy_state;
            state.damage_reduction_bp = 0;
            if !state.as_doomsday_broken_vuln_active {
                state.as_doomsday_broken_vuln_active = true;
                state.incoming_vulnerability_bp = state
                    .incoming_vulnerability_bp
                    .saturating_add(broken_vuln_bp);
            }
        }
        if broken_delay_bp > 0 {
            let delayed = self.units[boss]
                .gauge_quanta
                .saturating_add(gauge_for(broken_delay_bp.min(u32::from(u16::MAX)) as u16));
            self.shift_gauge(killer, boss, delayed, false);
        }
        self.as_grant_break_party_reward(boss);
    }

    pub(in crate::battle) fn as_doomsday_apply_enchant(
        &mut self,
        actor: usize,
        target: usize,
        quantum: bool,
    ) {
        if quantum {
            self.units[target].as_doomsday_quantum_enchant = true;
        } else {
            self.units[target].as_doomsday_imaginary_enchant = true;
        }
        // 湮灭碰撞: having both Quantum & Imaginary Enchant simultaneously triggers collision!
        if self.units[target].as_doomsday_quantum_enchant
            && self.units[target].as_doomsday_imaginary_enchant
        {
            self.units[target].as_doomsday_quantum_enchant = false;
            self.units[target].as_doomsday_imaginary_enchant = false;
            let (mult_bp, delay_bp, dot_bp) = match &self.plan.units[actor].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::AsDoomsdayPart {
                        collision_mult_bp,
                        collision_delay_bp,
                        collision_dot_bp,
                        ..
                    }
                    | EnemyPassiveKind::AsDoomsdayCore {
                        collision_mult_bp,
                        collision_delay_bp,
                        collision_dot_bp,
                        ..
                    } => (collision_mult_bp, collision_delay_bp, collision_dot_bp),
                    _ => (12_000, 5_000, 6_000),
                },
                _ => (12_000, 5_000, 6_000),
            };
            self.resolve_official_enemy_single_hit(
                actor,
                target,
                Element::Quantum,
                mult_bp / 2,
                0,
                Some(EnemyOnHit::Entanglement {
                    base_chance_bp: 10_000,
                    delay_bp,
                    damage_multiplier_bp: dot_bp,
                }),
            );
            if self.units[target].hp > 0 {
                self.resolve_official_enemy_single_hit(
                    actor,
                    target,
                    Element::Imaginary,
                    mult_bp - mult_bp / 2,
                    0,
                    None,
                );
            }
        }
    }

    pub(in crate::battle) fn as_starcrusher_init_wave(&mut self, boss: usize) {
        let (init_eggs, max_eggs) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsStarcrusherBoss {
                    turn_end_eggs,
                    max_eggs,
                    ..
                } => (turn_end_eggs, max_eggs),
                _ => (3, 7),
            },
            _ => (3, 7),
        };
        self.units[boss].enemy_state.as_starcrusher_eggs = init_eggs.min(max_eggs);
    }

    pub(in crate::battle) fn as_starcrusher_minion_deathrattle(
        &mut self,
        dead_enemy: usize,
        element: Element,
        death_hp_ratio_bp: u32,
        death_vuln_per_stack_bp: u32,
        death_vuln_turns: u32,
        death_vuln_max_stacks: u8,
    ) {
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
                    multiplier_bp: death_hp_ratio_bp,
                    toughness: 10,
                    origin: None,
                    scale: DamageScale::MaxHp,
                },
            );
            if self.units[mate].hp > 0 {
                self.apply_swarm_vulnerability(
                    dead_enemy,
                    mate,
                    1,
                    death_vuln_per_stack_bp,
                    death_vuln_max_stacks,
                    death_vuln_turns,
                );
                if matches!(
                    &self.plan.units[mate].kit,
                    Kit::OfficialEnemy(k)
                        if matches!(k.passive, EnemyPassiveKind::AsStarcrusherBoss { .. })
                ) {
                    let st = &mut self.units[mate].enemy_state;
                    st.as_starcrusher_eggs = st.as_starcrusher_eggs.saturating_sub(1);
                    if st.as_starcrusher_eggs == 0 && st.as_starcrusher_charged {
                        st.toughness_locked = false;
                    }
                }
            }
        }
    }

    pub(in crate::battle) fn as_cocolia_init_wave(&mut self, boss: usize) {
        // 雪国后盾: Gepard (1004026) joins the battle at wave start.
        self.summon_specific_enemy(boss, "1004026", None);
    }

    pub(in crate::battle) fn as_cocolia_freeze_dmg_bonus_bp(&self, actor: usize) -> u32 {
        let boss = if matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(k) if matches!(k.passive, EnemyPassiveKind::AsCocoliaBoss { .. })
        ) {
            Some(actor)
        } else {
            self.units[actor].enemy_state.summon_owner
        };
        let Some(boss) = boss else {
            return 0;
        };
        let per_ally = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsCocoliaBoss {
                    freeze_dmg_bonus_bp,
                    ..
                } => freeze_dmg_bonus_bp,
                _ => 0,
            },
            _ => 0,
        };
        let count = self
            .allies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && (self.is_frozen(unit)
                        || self.units[unit].debuffs.iter().any(|d| {
                            matches!(
                                d.kind,
                                DebuffKind::SkillImprisonment | DebuffKind::BreakImprisonment
                            )
                        }))
            })
            .count() as u32;
        count.saturating_mul(per_ally)
    }

    pub(in crate::battle) fn as_cocolia_summon_ice_edges(&mut self, boss: usize) {
        for (edge_id, is_first) in [("1002015", true), ("1002016", false)] {
            let already_alive = self.enemies().any(|unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, edge_id)
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            });
            if already_alive {
                continue;
            }
            self.summon_specific_enemy(boss, edge_id, None);
            if let Some(edge) = self.enemies().find(|&unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, edge_id)
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            }) {
                // 无望冽风: transfer weaknesses from Cocolia to Ice Edge.
                let sup = &mut self.units[boss]
                    .enemy_state
                    .as_cocolia_suppressed_weaknesses;
                if is_first {
                    sup[Element::Thunder.index()] = true;
                    sup[Element::Wind.index()] = true;
                } else {
                    sup[Element::Fire.index()] = true;
                    sup[Element::Quantum.index()] = true;
                }
                // 冰冷凝视: lock onto a distinct alive ally.
                let target = self
                    .allies()
                    .find(|&u| {
                        self.can_enemy_target(u) && self.units[u].as_cocolia_locked_by.is_none()
                    })
                    .or_else(|| self.allies().find(|&u| self.can_enemy_target(u)));
                if let Some(ally) = target {
                    self.units[ally].as_cocolia_locked_by = Some(edge);
                }
            }
        }
    }

    pub(in crate::battle) fn as_cocolia_clear_edge_lock(&mut self, edge: usize) {
        for ally in self.allies() {
            if self.units[ally].as_cocolia_locked_by == Some(edge) {
                self.units[ally].as_cocolia_locked_by = None;
            }
        }
    }

    pub(in crate::battle) fn as_cocolia_on_ice_edge_defeated(
        &mut self,
        killer: usize,
        edge: usize,
        is_first: bool,
    ) {
        self.as_cocolia_clear_edge_lock(edge);
        let Some(boss) = self.units[edge].enemy_state.summon_owner else {
            return;
        };
        if self.units[boss].hp == 0 {
            return;
        }
        // Return transferred weaknesses to Cocolia.
        {
            let sup = &mut self.units[boss]
                .enemy_state
                .as_cocolia_suppressed_weaknesses;
            if is_first {
                sup[Element::Thunder.index()] = false;
                sup[Element::Wind.index()] = false;
            } else {
                sup[Element::Fire.index()] = false;
                sup[Element::Quantum.index()] = false;
            }
        }
        // 无望冽风: Ice Edge death deals extra toughness damage to Cocolia.
        let toughness_dmg = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::AsCocoliaBoss {
                    ice_edge_death_toughness,
                    ..
                } => ice_edge_death_toughness,
                _ => 0,
            },
            _ => 0,
        };
        if toughness_dmg > 0
            && self.units[boss].toughness > 0
            && !self.units[boss].enemy_state.toughness_locked
        {
            let after = self.units[boss].toughness.saturating_sub(toughness_dmg);
            self.set_toughness(killer, boss, after);
            if after == 0 {
                self.resolve_weakness_break(
                    killer,
                    boss,
                    Element::Ice,
                    None,
                    self.plan.units[killer].stats,
                );
            }
        }
    }

    pub(in crate::battle) fn as_cocolia_unlock_boss_toughness(&mut self, gepard: usize) {
        let Some(boss) = self.units[gepard].enemy_state.summon_owner else {
            return;
        };
        if self.units[boss].hp > 0 {
            self.units[boss].enemy_state.toughness_locked = false;
        }
    }

    pub(in crate::battle) fn as_cocolia_on_phase2_transition(
        &mut self,
        boss: usize,
        unbroken_dr_bp: u32,
        broken_vuln_bp: u32,
    ) {
        // Dismiss Phase 1 summons (Gepard & Ice Edges), return weaknesses, clear locks.
        let summons: Vec<_> = self
            .enemies()
            .filter(|&unit| unit != boss && self.units[unit].enemy_state.summon_owner == Some(boss))
            .collect();
        for summon in summons {
            self.as_cocolia_clear_edge_lock(summon);
            self.units[summon].hp = 0;
            self.units[summon].departed = true;
            self.units[summon].enemy_state.dormant_summon = true;
            self.units[summon]
                .enemy_state
                .as_cocolia_gepard_guard_active = false;
        }
        let state = &mut self.units[boss].enemy_state;
        if state.as_cocolia_broken_vuln_active {
            state.as_cocolia_broken_vuln_active = false;
            state.incoming_vulnerability_bp = state
                .incoming_vulnerability_bp
                .saturating_sub(broken_vuln_bp);
        }
        state.damage_reduction_bp = unbroken_dr_bp;
        state.toughness_locked = false;
        state.as_cocolia_charged = false;
        state.as_cocolia_charge_dmg_bp = 0;
        state.as_cocolia_suppressed_weaknesses = [false; Element::COUNT];
        state.as_cocolia_phase2_imaginary = true;
        // 创世者的决意: +10% SPD, +20% DMG in Phase 2.
        state.speed_ratio_bonus_bp = state.speed_ratio_bonus_bp.saturating_add(1_000);
        state.enhanced_damage_bonus_bp = 2_000;
        state.ai_flag = 1;
    }

    // -------------------------------------------------------------------------
    // Batch 33: Apocalyptic Shadow Xianzhou Luofu First-Half Bosses
    //   2004014 勾魂摄魄的支配者 (AsKafka*)
    //   2024016 弗有垂暮的不老仙 (AsImmortal*)
    //   2034014 雷奔云谲的恶狼主 (AsHoolay*)
    // -------------------------------------------------------------------------

    pub(in crate::battle) fn as_boss_trigger_team_break_reward(&mut self, source: usize) {
        let allies: Vec<_> = self
            .allies()
            .filter(|&unit| self.units[unit].hp > 0)
            .collect();
        for ally in allies {
            // Dispel control states (Freeze, Entanglement, Dominated, Outrage, Suggestion).
            self.units[ally].frozen = None;
            self.units[ally].entanglement = None;
            self.units[ally].outrage_target = None;
            self.units[ally].as_kafka_suggestion = false;
            self.units[ally].debuffs.retain(|d| !d.kind.is_control());
            // Recover 50% Max HP.
            let heal = percentage_of(self.effective_max_hp(ally), 5_000).max(1);
            self.heal_unit(source, ally, heal);
            // Activate Ultimate (restore full Energy).
            let cap = self.plan.units[ally].kit.max_energy_milli();
            if cap > 0 && self.units[ally].energy_milli < cap {
                self.set_energy(source, ally, cap);
            }
            // Immediate action (100% Action Advance).
            self.advance(ally, 10_000);
        }
    }

    pub(in crate::battle) fn as_boss_apply_direct_toughness_damage(
        &mut self,
        actor: usize,
        boss: usize,
        amount: u16,
        bypass_lock: bool,
    ) {
        if self.units[boss].hp == 0 || amount == 0 {
            return;
        }
        if self.units[boss].enemy_state.toughness_locked && !bypass_lock {
            return;
        }
        let mut remaining = amount;
        while remaining > 0 && self.units[boss].hp > 0 {
            let current = self.units[boss].toughness;
            if current == 0 {
                break;
            }
            let cut = current.min(remaining);
            let after = current - cut;
            remaining -= cut;
            self.set_toughness(actor, boss, after);
            if after == 0 {
                if self.units[boss].enemy_state.toughness_layers_remaining > 1 {
                    self.units[boss].enemy_state.toughness_layers_remaining -= 1;
                    let layer_max = self.units[boss]
                        .enemy_state
                        .layer_max_toughness
                        .max(self.plan.units[boss].kit.max_toughness());
                    self.set_toughness(actor, boss, layer_max);
                } else {
                    self.on_enemy_weakness_broken(actor, boss);
                    break;
                }
            }
        }
    }

    pub(in crate::battle) fn as_boss_apply_true_hp_damage(
        &mut self,
        actor: usize,
        boss: usize,
        hp_bp: u32,
    ) {
        if self.units[boss].hp == 0 || hp_bp == 0 {
            return;
        }
        let dmg = percentage_of(self.effective_max_hp(boss), hp_bp).max(1);
        let before = self.units[boss].hp;
        let after = before.saturating_sub(dmg);
        let loss = before - after;
        self.units[boss].hp = after;
        self.enemy_hp_lost = self.enemy_hp_lost.saturating_add(loss);
        self.emit(
            EventKind::Damage {
                kind: DamageKind::Additional,
                amount: loss,
                hp_loss: loss,
                absorbed: 0,
                critical: false,
            },
            Some(actor),
            Some(boss),
        );
        if after == 0 && !self.try_boss_phase_transition(boss) {
            self.confirm_defeat(actor, boss);
        }
    }

    // ---- 2004014 勾魂摄魄的支配者 (AsKafka*) ----
}
