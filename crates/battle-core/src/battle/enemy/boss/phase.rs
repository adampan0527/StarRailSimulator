//! Boss phase transitions and weakness-lock/capture helpers.

use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::SummonTurn;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::enemy::{EliteAiKind, EnemyActionSelector};
use crate::battle::support::percentage_of;
use crate::fixture::Element;
use crate::fixture::GAUGE_FULL;

impl Battle<'_> {
    pub(in crate::battle) fn try_boss_phase_transition(&mut self, target: usize) -> bool {
        let (max_phases, max_toughness, actions_per_turn) = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => (
                kit.max_boss_phases(),
                kit.max_toughness,
                kit.actions_per_turn,
            ),
            _ => return false,
        };
        if self.units[target].enemy_state.boss_phase >= max_phases {
            return false;
        }
        let new_phase = self.units[target].enemy_state.boss_phase.saturating_add(1);
        let state = &mut self.units[target];
        state.enemy_state.boss_phase = new_phase;
        state.enemy_state.ai_flag = 1;
        state.enemy_state.enhanced_state = false;
        state.enemy_state.toughness_locked = false;
        state.enemy_state.extra_action_enabled = actions_per_turn > 1;
        state.enemy_state.revived_in_current_hit = true;
        // Official HSR boss phase transition cleanses debuffs, DoTs, and control states.
        state.statuses.fill(None);
        state.debuffs.clear();
        state.skill_dots.clear();
        state.break_dots.clear();
        state.shocks.clear();
        state.frozen = None;
        state.entanglement = None;
        self.set_toughness(target, target, max_toughness);
        let full_hp = self.effective_max_hp(target).max(1);
        self.restore_hp_unmodified(target, target, full_hp);
        self.on_boss_phase_changed(target, new_phase);
        true
    }

    pub(in crate::battle) fn refresh_bronya_weakness_lock(&mut self) {
        let bronyas: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit)
                            if kit.passive == EnemyPassiveKind::BronyaWeaknessLock
                    )
            })
            .collect();
        for bronya in bronyas {
            let has_teammate = self
                .enemies()
                .any(|unit| unit != bronya && self.units[unit].hp > 0);
            let was_locked = self.units[bronya].enemy_state.toughness_locked;
            self.units[bronya].enemy_state.toughness_locked = has_teammate;
            if was_locked && !has_teammate {
                // MMonster_W1_Bronya_00_WeakPointProtected OnDestroy: Bronya_AICounter_Act2 = 1.
                self.units[bronya].enemy_state.ai_flag = 1;
            }
        }
    }

    pub(in crate::battle) fn release_svarog_capture(
        &mut self,
        arm: usize,
        reset_can_capture: bool,
    ) {
        if let Some(victim) = self.units[arm].enemy_state.svarog_captured_ally.take() {
            if self.units[victim].hp > 0 {
                self.units[victim].departed = false;
            }
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(arm),
                Some(arm),
            );
        }
        if reset_can_capture {
            self.units[arm].enemy_state.aux_flag = true;
        }
    }

    pub(in crate::battle) fn on_boss_phase_changed(&mut self, target: usize, new_phase: u8) {
        if self.dispatch_boss_phase_changed(target, new_phase) {
            return;
        }
        let elite_kind = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.selector {
                EnemyActionSelector::Elite(kind) => Some(kind),
                _ => None,
            },
            _ => None,
        };
        match elite_kind {
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Boss(
                crate::battle::enemy::jarilo::bosses::Ai::Cocolia,
            ))) => {
                self.units[target].enemy_state.enhanced_damage_bonus_bp = 0;
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Boss(
                crate::battle::enemy::jarilo::bosses::Ai::Gepard,
            ))) => {
                self.units[target].enemy_state.aux_counter = 1;
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Boss(
                crate::battle::enemy::jarilo::bosses::Ai::Bronya,
            ))) => {
                self.units[target].enemy_state.ai_flag = 2;
                self.refresh_bronya_weakness_lock();
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Boss(
                crate::battle::enemy::jarilo::bosses::Ai::Svarog,
            ))) => {
                self.units[target].enemy_state.svarog_arm_summon_cd = 0;
            }
            Some(EliteAiKind::Erxiang(crate::battle::enemy::erxiang::Ai::BossesA(
                crate::battle::enemy::erxiang::bosses_a::Ai::MurataPainter,
            ))) => {
                self.units[target].enemy_state.ai_flag = 1;
            }
            Some(EliteAiKind::Erxiang(crate::battle::enemy::erxiang::Ai::BossesB(
                crate::battle::enemy::erxiang::bosses_b::Ai::EvilLotus,
            ))) => {
                self.units[target].enemy_state.ai_flag = 1;
                self.units[target].enemy_state.toughness_locked = false;
                if new_phase >= 2 {
                    self.summon_specific_enemy(target, "5022010", None);
                    self.summon_specific_enemy(target, "5022010", None);
                }
            }
            _ => {}
        }

        let passive = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => return,
        };
        if self.on_boss_phase_changed_part_1(target, new_phase, passive) {
            return;
        }
        if self.on_boss_phase_changed_part_2(target, new_phase, passive) {
            return;
        }
        if self.on_boss_phase_changed_part_3(target, new_phase, passive) {
            return;
        }
        if self.on_boss_phase_changed_part_4(target, new_phase, passive) {
            return;
        }
        if self.on_boss_phase_changed_part_5(target, new_phase, passive) {
            return;
        }
        if self.on_boss_phase_changed_part_6(target, new_phase, passive) {
            return;
        }
        let _ = self.on_boss_phase_changed_part_7(target, new_phase, passive);
    }

    fn on_boss_phase_changed_part_1(
        &mut self,
        target: usize,
        new_phase: u8,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = new_phase;
        match passive {
            EnemyPassiveKind::KafkaPursuit {
                max_triggers_per_turn,
                ..
            } => {
                self.units[target].enemy_state.kafka_pursuit_charges = max_triggers_per_turn;
                true
            }
            EnemyPassiveKind::YanqingSwordFormation { .. } => {
                let state = &mut self.units[target].enemy_state;
                state.yanqing_sword_formation_active = false;
                state.speed_bonus_micros = 0;
                let swords: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(target)
                            && matches!(
                                &self.plan.units[unit].kit,
                                Kit::OfficialEnemy(other)
                                    if other.passive == EnemyPassiveKind::YanqingFlyingSword
                            )
                    })
                    .collect();
                for sword in swords {
                    self.units[sword].enemy_state.summon_owner = None;
                    self.confirm_defeat(target, sword);
                }
                true
            }
            EnemyPassiveKind::Xuanlu => {
                let state = &mut self.units[target].enemy_state;
                state.xuanlu_turn_flag = 1;
                state.xuanlu_can_use_ultra = false;
                state.temp_defense_bonus_bp = 0;
                state.temp_defense_expires_after_turn = 0;
                true
            }
            EnemyPassiveKind::HoolayWarhead {
                phase2_speed_bp,
                wolf_delay_bp,
                ..
            } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                state.hoolay_summon_cd = 0;
                if state.moon_rage {
                    state.speed_ratio_bonus_bp = phase2_speed_bp;
                    state.ai_flag = 5;
                }
                let living_enemies = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                if living_enemies < 5 {
                    self.summon_hoolay_wolves(target, wolf_delay_bp);
                }
                true
            }
            EnemyPassiveKind::AsDoomsdayCore { .. } => {
                self.as_doomsday_revive_parts(target);
                true
            }
            EnemyPassiveKind::AsStarcrusherBoss {
                phase2_max_hp_ratio_bp,
                stance_layers,
                unbroken_dr_bp,
                broken_vuln_bp,
                ..
            } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                if state.as_starcrusher_broken_vuln_active {
                    state.as_starcrusher_broken_vuln_active = false;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_sub(broken_vuln_bp);
                }
                state.damage_reduction_bp = unbroken_dr_bp;
                state.toughness_layers_remaining = stance_layers;
                state.as_starcrusher_charged = false;
                state.toughness_locked = false;
                state.ai_flag = 1;
                state.aux_counter = 0;
                state.max_hp_scale_bp = phase2_max_hp_ratio_bp;
                let scaled_full_hp = self.effective_max_hp(target).max(1);
                self.units[target].hp = scaled_full_hp;
                true
            }
            _ => false,
        }
    }

    fn on_boss_phase_changed_part_2(
        &mut self,
        target: usize,
        new_phase: u8,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = new_phase;
        match passive {
            EnemyPassiveKind::AsCocoliaBoss {
                unbroken_dr_bp,
                broken_vuln_bp,
                ..
            } if new_phase >= 2 => {
                self.as_cocolia_on_phase2_transition(target, unbroken_dr_bp, broken_vuln_bp);
                true
            }
            EnemyPassiveKind::StarcrusherCarapace {
                phase2_max_hp_ratio_bp,
                ..
            } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                state.damage_reduction_bp = 0;
                state.aux_flag = false;
                state.aux_counter = 0;
                state.max_hp_scale_bp = phase2_max_hp_ratio_bp;
                let scaled_full_hp = self.effective_max_hp(target).max(1);
                self.units[target].hp = scaled_full_hp;
                true
            }
            EnemyPassiveKind::SundayChoir {
                p12_layers,
                p3_layers,
                p3_hp_ratio_bp,
                p3_stance_ratio_bp,
                ..
            } => {
                self.units[target].shields.clear();
                self.units[target].enemy_state.damage_reduction_bp = 0;
                self.units[target].enemy_state.enhanced_damage_bonus_bp = 0;
                self.units[target].enemy_state.toughness_locked = false;
                if new_phase == 2 {
                    self.units[target].enemy_state.toughness_layers_remaining = p12_layers;
                } else if new_phase >= 3 {
                    // Phase 3 (造物的工): dismiss 3022010 echoes, 50% Max HP, 9-layer 60% toughness, all 7 weaknesses, 太初有力.
                    let echoes: Vec<_> = self
                        .enemies()
                        .filter(|&unit| {
                            self.units[unit].hp > 0
                                && self.is_official_enemy_id(unit, "3022010")
                                && self.units[unit].enemy_state.summon_owner == Some(target)
                        })
                        .collect();
                    for echo in echoes {
                        self.units[echo].enemy_state.summon_owner = None;
                        self.units[echo].hp = 0;
                        self.units[echo].departed = true;
                        self.units[echo].enemy_state.dormant_summon = true;
                    }
                    let base_toughness = self.plan.units[target].kit.max_toughness();
                    let p3_layer_toughness =
                        u16::try_from(percentage_of(u32::from(base_toughness), p3_stance_ratio_bp))
                            .unwrap_or(base_toughness)
                            .max(1);
                    {
                        let state = &mut self.units[target].enemy_state;
                        state.max_hp_scale_bp = p3_hp_ratio_bp;
                        state.layer_max_toughness = p3_layer_toughness;
                        state.toughness_layers_remaining = p3_layers;
                        state.dynamic_weaknesses = [true; Element::COUNT];
                        state.extra_action_enabled = false;
                        state.sunday_time_pause_active = true;
                        state.sunday_time_pause_counter = 7;
                    }
                    let scaled_full_hp = self.effective_max_hp(target).max(1);
                    self.units[target].hp = scaled_full_hp;
                    self.set_toughness(target, target, p3_layer_toughness);
                }
                true
            }
            _ => false,
        }
    }

    fn on_boss_phase_changed_part_3(
        &mut self,
        target: usize,
        new_phase: u8,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = new_phase;
        match passive {
            EnemyPassiveKind::JudgeOfOblivionPassive {
                stance_layers,
                unbroken_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                let base_toughness = self.plan.units[target].kit.max_toughness();
                let state = &mut self.units[target].enemy_state;
                state.toughness_layers_remaining = stance_layers;
                state.layer_max_toughness = base_toughness;
                state.damage_reduction_bp = unbroken_dr_bp;
                if state.judge_of_oblivion_broken_vuln_active {
                    state.judge_of_oblivion_broken_vuln_active = false;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_sub(broken_vuln_bp);
                }
                state.judge_of_oblivion_charge01_turns = 0;
                state.judge_of_oblivion_charge01_target = None;
                state.judge_of_oblivion_attack_flag = 0;
                state.judge_of_oblivion_next_attack_flag = 1;
                state.judge_of_oblivion_charge02_active = false;
                state.judge_of_oblivion_charge02_target = None;
                state.speed_ratio_bonus_bp = 0;
                true
            }
            EnemyPassiveKind::SparkleConBoss { .. } => {
                if self.units[target].enemy_state.sparkle_con_pk_active {
                    self.sparkle_con_dismiss_pk(target);
                }
                let state = &mut self.units[target].enemy_state;
                state.sparkle_con_pk_opened_in_phase = false;
                state.sparkle_con_retained_dr_bp = 0;
                state.damage_reduction_bp = 0;
                state.control_immune = false;
                state.ai_flag = 1;
                true
            }
            EnemyPassiveKind::PomPomKingBoss { .. } => {
                let state = &mut self.units[target].enemy_state;
                state.pom_pom_king_steam_active = false;
                state.pom_pom_king_antibacterial_stacks = 0;
                state.pom_pom_king_charged = false;
                state.enhanced_state = false;
                state.enhanced_damage_bonus_bp = 0;
                state.damage_reduction_bp = 0;
                state.toughness_locked = false;
                state.ai_flag = 1;
                true
            }
            EnemyPassiveKind::ApoliFallenBlood {
                phase2_mitosis_speed,
                ..
            } => {
                let state = &mut self.units[target].enemy_state;
                state.apoli_barrier_hp = 0;
                state.apoli_barrier_max = 0;
                state.apoli_gluttonous_eyes = 0;
                state.apoli_instability_charges = 0;
                state.damage_reduction_bp = 0;
                state.speed_ratio_bonus_bp = 0;
                state.toughness_locked = false;
                state.extra_action_enabled = true;
                self.enemy_apoli_instability_countdown = None;
                self.enemy_apoli_mitosis_countdown = Some(SummonTurn {
                    name: "apoli_mitosis",
                    speed_micros: u64::from(phase2_mitosis_speed) * 1_000_000,
                    gauge_quanta: GAUGE_FULL,
                    can_advance: false,
                    advanced_to_front: false,
                });
                true
            }
            _ => false,
        }
    }

    fn on_boss_phase_changed_part_4(
        &mut self,
        target: usize,
        new_phase: u8,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = new_phase;
        match passive {
            EnemyPassiveKind::GuijiAsatPramad { .. } => {
                self.units[target].enemy_state.guiji_charged = false;
                if new_phase >= 2 && self.enemy_guiji_showtime_countdown.is_none() {
                    self.enemy_guiji_showtime_countdown = Some(SummonTurn {
                        name: "guiji_showtime",
                        speed_micros: 100 * 1_000_000,
                        gauge_quanta: GAUGE_FULL,
                        can_advance: false,
                        advanced_to_front: false,
                    });
                }
                true
            }
            EnemyPassiveKind::AsKafkaDominator { .. } => {
                self.as_kafka_on_phase_changed(target, new_phase);
                true
            }
            EnemyPassiveKind::AsImmortalDeer { .. } => {
                self.as_immortal_on_phase_changed(target, new_phase);
                true
            }
            EnemyPassiveKind::AsHoolayAlpha { .. } => {
                self.as_hoolay_on_phase_changed(target, new_phase);
                true
            }
            EnemyPassiveKind::AsFeixiaoShadowGeneral {
                unbroken_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                {
                    let state = &mut self.units[target].enemy_state;
                    state.ai_flag = 1;
                    state.as_feixiao_skill09_prepare = true;
                    state.as_feixiao_charging = false;
                    state.extra_action_enabled = false;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_feixiao_broken_vuln_active {
                        state.as_feixiao_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                    }
                }
                let parts: Vec<_> = self
                    .enemies()
                    .filter(|&u| {
                        u != target
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.summon_owner == Some(target)
                    })
                    .collect();
                for part in parts {
                    self.units[part].enemy_state.as_feixiao_part_resonant = false;
                    let max_t = self.plan.units[part].kit.max_toughness();
                    self.set_toughness(target, part, max_t);
                }
                true
            }
            _ => false,
        }
    }

    fn on_boss_phase_changed_part_5(
        &mut self,
        target: usize,
        new_phase: u8,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = new_phase;
        match passive {
            EnemyPassiveKind::AsInstigatorPhantylia {
                unbroken_dr_bp,
                broken_vuln_bp,
                ..
            } => {
                // Dismiss Phase 1 lotuses on Phase 2 transition.
                let lotuses: Vec<_> = self
                    .enemies()
                    .filter(|&u| {
                        u != target
                            && self.units[u].hp > 0
                            && self.units[u].enemy_state.summon_owner == Some(target)
                    })
                    .collect();
                for lotus in lotuses {
                    self.units[lotus].enemy_state.summon_owner = None;
                    self.units[lotus].hp = 0;
                    self.units[lotus].departed = true;
                    self.units[lotus].enemy_state.dormant_summon = true;
                }
                let state = &mut self.units[target].enemy_state;
                state.ai_flag = 0;
                state.as_instigator_summon_times = 0;
                state.as_instigator_lotus_charge = false;
                state.as_instigator_lotus_dr_bp = 0;
                state.multi_locked_targets.clear();
                state.toughness_locked = false;
                state.damage_reduction_bp = unbroken_dr_bp;
                if state.as_instigator_broken_vuln_active {
                    state.as_instigator_broken_vuln_active = false;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_sub(broken_vuln_bp);
                }
                true
            }
            EnemyPassiveKind::ArgentiBoss => {
                let statues: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        unit != target
                            && self.units[unit].hp > 0
                            && matches!(
                                &self.plan.units[unit].kit,
                                Kit::OfficialEnemy(other)
                                    if matches!(
                                        other.enemy_id.as_str(),
                                        "3021020" | "3021030" | "3021040"
                                    )
                            )
                    })
                    .collect();
                for statue in statues {
                    self.units[statue].enemy_state.deathrattle_triggered = true;
                    self.confirm_defeat(target, statue);
                }
                true
            }
            EnemyPassiveKind::AntiCreatorCore {
                phase2_hp_ratio_bp,
                phase3_hp_ratio_bp,
                ..
            } => {
                let hp_ratio = if new_phase == 2 {
                    phase2_hp_ratio_bp
                } else {
                    phase3_hp_ratio_bp
                };
                {
                    let state = &mut self.units[target].enemy_state;
                    state.max_hp_scale_bp = hp_ratio;
                    state.anti_creator_part00_charge = false;
                    state.anti_creator_part01_charge = false;
                    state.anti_creator_skill07_charging = false;
                    state.anti_creator_part_locked_targets.clear();
                }
                let scaled_full_hp = self.effective_max_hp(target).max(1);
                self.units[target].hp = scaled_full_hp;
                self.anti_creator_on_phase_transition(target, new_phase);
                true
            }
            _ => false,
        }
    }

    fn on_boss_phase_changed_part_6(
        &mut self,
        target: usize,
        new_phase: u8,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = new_phase;
        match passive {
            EnemyPassiveKind::AventurineBoss { .. } => {
                self.cleanup_aventurine_gamble_artifacts(target);
                true
            }
            EnemyPassiveKind::DeathMemeBoss { .. } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                state.death_sunset_active = false;
                state.death_sunset_stacks = 0;
                state.death_nightfall_active = false;
                state.death_nightfall_locked = [None, None];
                state.death_used_eulogy_in_cycle = false;
                state.death_end_turn_after_action = false;
                state.temp_damage_stacks = 0;
                state.temp_damage_per_stack_bp = 0;
                state.temp_damage_expires_after_turn = 0;
                true
            }
            EnemyPassiveKind::AquilaBoss { .. } => {
                if new_phase == 2 {
                    let state = &mut self.units[target].enemy_state;
                    state.aquila_temperature = 0;
                    state.aquila_helium_flash = 0;
                    state.aquila_thunder_dark = 20;
                    state.aquila_thunder_light = 0;
                    state.aquila_ionized = false;
                    self.aquila_repair_part(target, false);
                    self.aquila_repair_part(target, true);
                } else if new_phase >= 3 {
                    let state = &mut self.units[target].enemy_state;
                    state.aquila_temperature = 0;
                    state.aquila_helium_flash = 0;
                    state.aquila_thunder_dark = 0;
                    state.aquila_thunder_light = 0;
                    state.aquila_ionized = false;
                    state.aquila_black_tide_sync = 20;
                    let crows: Vec<_> = self
                        .enemies()
                        .filter(|&unit| {
                            self.units[unit].hp > 0
                                && self.is_official_enemy_id(unit, "4012080")
                                && self.units[unit].enemy_state.summon_owner == Some(target)
                        })
                        .collect();
                    for crow in crows {
                        self.units[crow].enemy_state.summon_owner = None;
                        self.units[crow].hp = 0;
                        self.units[crow].departed = true;
                        self.units[crow].enemy_state.dormant_summon = true;
                    }
                    self.aquila_repair_part(target, false);
                    self.aquila_repair_part(target, true);
                }
                true
            }
            EnemyPassiveKind::FlameReaverBoss {
                dr_per_stack_bp,
                initial_dr_stacks,
                ..
            } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                state.flame_reaver_dr_stacks = initial_dr_stacks;
                state.damage_reduction_bp =
                    dr_per_stack_bp.saturating_mul(u32::from(initial_dr_stacks));
                true
            }
            EnemyPassiveKind::NikadorBoss { dr_bp, .. } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                let max_layers = state.effective_war_armor_max();
                state.war_armor_layers = max_layers;
                state.damage_reduction_bp = dr_bp;
                state.war_armor_broken_this_attack = false;
                state.nikador_titan_body_layers = 0;
                state.nikador_glory_clear_pending = false;
                state.nikador_titan_imprison_this_action = false;
                state.enhanced_damage_bonus_bp = 0;
                self.clear_all_nikador_glory();
                true
            }
            _ => false,
        }
    }

    fn on_boss_phase_changed_part_7(
        &mut self,
        target: usize,
        new_phase: u8,
        passive: EnemyPassiveKind,
    ) -> bool {
        let _ = new_phase;
        match passive {
            EnemyPassiveKind::PolluxBoss { init_dr_bp, .. } if new_phase >= 2 => {
                let state = &mut self.units[target].enemy_state;
                state.ai_flag = 0;
                state.pollux_blood_pool_bp = 0;
                state.pollux_fragrance_active = false;
                state.pollux_delay_immune = false;
                state.toughness_locked = false;
                state.speed_ratio_bonus_bp = 0;
                state.damage_reduction_bp = init_dr_bp;
                state.pollux_part_strong_turns = 0;
                let arms: Vec<_> = self
                    .enemies()
                    .filter(|&unit| {
                        self.units[unit].hp > 0
                            && self.units[unit].enemy_state.summon_owner == Some(target)
                    })
                    .collect();
                for arm in arms {
                    self.units[arm].enemy_state.damage_reduction_bp = init_dr_bp;
                    self.units[arm].enemy_state.pollux_arm_empowered_turns = 0;
                }
                true
            }
            _ => false,
        }
    }
}
