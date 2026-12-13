//! Official enemy defeat deathrattle handlers (part B).

use crate::Action;
use crate::DamageKind;
use crate::battle::Battle;
use crate::battle::enemy::EnemyDotScale;
use crate::battle::enemy::EnemyOnHit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::periodic::DotScale;
use crate::battle::periodic::SkillDot;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::fixture::Element;

impl Battle<'_> {
    pub(super) fn on_enemy_defeated_passive_part_8(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::DeathrattleDetonateMarked {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let marked_targets: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.can_enemy_target(unit)
                            && self.has_thunderwoe_mark_from(dead_enemy, unit)
                    })
                    .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = marked_targets.first() {
                    self.resolve_official_enemy_multi_hit(
                        dead_enemy,
                        primary,
                        &marked_targets,
                        element,
                        None,
                    );
                }
                self.clear_thunderwoe_marks_from(dead_enemy);
                true
            }
            _ => false,
        }
    }

    pub(super) fn on_enemy_defeated_passive_part_9(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::SoulGladRevelry {
                max_stacks,
                explode_caster_max_hp_ratio_bp,
                explode_toughness,
                speed_up_bp,
                speed_up_turns,
                bleed_target_max_hp_bp,
                bleed_caster_hp_cap_multiplier,
                bleed_turns,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let stacks = self.units[dead_enemy]
                    .enemy_state
                    .aux_counter
                    .min(max_stacks);
                let neighbors: Vec<_> = self
                    .adjacent_enemies(dead_enemy)
                    .filter(|&unit| self.is_targetable(unit))
                    .collect();
                for &neighbor in &neighbors {
                    if self.units[neighbor].hp == 0 {
                        continue;
                    }
                    self.strike(
                        dead_enemy,
                        neighbor,
                        DamageKind::Direct,
                        Hit {
                            element: Element::Physical,
                            multiplier_bp: explode_caster_max_hp_ratio_bp,
                            toughness: explode_toughness,
                            origin: None,
                            scale: DamageScale::MaxHp,
                        },
                    );
                }
                for neighbor in neighbors {
                    if self.units[neighbor].hp == 0 {
                        continue;
                    }
                    self.apply_speed_up(dead_enemy, neighbor, speed_up_bp, speed_up_turns);
                    if stacks > 0 {
                        self.inflict_skill_dot_stacks(
                            dead_enemy,
                            neighbor,
                            SkillDot {
                                element: Element::Physical,
                                damage: DotScale::TargetHpCasterHpCapped {
                                    hp_bp: bleed_target_max_hp_bp,
                                    caster_hp_cap_multiplier: bleed_caster_hp_cap_multiplier,
                                },
                                origin: Action::Basic,
                                turns: bleed_turns,
                                max_stacks: 5,
                            },
                            stacks,
                        );
                    }
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn on_enemy_defeated_passive_part_10(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::DeathrattleLuckyDraw {
                sp_gain,
                energy_milli,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let death_type = self.units[dead_enemy].enemy_state.aux_counter;
                self.units[dead_enemy].enemy_state.aux_counter = 0;
                match death_type {
                    1 => {
                        // 歪了！: +2 SP
                        self.restore_skill_points(dead_enemy, sp_gain);
                    }
                    2 => {
                        // 保底！: +20 Energy to all living allies
                        let allies: Vec<_> = self
                            .allies()
                            .filter(|&unit| self.units[unit].hp > 0)
                            .collect();
                        for ally in allies {
                            self.gain_energy(dead_enemy, ally, energy_milli);
                        }
                    }
                    3 => {
                        // 出货！: +2 SP and +20 Energy to all living allies
                        self.restore_skill_points(dead_enemy, sp_gain);
                        let allies: Vec<_> = self
                            .allies()
                            .filter(|&unit| self.units[unit].hp > 0)
                            .collect();
                        for ally in allies {
                            self.gain_energy(dead_enemy, ally, energy_milli);
                        }
                    }
                    _ => {}
                }
                true
            }
            EnemyPassiveKind::GoldenBloodHound { dot_ratio_bp } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let neighbors: Vec<_> = self
                    .adjacent_enemies(dead_enemy)
                    .filter(|&unit| self.is_targetable(unit))
                    .collect();
                for neighbor in neighbors {
                    self.units[neighbor].enemy_state.gold_blood_dot_ratio_bp = dot_ratio_bp;
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn on_enemy_defeated_passive_part_11(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::MagicalTroupeWeather {
                rain_bounce_count,
                rain_bounce_multiplier_bp,
                rain_bounce_sp_hit_milli,
                rain_shock_chance_bp,
                rain_shock_multiplier_bp,
                rain_shock_turns,
                sun_crit_damage_bp,
                sun_crit_damage_turns,
                ..
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                if self.units[dead_enemy].enemy_state.enhanced_state {
                    // Skill03 初吻❤天气晴: all living party units gain +25% CRIT DMG for 2 turns (Replace).
                    let party: Vec<_> = self
                        .party_units()
                        .filter(|&unit| self.units[unit].hp > 0)
                        .collect();
                    for unit in party {
                        self.apply_ally_buff_with_id(
                            unit,
                            unit,
                            crate::battle::support::AllyBuffKind::CritDamage,
                            sun_crit_damage_bp,
                            sun_crit_damage_turns,
                            Some("magical_deathrattle_sun"),
                        );
                    }
                } else {
                    // Skill02 柔雨❤好想你: 5 bounces (1 TauntOrRandomEnemy + 4 random AllEnemy),
                    // each Thunder 50% ATK, SP 10, 100% Shock (100% ATK, 2 turns).
                    let shock_on_hit = Some(EnemyOnHit::Dot {
                        element: Element::Thunder,
                        scale: EnemyDotScale::Attack(rain_shock_multiplier_bp),
                        base_chance_bp: rain_shock_chance_bp,
                        turns: rain_shock_turns,
                    });
                    for bounce in 0..rain_bounce_count {
                        let target = if bounce == 0 {
                            self.select_official_enemy_target(dead_enemy)
                        } else {
                            let candidates: Vec<_> = self
                                .party_units()
                                .filter(|&unit| self.can_enemy_target(unit))
                                .collect();
                            if candidates.is_empty() {
                                None
                            } else {
                                let idx = self.rng.below(candidates.len() as u64) as usize;
                                Some(candidates[idx])
                            }
                        };
                        let Some(target) = target else {
                            break;
                        };
                        self.resolve_official_enemy_single_hit(
                            dead_enemy,
                            target,
                            Element::Thunder,
                            rain_bounce_multiplier_bp,
                            rain_bounce_sp_hit_milli,
                            shock_on_hit,
                        );
                    }
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn on_enemy_defeated_passive_part_12(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::LimaoReporterPhoto {
                rank_s_ratio_bp,
                rank_a_ratio_bp,
                rank_s_punchline,
                rank_a_punchline,
                rank_b_punchline,
                rank_s_elation_bp,
                rank_a_elation_bp,
                rank_b_elation_bp,
                elation_turns,
            } => {
                self.units[dead_enemy].enemy_state.deathrattle_triggered = true;
                let total_damage =
                    u64::from(self.units[dead_enemy].enemy_state.limao_attack_damage);
                let max_hp = u64::from(self.effective_max_hp(dead_enemy).max(1));
                let (punchline, elation_bp) = if total_damage.saturating_mul(10_000)
                    >= max_hp.saturating_mul(u64::from(rank_s_ratio_bp))
                {
                    (rank_s_punchline, rank_s_elation_bp)
                } else if total_damage.saturating_mul(10_000)
                    >= max_hp.saturating_mul(u64::from(rank_a_ratio_bp))
                {
                    (rank_a_punchline, rank_a_elation_bp)
                } else {
                    (rank_b_punchline, rank_b_elation_bp)
                };
                if punchline > 0 {
                    self.add_punchline(dead_enemy, punchline);
                }
                let killer = self.units[dead_enemy]
                    .enemy_state
                    .limao_killer
                    .filter(|&unit| self.allies().contains(&unit) && self.units[unit].hp > 0)
                    .or_else(|| {
                        let living: Vec<_> = self
                            .allies()
                            .filter(|&unit| self.units[unit].hp > 0)
                            .collect();
                        if living.is_empty() {
                            None
                        } else {
                            let idx = self.rng.below(living.len() as u64) as usize;
                            Some(living[idx])
                        }
                    });
                if let Some(killer) = killer
                    && elation_bp > 0
                {
                    self.apply_ally_buff_with_id(
                        dead_enemy,
                        killer,
                        crate::battle::support::AllyBuffKind::Elation,
                        elation_bp,
                        elation_turns,
                        Some("limao_elation_up"),
                    );
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn on_enemy_defeated_passive_part_13(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = (dead_enemy, killer);
        match passive {
            EnemyPassiveKind::XpEliteSplit {
                lv1_hp_ratio_bp,
                lv1_stance_ratio_bp,
                lv1_delays_bp,
                lv2_hp_ratio_bp,
                lv2_stance_ratio_bp,
                lv2_delays_bp,
                punchline_gain,
                stage,
            } => {
                if stage == 1 {
                    self.spawn_xp_elite_split_clones(
                        dead_enemy,
                        "5023011",
                        lv1_hp_ratio_bp,
                        lv1_stance_ratio_bp,
                        lv1_delays_bp,
                        punchline_gain,
                    );
                } else if stage == 2 {
                    self.spawn_xp_elite_split_clones(
                        dead_enemy,
                        "5023012",
                        lv2_hp_ratio_bp,
                        lv2_stance_ratio_bp,
                        lv2_delays_bp,
                        punchline_gain,
                    );
                }
                true
            }
            _ => false,
        }
    }
}
