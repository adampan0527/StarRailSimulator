//! Sparkle Con PK sub-battlefield helpers.

use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::SummonTurn;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EnemyDebuffKind;
use crate::battle::enemy::EnemyOnHit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;
use crate::fixture::Element;
use crate::fixture::GAUGE_FULL;

impl Battle<'_> {
    pub(in crate::battle) fn sparkle_con_open_pk(&mut self, boss: usize, main_dr_bp: u32) {
        if self.units[boss].enemy_state.sparkle_con_pk_active {
            return;
        }
        let duelist = self.select_official_enemy_target(boss);
        {
            let state = &mut self.units[boss].enemy_state;
            state.sparkle_con_pk_active = true;
            state.sparkle_con_pk_opened_in_phase = true;
            state.sparkle_con_duelist = duelist;
            state.sparkle_con_ally_popularity = 0;
            state.sparkle_con_enemy_popularity_drop = 0;
            state.sparkle_con_retained_dr_bp = 0;
            state.damage_reduction_bp = main_dr_bp;
            state.control_immune = true;
        }
        self.emit(
            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
            Some(boss),
            Some(boss),
        );
        // Summon main-stage output nodes (5012070, 5012080) and sub-battlefield assistant (5014011).
        self.summon_specific_enemy(boss, "5012070", None);
        self.summon_specific_enemy(boss, "5012080", None);
        self.summon_specific_enemy(boss, "5014011", None);
        // Add 连麦PK倒计时 to action bar (speed 70).
        self.enemy_sparkle_con_countdown = Some(SummonTurn {
            name: "sparkle_con_pk",
            speed_micros: 70_000_000,
            gauge_quanta: GAUGE_FULL,
            can_advance: false,
            advanced_to_front: false,
        });
    }

    pub(in crate::battle) fn sparkle_con_push_stream(
        &mut self,
        boss: usize,
        advance_bp: u16,
        dmg_boost_bp: u32,
        turns: u32,
    ) {
        let assistants: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && self.is_official_enemy_id(unit, "5014011")
            })
            .collect();
        for unit in assistants {
            self.advance(unit, advance_bp);
            let expires = self.units[unit].normal_turns.saturating_add(turns);
            self.units[unit]
                .enemy_state
                .add_temp_damage_stack(dmg_boost_bp, 4, expires);
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(boss),
                Some(unit),
            );
        }
    }

    pub(in crate::battle) fn sparkle_con_output_node_act(
        &mut self,
        node: usize,
        is_ally_node: bool,
    ) {
        let Some(boss) = self.units[node].enemy_state.summon_owner else {
            return;
        };
        if self.units[boss].hp == 0 || !self.units[boss].enemy_state.sparkle_con_pk_active {
            return;
        }
        if is_ally_node {
            let pop = std::mem::take(&mut self.units[boss].enemy_state.sparkle_con_ally_popularity);
            if pop > 0
                && let Some(duelist) = self.units[boss].enemy_state.sparkle_con_duelist
                && self.units[duelist].hp > 0
            {
                self.units[duelist].sparkle_con_reward_stacks = self.units[duelist]
                    .sparkle_con_reward_stacks
                    .saturating_add(pop)
                    .min(8);
            }
        } else {
            let drop = std::mem::take(
                &mut self.units[boss]
                    .enemy_state
                    .sparkle_con_enemy_popularity_drop,
            );
            if drop > 0 {
                let vuln_bp = u32::from(drop).saturating_mul(1_000);
                let assistants: Vec<usize> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(boss)
                            && self.is_official_enemy_id(unit, "5014011")
                    })
                    .collect();
                for unit in assistants {
                    self.apply_debuff(node, unit, DebuffKind::Vulnerability, vuln_bp, 2);
                }
            }
        }
    }

    pub(in crate::battle) fn sparkle_con_on_enemy_hit_by_ally(&mut self, target: usize) {
        if self.units[target].hp == 0 {
            return;
        }
        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => return,
        };
        match passive {
            EnemyPassiveKind::SparkleConOutputNode { is_ally_node } => {
                let Some(boss) = self.units[target].enemy_state.summon_owner else {
                    return;
                };
                if self.units[boss].hp == 0 || !self.units[boss].enemy_state.sparkle_con_pk_active {
                    return;
                }
                let (max_pop, adv_bp) = match &self.plan.units[boss].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::SparkleConBoss {
                            max_popularity,
                            popularity_advance_bp,
                            ..
                        } => (max_popularity, popularity_advance_bp),
                        _ => return,
                    },
                    _ => return,
                };
                if is_ally_node {
                    let cur = self.units[boss].enemy_state.sparkle_con_ally_popularity;
                    self.units[boss].enemy_state.sparkle_con_ally_popularity =
                        cur.saturating_add(1).min(max_pop);
                } else {
                    let cur = self.units[boss]
                        .enemy_state
                        .sparkle_con_enemy_popularity_drop;
                    self.units[boss]
                        .enemy_state
                        .sparkle_con_enemy_popularity_drop = cur.saturating_add(1).min(max_pop);
                }
                self.advance(target, adv_bp);
            }
            EnemyPassiveKind::SparkleConBoss {
                hp_advance_threshold_bp,
                ..
            } if !self.units[target]
                .enemy_state
                .sparkle_con_pk_opened_in_phase =>
            {
                let max_hp = self.effective_max_hp(target).max(1);
                let threshold_hp = percentage_of(max_hp, hp_advance_threshold_bp);
                if self.units[target].hp <= threshold_hp {
                    self.units[target]
                        .enemy_state
                        .sparkle_con_pk_opened_in_phase = true;
                    self.advance(target, 10_000);
                }
            }
            _ => {}
        }
    }

    pub(in crate::battle) fn resolve_sparkle_con_countdown_turn(&mut self) {
        self.enemy_sparkle_con_countdown = None;
        let boss = self.enemies().find(|&unit| {
            self.units[unit].hp > 0 && self.units[unit].enemy_state.sparkle_con_pk_active
        });
        if let Some(boss) = boss {
            self.sparkle_con_finish_pk(boss, false);
        }
    }

    pub(in crate::battle) fn sparkle_con_on_ally_defeated(&mut self, dead_ally: usize) {
        let boss = self.enemies().find(|&unit| {
            self.units[unit].hp > 0
                && self.units[unit].enemy_state.sparkle_con_pk_active
                && self.units[unit].enemy_state.sparkle_con_duelist == Some(dead_ally)
        });
        if let Some(boss) = boss {
            self.sparkle_con_finish_pk(boss, false);
        }
    }

    pub(in crate::battle) fn sparkle_con_on_enemy_defeated(&mut self, dead_enemy: usize) {
        if self.is_official_enemy_id(dead_enemy, "5014010") {
            self.sparkle_con_dismiss_pk(dead_enemy);
            return;
        }
        if self.is_official_enemy_id(dead_enemy, "5014011")
            && let Some(boss) = self.units[dead_enemy].enemy_state.summon_owner
            && self.units[boss].hp > 0
            && self.units[boss].enemy_state.sparkle_con_pk_active
        {
            let any_assistant_alive = self.enemies().any(|unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && self.is_official_enemy_id(unit, "5014011")
            });
            if !any_assistant_alive {
                self.sparkle_con_finish_pk(boss, true);
            }
        }
    }

    pub(in crate::battle) fn sparkle_con_dismiss_pk(&mut self, boss: usize) {
        self.enemy_sparkle_con_countdown = None;
        let state = &mut self.units[boss].enemy_state;
        state.sparkle_con_pk_active = false;
        state.sparkle_con_duelist = None;
        state.sparkle_con_ally_popularity = 0;
        state.sparkle_con_enemy_popularity_drop = 0;
        state.control_immune = false;
        for ally in self.party_units() {
            self.units[ally].sparkle_con_reward_stacks = 0;
        }
        let pk_summons: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                unit != boss
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && (self.is_official_enemy_id(unit, "5012070")
                        || self.is_official_enemy_id(unit, "5012080")
                        || self.is_official_enemy_id(unit, "5014011"))
            })
            .collect();
        for unit in pk_summons {
            self.units[unit].hp = 0;
            self.units[unit].enemy_state.dormant_summon = true;
            self.units[unit].enemy_state.summon_owner = None;
        }
    }

    pub(in crate::battle) fn sparkle_con_finish_pk(&mut self, boss: usize, victory: bool) {
        if !self.units[boss].enemy_state.sparkle_con_pk_active {
            return;
        }
        let (
            main_dr_bp,
            pk_win_vuln_bp,
            pk_win_delay_bp,
            pk_win_sp,
            pk_win_aha_punchline,
            pk_p1_fail_mult_bp,
            pk_p1_fail_entangle_delay_bp,
            pk_p2_fail_base_mult_bp,
            pk_p2_fail_bonus_mult_bp,
        ) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::SparkleConBoss {
                    main_dr_bp,
                    pk_win_vuln_bp,
                    pk_win_delay_bp,
                    pk_win_sp,
                    pk_win_aha_punchline,
                    pk_p1_fail_mult_bp,
                    pk_p1_fail_entangle_delay_bp,
                    pk_p2_fail_base_mult_bp,
                    pk_p2_fail_bonus_mult_bp,
                    ..
                } => (
                    main_dr_bp,
                    pk_win_vuln_bp,
                    pk_win_delay_bp,
                    pk_win_sp,
                    pk_win_aha_punchline,
                    pk_p1_fail_mult_bp,
                    pk_p1_fail_entangle_delay_bp,
                    pk_p2_fail_base_mult_bp,
                    pk_p2_fail_bonus_mult_bp,
                ),
                _ => return,
            },
            _ => return,
        };
        let phase = self.units[boss].enemy_state.boss_phase;
        let duelist = self.units[boss].enemy_state.sparkle_con_duelist;
        let remaining_hp_ratio_bp = self.sparkle_con_assistant_hp_ratio_bp(boss);

        self.sparkle_con_dismiss_pk(boss);
        self.units[boss].enemy_state.ai_flag = 0;

        if victory {
            let state = &mut self.units[boss].enemy_state;
            state.damage_reduction_bp = 0;
            state.sparkle_con_retained_dr_bp = 0;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(boss),
                Some(boss),
            );
            let living_enemies: Vec<usize> = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .collect();
            for enemy in living_enemies {
                self.apply_debuff(boss, enemy, DebuffKind::Vulnerability, pk_win_vuln_bp, 2);
                self.delay_action(boss, enemy, pk_win_delay_bp);
            }
            if let Some(ally) = self.allies().find(|&u| self.units[u].hp > 0) {
                self.restore_skill_points(ally, pk_win_sp.min(u32::from(u8::MAX)) as u8);
                if self.aha.is_some() {
                    self.queue_aha_extra_turn(ally, pk_win_aha_punchline);
                }
            }
        } else {
            let retained_dr = percentage_of(main_dr_bp, remaining_hp_ratio_bp);
            self.units[boss].enemy_state.sparkle_con_retained_dr_bp = retained_dr;
            self.units[boss].enemy_state.damage_reduction_bp = retained_dr;
            self.sparkle_con_apply_pk_failure(
                boss,
                phase,
                duelist,
                remaining_hp_ratio_bp,
                pk_p1_fail_mult_bp,
                pk_p1_fail_entangle_delay_bp,
                pk_p2_fail_base_mult_bp,
                pk_p2_fail_bonus_mult_bp,
            );
        }
    }

    fn sparkle_con_assistant_hp_ratio_bp(&self, boss: usize) -> u32 {
        self.enemies()
            .find(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
                    && self.is_official_enemy_id(unit, "5014011")
            })
            .map_or(0_u32, |unit| {
                let max_hp = self.effective_max_hp(unit).max(1);
                ((u64::from(self.units[unit].hp) * 10_000) / u64::from(max_hp)).min(10_000) as u32
            })
    }

    #[allow(clippy::too_many_arguments)]
    fn sparkle_con_apply_pk_failure(
        &mut self,
        boss: usize,
        phase: u8,
        duelist: Option<usize>,
        remaining_hp_ratio_bp: u32,
        pk_p1_fail_mult_bp: u32,
        pk_p1_fail_entangle_delay_bp: u16,
        pk_p2_fail_base_mult_bp: u32,
        pk_p2_fail_bonus_mult_bp: u32,
    ) {
        if phase <= 1 {
            // Phase 1 PK failure: 开始控评！ heavy single Quantum DMG + Entanglement to duelist.
            let target = duelist
                .filter(|&u| self.units[u].hp > 0 && self.can_enemy_target(u))
                .or_else(|| self.select_official_enemy_target(boss));
            if let Some(target) = target {
                self.resolve_official_enemy_multi_hit(
                    boss,
                    target,
                    &[(target, pk_p1_fail_mult_bp, 10_000)],
                    Element::Quantum,
                    Some(EnemyOnHit::Entanglement {
                        base_chance_bp: 10_000,
                        delay_bp: pk_p1_fail_entangle_delay_bp,
                        damage_multiplier_bp: 10_000,
                    }),
                );
            }
        } else {
            // Phase 2 PK failure: 弹幕满载！ AoE Quantum DMG scaling with assistant remaining HP + penalty.
            let mult_bp = pk_p2_fail_base_mult_bp.saturating_add(percentage_of(
                pk_p2_fail_bonus_mult_bp,
                remaining_hp_ratio_bp,
            ));
            let penalty_chance_bp =
                5_000_u32.saturating_add(percentage_of(5_000, remaining_hp_ratio_bp));
            let targets: Vec<_> = self
                .party_units()
                .filter(|&unit| self.can_enemy_target(unit))
                .map(|unit| (unit, mult_bp, 10_000))
                .collect();
            if let Some(&(primary, _, _)) = targets.first() {
                self.resolve_official_enemy_multi_hit(
                    boss,
                    primary,
                    &targets,
                    Element::Quantum,
                    Some(EnemyOnHit::Debuff {
                        kind: EnemyDebuffKind::DefenseDown,
                        base_chance_bp: penalty_chance_bp,
                        magnitude_bp: 2_000,
                        turns: 2,
                    }),
                );
            }
        }
    }
}
