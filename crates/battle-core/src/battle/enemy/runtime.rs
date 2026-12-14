//! Runtime combat state, buff kinds, and skill-selection context for official enemies.
//! Does not construct enemy kits or execute enemy skills.

use crate::fixture::Element;

use super::kit::EnemyCounterSpec;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum EnemyBuffKind {
    VagrantInspire {
        attack_bp: u32,
        expires_after_turn: u32,
    },
    MaskFocusAttack {
        source: usize,
        attack_bp: u32,
        expires_after_turn: u32,
    },
    Rebirth,
    RebirthAccelerate {
        speed_ratio_bp: u32,
    },
    ValkyrieWrath,
    ScholarPreach {
        source: usize,
        speed_ratio_bp: u32,
        damage_bonus_bp: u32,
    },
    FastAction,
    RockRebelSpeed {
        speed_ratio_bp: u32,
        expires_after_turn: u32,
    },
    ZandarPotentialRealized {
        damage_bp: u32,
        turn_start_heal_bp: u32,
    },
    ZandarPermanentFastAction,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) struct VanityCrownState {
    pub heal_ratio_bp: u32,
    pub break_vulnerability_bp: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) struct EaterDevourState {
    pub victim: usize,
    pub count: u8,
    pub max_count: u8,
    pub stolen_atk: u32,
    pub dirty_hp_ratio_bp: u32,
    pub atk_buff_bp: u32,
    pub return_atk_ratio_bp: u32,
    pub return_atk_turns: u32,
}

#[derive(Clone, Default)]
pub(in crate::battle) struct EnemyRuntimeState {
    pub sequence_cursor: usize,
    pub locked_target: Option<usize>,
    pub multi_locked_targets: Vec<usize>,
    pub skill_cooldowns: Vec<u16>,
    pub barrier_active: bool,
    pub ai_phase: u8,
    pub ai_flag: u8,
    pub boss_phase: u8,
    pub attack_bonus_bp: u32,
    pub enhanced_damage_bonus_bp: u32,
    pub speed_bonus_micros: u64,
    pub speed_ratio_bonus_bp: u32,
    pub damage_reduction_bp: u32,
    pub incoming_vulnerability_bp: u32,
    pub incoming_direct_reduction_bp: u32,
    pub temp_attack_stacks: u8,
    pub temp_attack_per_stack_bp: u32,
    pub temp_attack_expires_after_turn: u32,
    pub temp_damage_stacks: u8,
    pub temp_damage_per_stack_bp: u32,
    pub temp_damage_expires_after_turn: u32,
    pub dispellable_buffs: Vec<EnemyBuffKind>,
    pub supported_by: Vec<usize>,
    pub counter_stance: bool,
    pub counter_attack: Option<EnemyCounterSpec>,
    pub enhanced_state: bool,
    pub moon_rage: bool,
    pub deathrattle_triggered: bool,
    pub revived_in_current_hit: bool,
    pub last_hit_attack_index: u32,
    pub extra_action_enabled: bool,
    pub aux_counter: u8,
    pub aux_flag: bool,
    pub dormant_summon: bool,
    pub summon_owner: Option<usize>,
    pub toughness_locked: bool,
    pub vanity_crown: Option<VanityCrownState>,
    pub vanity_attack_damage: u32,
    pub performance_points: u8,
    pub performance_point_damage_bp: u32,
    pub performance_point_transferred: bool,
    pub guarded_by: Option<(usize, u32)>,
    pub guard_triggered_in_attack: bool,
    pub gold_blood_dot_ratio_bp: u32,
    pub limao_attack_damage: u32,
    pub limao_killer: Option<usize>,
    pub stealth: bool,
    pub stealth_break_vuln_pending_clear: bool,
    pub action_suspended: bool,
    pub command_mark_cd: u8,
    pub war_armor_layers: u8,
    pub war_armor_base_max: u8,
    pub war_armor_halo_bonus: u8,
    pub war_armor_halo_active: bool,
    pub war_armor_broken_this_attack: bool,
    pub harpy_skill_used: bool,
    pub deadlock_target: Option<usize>,
    pub deadlock_hp_remaining: u32,
    pub deadlock_dr_bp: u32,
    pub deadlock_powerup_bp: u32,
    pub deadlock_win_bonus_bp: u32,
    pub shadow_archer: bool,
    pub max_hp_scale_bp: u32,
    pub attack_scale_bp: u32,
    pub shadow_death_hp_loss_bp: u32,
    pub unicorn_summon_count: u8,
    pub temp_vulnerability_bp: u32,
    pub temp_vulnerability_expires_after_turn: u32,
    pub temp_element_res_delta_bp: [i16; Element::COUNT],
    pub temp_element_res_expires_after_turn: u32,
    pub all_res_bonus_bp: i16,
    pub dynamic_weaknesses: [bool; Element::COUNT],
    pub dynamic_res_delta_bp: [i16; Element::COUNT],
    pub min_toughness_one: bool,
    pub control_immune: bool,
    pub peacock_colorful: bool,
    pub peacock_pigments: Vec<Element>,
    pub peacock_hit_by_elation: bool,
    pub rock_rebel_dizzy_caster: Option<usize>,
    pub ranger_hit_this_attack: bool,
    pub ranger_special_this_attack: bool,
    pub eater_devour: Option<EaterDevourState>,
    pub beacon_honor_layers: u8,
    pub beacon_max_honor_layers: u8,
    pub beacon_in_skill04: bool,
    pub beacon_enhanced_dr_bp: u32,
    pub serpent_retaliated_this_turn: Vec<usize>,
    pub next_turn_delay_ratio_bp: Option<u32>,
    pub svarog_captured_ally: Option<usize>,
    pub svarog_arm_summon_cd: u8,
    pub mirror_copied_element: Option<Element>,
    pub mirror_copied_multiplier_bp: u32,
    pub mirror_copied_sp_milli: u32,
    pub mirror_copied_blast: bool,
    pub temp_defense_bonus_bp: u32,
    pub temp_defense_expires_after_turn: u32,
    pub kafka_pursuit_charges: u8,
    pub yanqing_sword_formation_active: bool,
    pub yanqing_sword_secret_weakness: Option<Element>,
    pub xuanlu_turn_flag: u8,
    pub xuanlu_can_use_ultra: bool,
    pub hoolay_bloodlust: u8,
    pub hoolay_summon_cd: u8,
    pub rapid_evolution: bool,
    pub sam_erosion_pool: u32,
    pub sam_break_vuln_active: bool,
    pub toughness_layers_remaining: u8,
    pub layer_max_toughness: u16,
    pub sunday_time_pause_active: bool,
    pub sunday_time_pause_counter: u8,
    pub attack_def_ignore_bp: u16,
    pub aventurine_gamble_active: bool,
    pub aventurine_gamble_phase2: bool,
    pub aventurine_boss_score: u8,
    pub aventurine_gamble_scores: Vec<(usize, u8)>,
    pub aventurine_no_gambling_allies: Vec<usize>,
    pub aventurine_gamble_losers: Vec<usize>,
    pub death_sunset_active: bool,
    pub death_sunset_stacks: u8,
    pub death_nightfall_active: bool,
    pub death_nightfall_locked: [Option<usize>; 2],
    pub death_used_eulogy_in_cycle: bool,
    pub death_end_turn_after_action: bool,
    pub death_tomb_captive: Option<usize>,
    pub death_tomb_pips: u8,
    pub death_tomb_attack_index_hit: u32,
    pub sam_molten_energy: u8,
    pub sam_exit_vuln_bp: u32,
    pub aquila_temperature: u32,
    pub aquila_helium_flash: u8,
    pub aquila_thunder_dark: u8,
    pub aquila_thunder_light: u8,
    pub aquila_ionized: bool,
    pub aquila_black_tide_sync: u32,
    pub aquila_part_disabled: bool,
    pub aquila_last_hit_attack_index: u32,
    pub flame_reaver_skill_flag: u8,
    pub flame_reaver_dr_stacks: u8,
    pub flame_reaver_calamity_stacks: u8,
    pub flame_reaver_agony_pool: u32,
    pub flame_reaver_vessel_skill: u8,
    pub flame_reaver_vessel_hp_cost: u32,
    pub flame_reaver_co_sacrifice: bool,
    pub anti_creator_hate_bp: u32,
    pub anti_creator_part_broken: bool,
    pub anti_creator_part00_charge: bool,
    pub anti_creator_part01_charge: bool,
    pub anti_creator_skill07_charging: bool,
    pub anti_creator_part_locked_targets: Vec<usize>,
    pub irontomb_linked_to_core: bool,
    pub irontomb_chaos_tier: u8,
    pub nikador_titan_body_layers: u8,
    pub nikador_glory_clear_pending: bool,
    pub nikador_titan_imprison_this_action: bool,
    pub pollux_blood_pool_bp: u32,
    pub pollux_fragrance_active: bool,
    pub pollux_delay_immune: bool,
    pub pollux_part_strong_turns: u8,
    pub pollux_arm_empowered_turns: u8,
    pub zandar_phase2: bool,
    pub zandar_phase1_spawn_count: u8,
    pub zandar_phase2_defeat_count: u8,
    pub zandar_skill16_count: u8,
    pub zandar_form_switch_stacks: u8,
    pub zandar_observed_memosprite_gen: u32,
    pub zandar_in_fast_action_turn: bool,
    pub zandar_law_punishment_bp: u32,
    pub zandar_law_source: Option<usize>,
    pub judge_of_oblivion_charge01_turns: u8,
    pub judge_of_oblivion_charge01_target: Option<usize>,
    pub judge_of_oblivion_attack_flag: u8,
    pub judge_of_oblivion_next_attack_flag: u8,
    pub judge_of_oblivion_charge02_active: bool,
    pub judge_of_oblivion_charge02_target: Option<usize>,
    pub judge_of_oblivion_marked_targets: Vec<usize>,
    pub judge_of_oblivion_broken_vuln_active: bool,
    pub judge_of_oblivion_execution_owner: Option<usize>,
    pub sparkle_con_pk_active: bool,
    pub sparkle_con_pk_opened_in_phase: bool,
    pub sparkle_con_duelist: Option<usize>,
    pub sparkle_con_ally_popularity: u8,
    pub sparkle_con_enemy_popularity_drop: u8,
    pub sparkle_con_retained_dr_bp: u32,
    pub pom_pom_king_steam_active: bool,
    pub pom_pom_king_antibacterial_stacks: u8,
    pub pom_pom_king_charged: bool,
    pub pom_pom_king_ally_nanny_active: bool,
    pub pom_pom_king_ally_nanny_charge: u32,
    pub murata_painter_enhance_stacks: u8,
    pub murata_painter_enhance_hp_bp: u32,
    pub murata_painter_enhance_dmg_bp: u32,
    pub murata_painter_enhance_death_boss_hp_bp: u32,
    pub murata_painter_enhance_death_sp: u8,
    pub evil_lotus_smile_stacks: u8,
    pub evil_lotus_smile_dmg_bp: u32,
    pub evil_lotus_defeat_counter: u8,
    pub apoli_barrier_hp: u32,
    pub apoli_barrier_max: u32,
    pub apoli_barrier_triggered_phase: u8,
    pub apoli_gluttonous_eyes: u8,
    pub apoli_instability_charges: u8,
    pub guiji_charged: bool,
    pub as_doomsday_enhance_level: u8,
    pub as_doomsday_charged: bool,
    pub as_doomsday_broken_vuln_active: bool,
    pub as_starcrusher_eggs: u8,
    pub as_starcrusher_charged: bool,
    pub as_starcrusher_broken_vuln_active: bool,
    pub as_starcrusher_growth_stacks: u8,
    pub as_starcrusher_growth_atk_bp: u32,
    pub as_cocolia_broken_vuln_active: bool,
    pub as_cocolia_charged: bool,
    pub as_cocolia_charge_dmg_bp: u32,
    pub as_cocolia_suppressed_weaknesses: [bool; Element::COUNT],
    pub as_cocolia_gepard_guard_active: bool,
    pub as_cocolia_phase2_imaginary: bool,
    pub as_kafka_ai_flag_wait: u8,
    pub as_kafka_steadfast_broken: bool,
    pub as_kafka_summon_frenzy: bool,
    pub as_kafka_summon_madness: bool,
    pub as_immortal_steadfast_broken: bool,
    pub as_immortal_ultra_charge: u8,
    pub as_immortal_can_use_ultra: bool,
    pub as_immortal_lieutenant: bool,
    pub as_immortal_summon_cursor: u8,
    pub as_hoolay_steadfast_broken: bool,
    pub as_hoolay_bloodthirst: u8,
    pub as_hoolay_fury: u8,
    pub as_hoolay_duel_ally: Option<usize>,
    pub as_hoolay_summon_cursor: u8,
    pub as_feixiao_broken_vuln_active: bool,
    pub as_feixiao_skill09_prepare: bool,
    pub as_feixiao_charging: bool,
    pub as_feixiao_resonance_cursor: u8,
    pub as_feixiao_part_resonant: bool,
    pub as_instigator_broken_vuln_active: bool,
    pub as_instigator_form: u8,
    pub as_instigator_summon_times: u8,
    pub as_instigator_lotus_charge: bool,
    pub as_instigator_lotus_dr_bp: u32,
    pub as_instigator_lotus_broken_vuln_active: bool,
    pub as_region_broken_vuln_active: bool,
    pub as_argenti_stance: u8,
    pub as_argenti_laurels: u8,
    pub as_party_points: u16,
    pub as_boss_points: u16,
    pub as_dice_remaining: u8,
    pub as_dice_activated: bool,
}

impl EnemyRuntimeState {
    pub fn total_attack_bonus_bp(&self) -> u32 {
        let buff_bonus = self.dispellable_buffs.iter().fold(0_u32, |acc, buff| {
            let add = match *buff {
                EnemyBuffKind::VagrantInspire { attack_bp, .. }
                | EnemyBuffKind::MaskFocusAttack { attack_bp, .. } => attack_bp,
                _ => 0,
            };
            acc.saturating_add(add)
        });
        self.attack_bonus_bp
            .saturating_add(
                u32::from(self.temp_attack_stacks).saturating_mul(self.temp_attack_per_stack_bp),
            )
            .saturating_add(buff_bonus)
    }

    pub fn total_speed_ratio_bonus_bp(&self) -> u32 {
        let buff_bonus = self.dispellable_buffs.iter().fold(0_u32, |acc, buff| {
            let add = match *buff {
                EnemyBuffKind::RebirthAccelerate { speed_ratio_bp }
                | EnemyBuffKind::ScholarPreach { speed_ratio_bp, .. }
                | EnemyBuffKind::RockRebelSpeed { speed_ratio_bp, .. } => speed_ratio_bp,
                _ => 0,
            };
            acc.saturating_add(add)
        });
        self.speed_ratio_bonus_bp.saturating_add(buff_bonus)
    }

    pub fn has_vagrant_inspire(&self) -> bool {
        self.dispellable_buffs
            .iter()
            .any(|buff| matches!(buff, EnemyBuffKind::VagrantInspire { .. }))
    }

    pub fn has_rebirth(&self) -> bool {
        self.dispellable_buffs
            .iter()
            .any(|buff| matches!(buff, EnemyBuffKind::Rebirth))
    }

    pub fn has_valkyrie_wrath(&self) -> bool {
        self.dispellable_buffs
            .iter()
            .any(|buff| matches!(buff, EnemyBuffKind::ValkyrieWrath))
    }

    pub fn has_scholar_preach(&self) -> bool {
        self.dispellable_buffs
            .iter()
            .any(|buff| matches!(buff, EnemyBuffKind::ScholarPreach { .. }))
    }

    pub fn has_fast_action(&self) -> bool {
        self.dispellable_buffs
            .iter()
            .any(|buff| matches!(buff, EnemyBuffKind::FastAction))
    }

    pub fn effective_war_armor_max(&self) -> u8 {
        self.war_armor_base_max
            .saturating_add(self.war_armor_halo_bonus)
    }

    pub fn has_war_armor(&self) -> bool {
        self.war_armor_layers > 0
    }

    pub fn total_damage_bonus_bp(&self) -> u32 {
        let buff_bonus = self.dispellable_buffs.iter().fold(0_u32, |acc, buff| {
            let add = match *buff {
                EnemyBuffKind::ScholarPreach {
                    damage_bonus_bp, ..
                } => damage_bonus_bp,
                EnemyBuffKind::ZandarPotentialRealized { damage_bp, .. } => damage_bp,
                _ => 0,
            };
            acc.saturating_add(add)
        });
        self.enhanced_damage_bonus_bp
            .saturating_add(
                u32::from(self.temp_damage_stacks).saturating_mul(self.temp_damage_per_stack_bp),
            )
            .saturating_add(
                u32::from(self.performance_points).saturating_mul(self.performance_point_damage_bp),
            )
            .saturating_add(
                u32::from(self.murata_painter_enhance_stacks)
                    .saturating_mul(self.murata_painter_enhance_dmg_bp),
            )
            .saturating_add(
                u32::from(self.evil_lotus_smile_stacks)
                    .saturating_mul(self.evil_lotus_smile_dmg_bp),
            )
            .saturating_add(buff_bonus)
    }

    pub fn add_temp_attack_stack(
        &mut self,
        per_stack_bp: u32,
        max_stacks: u8,
        expires_after_turn: u32,
    ) {
        self.temp_attack_per_stack_bp = per_stack_bp;
        self.temp_attack_stacks = self.temp_attack_stacks.saturating_add(1).min(max_stacks);
        self.temp_attack_expires_after_turn = expires_after_turn;
    }

    pub fn add_temp_damage_stack(
        &mut self,
        per_stack_bp: u32,
        max_stacks: u8,
        expires_after_turn: u32,
    ) {
        self.temp_damage_per_stack_bp = per_stack_bp;
        self.temp_damage_stacks = self.temp_damage_stacks.saturating_add(1).min(max_stacks);
        self.temp_damage_expires_after_turn = expires_after_turn;
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum EnemyTurnFlow {
    Continue,
    GrantExtra(u8),
    EndTurn,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::battle) struct EnemySelectContext {
    pub living_teammates: usize,
    pub living_allies: usize,
    pub living_own_summons: usize,
    pub has_more_actions: bool,
    pub skill_points: u8,
    pub has_active_edict: bool,
    pub any_ally_has_dot: bool,
    pub has_vagrant_inspire_target: bool,
    pub has_unsupported_teammate: bool,
    pub has_unmarked_party_target: bool,
    pub any_ally_team_locked: bool,
    pub has_vanity_possess_target: bool,
    pub has_loyal_guard_target: bool,
    pub living_dark_team_count: usize,
    pub living_dark_team_stealth_count: usize,
    pub living_mirage_children: usize,
    pub any_mirage_command_active: bool,
    pub any_mirage_command_cd: bool,
    pub has_scholar_preach_target: bool,
    pub has_harpy_fast_action_target: bool,
    pub any_ally_corroded: bool,
    pub any_enemy_deadlock: bool,
    pub any_rock_rebel_charging: bool,
    pub has_eater_devour_target: bool,
    pub has_left_three_ally: bool,
    pub has_right_three_ally: bool,
    pub any_ally_captured_by_svarog: bool,
    pub svarog_summoner_disabled: bool,
    pub xuanlu_twig_counts: [u8; 4],
    pub xuanlu_boss_has_atk_buff: bool,
    pub living_swarm_teammates: u8,
    pub sunday_active_echoes: u8,
    pub has_unsoulfreed_statue: bool,
    pub aventurine_has_gamble_losers: bool,
    pub evil_lotus_any_ally_happy_or_puppet: bool,
    pub as_cocolia_any_ally_frozen: bool,
    pub as_cocolia_living_ice_edges: usize,
}
