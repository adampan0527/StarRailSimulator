use std::{collections::BTreeMap, sync::OnceLock};

use serde::Deserialize;

use crate::{
    BattleError,
    fixture::{Element, Stats},
    rng::Rng,
};

use super::combat_status::EdictRule;

const ENEMY_COMBAT_JSON: &str = include_str!("../../data/enemy-combat-4.7.0.json");
const BP_SCALE: f64 = 10_000.0;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OfficialEnemy {
    pub unit_id: String,
    pub enemy_id: String,
    pub level: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OfficialEnemyStats {
    pub level: u16,
    pub hp: u32,
    pub attack: u32,
    pub defense: u32,
    pub speed_micros: u64,
    pub max_toughness: u16,
    pub weaknesses: [bool; Element::COUNT],
    pub resist_bp: [i16; Element::COUNT],
    pub effect_hit_rate_bp: u32,
    pub effect_resistance_bp: u32,
    pub initial_delay_ratio_bp: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EnemyBuffKind {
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
pub(super) struct VanityCrownState {
    pub heal_ratio_bp: u32,
    pub break_vulnerability_bp: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct EaterDevourState {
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
pub(super) struct EnemyRuntimeState {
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
pub(super) enum EnemyTurnFlow {
    Continue,
    GrantExtra(u8),
    EndTurn,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct EnemySelectContext {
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EnemyPassiveKind {
    None,
    SearingMelt {
        damage_per_stack_bp: u32,
        max_stacks: u8,
        turns: u32,
    },
    StormbringerWindBuff {
        attack_per_stack_bp: u32,
        max_stacks: u8,
        turns: u32,
    },
    EnvoySoulLock,
    MaleficApeGustoMonitor,
    DeathrattleExplodeAllTeammates {
        element: Element,
        caster_max_hp_ratio_bp: u32,
        toughness: u16,
        def_down_chance_bp: u32,
        def_down_bp: u32,
        def_down_turns: u32,
    },
    DeathrattleAdvanceAdjacent,
    DeathrattleExplodeAdjacent {
        element: Element,
        caster_max_hp_ratio_bp: u32,
        toughness: u16,
    },
    DeathrattleGrantPartyEnergy {
        energy_milli: u32,
    },
    SupportingFire {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
    },
    MaraRebirth {
        heal_max_hp_bp: u32,
        speed_bonus_bp: u32,
    },
    DeathrattleDetonateMarked {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    MaraWrath,
    MoonRage {
        threshold: u8,
        speed_bonus_bp: u32,
        after_attack_heal_max_hp_bp: u32,
    },
    SoulGladRevelry {
        max_stacks: u8,
        explode_caster_max_hp_ratio_bp: u32,
        explode_toughness: u16,
        speed_up_bp: u32,
        speed_up_turns: u32,
        bleed_target_max_hp_bp: u16,
        bleed_caster_hp_cap_multiplier: u16,
        bleed_turns: u32,
    },
    Safeguard {
        damage_reduction_bp: u32,
        extra_break_delay_bp: u16,
        broken_vulnerability_bp: u32,
    },
    DecayingShadowVeil {
        direct_damage_reduction_bp: u32,
    },
    GuardianShadowEdicts {
        counter: EnemyCounterSpec,
        hp_threshold_bp: u32,
    },
    HowlingCasketBloodlust {
        threshold: u8,
        moon_rage_speed_bp: u32,
    },
    StoveHeating {
        heat_threshold: u8,
        overload_threshold: u8,
        self_damage_max_hp_bp: u32,
        teammate_damage_max_hp_bp: u32,
        self_defense_down_bp: u32,
        charge_delay_bp: u16,
    },
    ChainLockCounter {
        max_targets: u8,
        break_delay_bp: u16,
    },
    DotChargeMonitor,
    DeathrattleStingBurst {
        element: Element,
        caster_max_hp_ratio_bp: u32,
        toughness: u16,
        vuln_stacks_added: u8,
        vuln_per_stack_bp: u32,
        vuln_max_stacks: u8,
        vuln_turns: u32,
    },
    JuvenileStingSplit {
        element: Element,
        caster_max_hp_ratio_bp: u32,
        toughness: u16,
        vuln_stacks_added: u8,
        vuln_per_stack_bp: u32,
        vuln_max_stacks: u8,
        vuln_turns: u32,
        split_delay_ratio_bp: u32,
    },
    WarArmor {
        max_layers: u8,
        dr_bp: u32,
        break_damage_max_hp_bp: u32,
        break_delay_bp: u16,
        break_energy_ratio_bp: u32,
        post_break_damage_max_hp_bp: u32,
        scholar_death_buff: Option<(u32, u32, u32)>,
        choir_halo_bonus_layers: u8,
    },
    HarpySwiftMonitor,
    SanctionRate {
        speed_bonus_micros: u64,
    },
    DomescreenChannelFlip,
    DeathrattleLuckyDraw {
        sp_gain: u8,
        energy_milli: u32,
    },
    VanitySelfDestruct,
    DrainingHit {
        heal_per_hit_max_hp_bp: u32,
    },
    PerformancePoint {
        damage_per_stack_bp: u32,
        max_stacks: u8,
    },
    SmileMagic {
        punchline_gain: u32,
        attack_bonus_bp: u32,
        advance_bp: u16,
        shake_delay_bp: u16,
        weight_attack_bp: u32,
        weight_advance_bp: u32,
        weight_shake_bp: u32,
    },
    CurseOfKnowledge {
        damage_bonus_bp: u32,
        damage_reduction_bp: u32,
        punchline_threshold: u32,
    },
    GoldenBloodResonance,
    GoldenBloodHound {
        dot_ratio_bp: u32,
    },
    CivilianMechFoeMalfunction {
        friendly_fire_max_hp_bp: u32,
        friendly_fire_toughness: u16,
        friendly_fire_punchline: u32,
        normal_hit_traitor_chance_bp: u32,
    },
    MagicalTroupeWeather {
        sun_punchline: u32,
        sun_self_delay_bp: u16,
        rain_bounce_count: u8,
        rain_bounce_multiplier_bp: u32,
        rain_bounce_sp_hit_milli: u32,
        rain_shock_chance_bp: u32,
        rain_shock_multiplier_bp: u16,
        rain_shock_turns: u32,
        sun_crit_damage_bp: u32,
        sun_crit_damage_turns: u32,
    },
    LimaoReporterPhoto {
        rank_s_ratio_bp: u32,
        rank_a_ratio_bp: u32,
        rank_s_punchline: u32,
        rank_a_punchline: u32,
        rank_b_punchline: u32,
        rank_s_elation_bp: u32,
        rank_a_elation_bp: u32,
        rank_b_elation_bp: u32,
        elation_turns: u32,
    },
    BlackTideCorrosion {
        transfer_ratio_bp: u32,
        heal_per_target_bp: u32,
        strongth_damage_bonus_bp: u32,
    },
    BlackTideRevenge,
    BlackTideStealth {
        break_delay_bp: u16,
        vulnerability_bp: u32,
    },
    WaveBerthAndDeathrattleAll {
        hit_threshold: u8,
        element: Element,
        caster_max_hp_ratio_bp: u32,
        toughness: u16,
    },
    WaveBerthAndDeathrattleAdjacent {
        hit_threshold: u8,
        element: Element,
        caster_max_hp_ratio_bp: u32,
        toughness: u16,
    },
    HurricaneMother {
        hit_threshold: u8,
        weak_hp_ratio_bp: u32,
        weak_def_down_bp: u32,
        weak_delay_bp: u32,
        self_hp_loss_bp: u32,
    },
    RockRebelElation {
        charge_punchline: u32,
        charge_vuln_bp: u32,
        charge_vuln_turns: u32,
    },
    PalettePeacock {
        all_res_bonus_bp: i16,
        color_res_down_bp: i16,
        color_extra_multiplier_bp: u32,
        color_break_max_hp_bp: u32,
        color_diff_dmg_bonus_bp: u32,
        elation_extra_pigments: u8,
        punchline_per_max_color: u32,
    },
    DawnRanger {
        own_element: Element,
        max_charge: u8,
        hit_charge: u8,
    },
    XpEliteSplit {
        lv1_hp_ratio_bp: u32,
        lv1_stance_ratio_bp: u32,
        lv1_delays_bp: [u32; 2],
        lv2_hp_ratio_bp: u32,
        lv2_stance_ratio_bp: u32,
        lv2_delays_bp: [u32; 2],
        punchline_gain: u32,
        stage: u8,
    },
    W5EaterRumination,
    W5SnakemanBreakCleanse,
    W4ClaymoreBeacon {
        dr_per_layer_bp: u32,
        defeated_vuln_bp: u32,
        defeated_turns: u32,
        self_delay_bp: u16,
    },
    W5GuardianJustice {
        followup_multiplier_bp: u32,
        followup_sp_hit_milli: u32,
    },
    SunGriffinMark {
        sp_cost_milli: u32,
        sun_detonate_bp: u32,
        mix_lose_hp_bp: u32,
        entangle_chance_bp: u32,
        entangle_turns: u32,
        entangle_delay_bp: u16,
        entangle_dot_bp: u16,
    },
    MoonUnicornMark {
        sp_cost_milli: u32,
        mix_lose_hp_bp: u32,
        entangle_chance_bp: u32,
        entangle_turns: u32,
        entangle_delay_bp: u16,
        entangle_dot_bp: u16,
        moon_detonate_bp: u32,
    },
    LadyOfCrashingWaves {
        hit_threshold: u8,
        enhanced_threshold_reduction: u8,
        virus_turns: u32,
        virus_trigger_ratio_bp: u32,
    },
    GoldenBloodSerpent {
        counter_multiplier_bp: u32,
        counter_sp_hit_milli: u32,
        corrosion_transfer_bp: u32,
        corrosion_heal_bp: u32,
        corrosion_strongth_bp: u32,
    },
    MirrorMemeCopy,
    BronyaWeaknessLock,
    SvarogRobotArm,
    KafkaPursuit {
        multiplier_bp: u32,
        sp_hit_milli: u32,
        max_triggers_per_turn: u8,
    },
    YanqingSwordFormation {
        speed_bonus_micros: u64,
        break_hp_loss_bp: u32,
    },
    YanqingFlyingSword,
    XuanluBoss,
    XuanluYellowTwigCounter {
        counter_multiplier_bp: u32,
        counter_sp_hit_milli: u32,
    },
    HoolayWarhead {
        moon_rage_threshold: u8,
        phase1_speed_bp: u32,
        phase2_speed_bp: u32,
        max_bloodlust: u8,
        start_bloodlust: u8,
        reset_bloodlust: u8,
        zero_bloodlust_toughness_damage: u16,
        zero_bloodlust_delay_bp: u32,
        lupine_chase_multiplier_bp: u32,
        lupine_chase_sp_hit_milli: u32,
        wolf_delay_bp: [u32; 2],
    },
    TrueStingSwarm {
        pheromone_dmg_per_stack_bp: u32,
        deathrattle_element: Element,
        deathrattle_max_hp_ratio_bp: u32,
        deathrattle_toughness: u16,
        deathrattle_vuln_stacks: u8,
        deathrattle_vuln_per_stack_bp: u32,
        deathrattle_vuln_max_stacks: u8,
        deathrattle_vuln_turns: u32,
    },
    StarcrusherCarapace {
        phase2_max_hp_ratio_bp: u32,
        carapace_dr_bp: u32,
        break_vuln_stacks: u8,
        break_vuln_per_stack_bp: u32,
        break_vuln_max_stacks: u8,
        break_vuln_turns: u32,
        deathrattle_max_hp_ratio_bp: u32,
        deathrattle_toughness: u16,
        deathrattle_vuln_stacks: u8,
        deathrattle_vuln_per_stack_bp: u32,
        deathrattle_vuln_max_stacks: u8,
        deathrattle_vuln_turns: u32,
    },
    SamSwarmBoss {
        erosion_ratio_bp: u32,
        instinct_per_hit: u8,
        instinct_threshold: u8,
        exit_vuln_bp: u32,
    },
    SamJuvenileSting {
        element: Element,
        caster_max_hp_ratio_bp: u32,
        toughness: u16,
        vuln_stacks_added: u8,
        vuln_per_stack_bp: u32,
        vuln_max_stacks: u8,
        vuln_turns: u32,
        split_delay_ratio_bp: u32,
    },
    SundayChoir {
        p12_layers: u8,
        p3_layers: u8,
        p3_hp_ratio_bp: u32,
        p3_stance_ratio_bp: u32,
        p3_break_delay_bp: u16,
        echo_break_delay_bp: u16,
        shield_ratio_bp: u32,
    },
    SundayEchoSharedHp {
        break_delay_bp: u16,
    },
    ArgentiBoss,
    ArgentiHonoredStatue {
        deathrattle_dmg_bp: u32,
        normal_stacks: u8,
        soulfreed_stacks: u8,
    },
    ArgentiSpeartipStatue {
        normal_max_hp_ratio_bp: u32,
        normal_toughness: u16,
        soulfreed_max_hp_ratio_bp: u32,
        soulfreed_toughness: u16,
    },
    ArgentiShieldStatue,
    AventurineBoss {
        win_dmg_up_bp: u32,
        win_turns: u32,
        lose_vuln_bp: u32,
        lose_turns: u32,
        skill06_multiplier_bp: u32,
        skill06_sp_milli: u32,
        skill06_imprison_chance_bp: u32,
        skill06_imprison_delay_bp: u16,
    },
    AventurineDice,
    DeathMemeBoss {
        sunset_threshold: u8,
        rescue_hp_ratio_bp: u32,
        rescue_energy_milli: u32,
    },
    DeathTomb {
        max_pips: u8,
        rescue_hp_ratio_bp: u32,
        rescue_energy_milli: u32,
    },
    SamSecondaryCombustion {
        speed_bonus_bp: u32,
        self_hp_cost_bp: u32,
        exit_toughness_damage: u16,
        enhanced_dmg_bonus_bp: u32,
        exit_vuln_bp: u32,
        molten_energy_max: u8,
        burning_sp_hp_floor_bp: u32,
        burning_sp_bonus_fire_bp: u32,
        burning_sp_hp_cost_atk_bp: u32,
        heal_reduction_bp: u32,
    },
    AquilaBoss {
        part_break_toughness: u16,
        temp_dmg_bonus_per_deg_bp: u32,
        temp_dot_atk_bp: u32,
        thunder_self_dmg_bp: u32,
        thunder_kill_shift: u8,
    },
    AquilaPart {
        is_right: bool,
    },
    AquilaSunThunderCrow {
        temp_shift: u32,
        thunder_shift: u8,
    },
    FlameReaverBoss {
        max_calamity: u8,
        dr_per_stack_bp: u32,
        initial_dr_stacks: u8,
        hp_cost_bp: u32,
    },
    FlameReaverVessel {
        p1_death_dmg_bp: u32,
        p2_death_dmg_bp: u32,
    },
    AntiCreatorCore {
        dr_none_broken_bp: u32,
        dr_one_broken_bp: u32,
        phase1_hp_ratio_bp: u32,
        phase2_hp_ratio_bp: u32,
        phase3_hp_ratio_bp: u32,
        hate_tier_thresholds_bp: [u32; 4],
        break_hate_reduce_bp: u32,
    },
    AntiCreatorPartMythos {
        ally_advance_bp: u16,
    },
    AntiCreatorPartLogos {
        ally_energy_ratio_bp: u32,
    },
    IrontombPhantom,
    NikadorBoss {
        max_layers: u8,
        dr_bp: u32,
        break_damage_max_hp_bp: u32,
        break_delay_bp: u16,
        break_energy_ratio_bp: u32,
        post_break_damage_max_hp_bp: u32,
        titan_dr_bp: u32,
        glory_max_stacks: u8,
        titan_next_dmg_bp: u32,
        titan_break_delay_bp: u16,
        titan_break_energy_bp: u32,
        titan_break_self_dmg_bp: u32,
    },
    PolluxBoss {
        init_dr_bp: u32,
        fragrance_speed_bp: u32,
        pool_fill_team_hp_bp: u32,
        fragrance_hits_to_end: u8,
        exit_heal_bp: u32,
        exit_self_dmg_bp: u32,
        thirst_dot_bp: u32,
        slumber_dr_bp: u32,
        slumber_heal_threshold_bp: u32,
    },
    PolluxArmSharedHp {
        init_dr_bp: u32,
    },
    ZandarEntelechy {
        phase1_spawn_threshold: u8,
        phase2_defeat_threshold: u8,
        form_switch_vuln_bp: u32,
        form_switch_max_stacks: u8,
    },
    JudgeOfOblivionPassive {
        stance_layers: u8,
        unbroken_dr_bp: u32,
        break_delay_bp: u16,
        broken_vuln_bp: u32,
        break_self_dmg_bp: u32,
        execution_death_toughness: u16,
    },
    SparkleConBoss {
        main_dr_bp: u32,
        hp_advance_threshold_bp: u32,
        max_popularity: u8,
        popularity_advance_bp: u16,
        reward_dmg_per_stack_bp: u32,
        pk_win_vuln_bp: u32,
        pk_win_delay_bp: u16,
        pk_win_sp: u32,
        pk_win_aha_punchline: u32,
        pk_p1_fail_mult_bp: u32,
        pk_p1_fail_entangle_delay_bp: u16,
        pk_p2_fail_base_mult_bp: u32,
        pk_p2_fail_bonus_mult_bp: u32,
    },
    SparkleConOutputNode {
        is_ally_node: bool,
    },
    SparkleConAssistant,
    PomPomKingBoss {
        nanny_charge_threshold: u32,
        nanny_true_dmg_bp: u32,
        steam_dmg_boost_bp: u32,
        steam_stacks: u8,
        steam_dr_bp: u32,
        steam_exit_dmg_bp: u32,
        labor_true_dmg_bp: u32,
        labor_punchline: u32,
        labor_turns: u8,
        labor_sp: u32,
    },
    PomPomKingEnemyNanny {
        death_punchline: u32,
    },
    MurataPainterInferno {
        extinguish_fail_ratio_bp: u32,
        endure_dr_bp: u32,
        extinguish_chance_bp: u32,
        turn_start_ratio_bp: u32,
        endure_turns: u32,
    },
    EvilLotusLaughStop {
        defeat_threshold: u8,
        vuln_bp: u32,
        vuln_turns: u32,
        bud_death_punchline: u32,
        smile_dmg_per_stack_bp: u32,
        smile_max_stacks: u8,
    },
    EvilLotusBudMockery {
        death_punchline: u32,
    },
    ApoliFallenBlood {
        phase1_hit_advance_bp: u32,
        barrier_hp_threshold_bp: u32,
        barrier_dr_bp: u32,
        barrier_speed_bp: u32,
        barrier_break_dmg_bp: u32,
        instability_per_charge_bp: u32,
        sprout_death_hp_loss_bp: u32,
        eye_trigger_count: u8,
        ultimate_multiplier_bp: u32,
        ultimate_sp_hit_milli: u32,
        ultimate_hp_drain_bp: u32,
        phase1_mitosis_speed: u32,
        phase2_mitosis_speed: u32,
    },
    ApoliSprout {
        decay_threshold: u8,
        phantom_turns: u8,
        hp_drain_bp: u32,
    },
    GuijiAsatPramad {
        showtime_p2_multiplier_bp: u32,
        showtime_p3_multiplier_bp: u32,
        showtime_p3_hp_drain_bp: u32,
        showtime_sp_hit_milli: u32,
    },
    GuijiComedian {
        tragedy_vuln_bp: u32,
        tragedy_turns: u8,
    },
    AsDoomsdayCore {
        unbroken_dr_bp: u32,
        broken_vuln_bp: u32,
        broken_delay_bp: u32,
        tenacity_base_dr_bp: u32,
        tenacity_per_weak_bp: u32,
        collision_mult_bp: u32,
        collision_delay_bp: u16,
        collision_dot_bp: u16,
    },
    AsDoomsdayPart {
        is_quantum_mark: bool,
        is_imaginary_mark: bool,
        has_safeguard: bool,
        unbroken_dr_bp: u32,
        broken_vuln_bp: u32,
        broken_delay_bp: u32,
        tenacity_base_dr_bp: u32,
        tenacity_per_weak_bp: u32,
        collision_mult_bp: u32,
        collision_delay_bp: u16,
        collision_dot_bp: u16,
    },
    AsStarcrusherBoss {
        phase2_max_hp_ratio_bp: u32,
        stance_layers: u8,
        unbroken_dr_bp: u32,
        broken_vuln_bp: u32,
        broken_delay_bp: u32,
        turn_end_eggs: u8,
        max_eggs: u8,
        break_vuln_stacks: u8,
        break_vuln_per_stack_bp: u32,
        break_vuln_max_stacks: u8,
        break_vuln_turns: u32,
        deathrattle_max_hp_ratio_bp: u32,
        deathrattle_toughness: u16,
        deathrattle_vuln_stacks: u8,
        deathrattle_vuln_per_stack_bp: u32,
        deathrattle_vuln_max_stacks: u8,
        deathrattle_vuln_turns: u32,
    },
    AsStarcrusherGnawSting {
        death_hp_ratio_bp: u32,
        death_vuln_per_stack_bp: u32,
        death_vuln_turns: u32,
        death_vuln_max_stacks: u8,
        death_party_heal_bp: u32,
    },
    AsStarcrusherLesserSting {
        death_hp_ratio_bp: u32,
        death_vuln_per_stack_bp: u32,
        death_vuln_turns: u32,
        death_vuln_max_stacks: u8,
        death_party_sp: u8,
    },
    AsCocoliaBoss {
        unbroken_dr_bp: u32,
        broken_vuln_bp: u32,
        broken_delay_bp: u32,
        ice_edge_death_toughness: u16,
        tenacity_base_dr_bp: u32,
        tenacity_per_weak_bp: u32,
        freeze_dmg_bonus_bp: u32,
    },
    AsCocoliaGepard {
        tenacity_base_dr_bp: u32,
        tenacity_per_weak_bp: u32,
    },
    AsCocoliaIceEdge {
        is_first: bool,
        tenacity_base_dr_bp: u32,
        tenacity_per_weak_bp: u32,
    },
    AsKafkaDominator {
        steadfast_dr_bp: u32,
        steadfast_broken_vuln_bp: u32,
        steadfast_break_delay_bp: u16,
        pursuit_multiplier_bp: u32,
        pursuit_sp_hit_milli: u32,
        per_summon_dr_bp: u32,
        summon_death_toughness_dmg: u16,
        summon_break_delay_bp: u16,
        bloodshot_vuln_bp: u32,
        bloodshot_speed_bp: u32,
    },
    AsImmortalDeer {
        steadfast_dr_bp: u32,
        steadfast_broken_vuln_bp: u32,
        steadfast_break_delay_bp: u16,
        stance_layers: u8,
        p2_lieutenant_dr_bp: u32,
        minion_death_toughness_dmg: u16,
        minion_death_hp_bp: u32,
        lieutenant_death_toughness_dmg: u16,
        lieutenant_death_hp_bp: u32,
        nourish_dmg_bp: u32,
        aura_outrage_dr_bp: u32,
        aura_advance_bp: u16,
        aura_heal_bp: u32,
        ultra_charge_max: u8,
    },
    AsHoolayAlpha {
        steadfast_dr_bp: u32,
        steadfast_broken_vuln_bp: u32,
        steadfast_break_delay_bp: u16,
        p1_bloodthirst_threshold: u8,
        p2_bloodthirst_threshold: u8,
        max_fury: u8,
        rage_dr_bp: u32,
        wolf_death_toughness_dmg: u16,
        wolf_death_hp_bp: u32,
        duel_damage_bonus_bp: u32,
        duel_toughness_per_surge: u16,
        duel_heal_bp_per_surge: u32,
        fervor_dmg_bp_per_surge: u32,
        fervor_be_bp_per_surge: u32,
    },
    AsFeixiaoShadowGeneral {
        unbroken_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u32,
        part_break_toughness: u16,
        resonance_break_advance_bp: u32,
        break_heal_bp: u32,
    },
    AsFeixiaoPart {
        part_kind: u8,
    },
    AsInstigatorPhantylia {
        unbroken_dr_bp: u32,
        broken_vuln_bp: u32,
        break_delay_bp: u32,
        lotus_dr_per_unit_bp: u32,
        max_lotus_dr_count: u8,
        break_heal_bp: u32,
        abundance_max_stacks: u8,
        destruction_max_stacks: u8,
    },
    AsInstigatorAbundanceLotus {
        phase2: bool,
        unbroken_dr_bp: u32,
        death_boss_hp_bp: u32,
        death_boss_toughness: u16,
        death_team_energy_milli: u32,
    },
    AsInstigatorDestructionLotus {
        unbroken_dr_bp: u32,
        break_delay_bp: u32,
        broken_vuln_bp: u32,
        death_boss_hp_bp: u32,
        death_boss_toughness: u16,
        death_team_heal_bp: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct EnemyDotSpec {
    pub element: Element,
    pub scale: EnemyDotScale,
    pub base_chance_bp: u32,
    pub turns: u32,
    pub max_stacks: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct EnemyCounterSpec {
    pub element: Element,
    pub multiplier_bp: u32,
    pub sp_hit_milli: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EnemyDebuffKind {
    DefenseDown,
    Slow,
    Weaken,
    EffectResistanceDown,
    Vulnerability,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EnemyDotScale {
    Attack(u16),
    TargetMaxHp(u16),
    TargetMaxHpCapped { hp_bp: u16, attack_cap_bp: u16 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EnemyOnHit {
    Debuff {
        kind: EnemyDebuffKind,
        base_chance_bp: u32,
        magnitude_bp: u32,
        turns: u32,
    },
    ActionDelay {
        base_chance_bp: u32,
        delay_bp: u16,
    },
    Dot {
        element: Element,
        scale: EnemyDotScale,
        base_chance_bp: u32,
        turns: u32,
    },
    WindShearStacks {
        stacks: u8,
        scale: EnemyDotScale,
        base_chance_bp: u32,
        turns: u32,
        max_stacks: u8,
    },
    Reverberation {
        base_chance_bp: u32,
        turns: u32,
        shake_delay_bp: u16,
    },
    Freeze {
        base_chance_bp: u32,
        damage_multiplier_bp: u16,
        turns: u32,
    },
    Entanglement {
        base_chance_bp: u32,
        delay_bp: u16,
        damage_multiplier_bp: u16,
    },
    Imprisonment {
        base_chance_bp: u32,
        delay_bp: u16,
        slow_bp: u32,
    },
    Terrified {
        base_chance_bp: u32,
    },
    Outrage {
        base_chance_bp: u32,
        turns: u32,
    },
    DetonateMark {
        base_chance_bp: u32,
        multiplier_bp: u32,
        charges: u8,
        turns: u32,
    },
    DeepFreeze {
        base_chance_bp: u32,
        slow_per_stack_bp: u16,
        ice_res_down_per_stack_bp: u16,
        max_stacks: u8,
    },
    StrongReverberation {
        base_chance_bp: u32,
        delay_bp: u16,
        turns: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EnemySkillAction {
    SingleAttack {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    RepeatedSingleAttack {
        element: Element,
        hit_count: u8,
        per_hit_multiplier_bp: u32,
        per_hit_sp_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    SingleAttackPreferFrozen {
        element: Element,
        multiplier_bp: u32,
        frozen_bonus_bp: u32,
        sp_hit_milli: u32,
    },
    BlastAttack {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    AllAttack {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    BounceAttack {
        element: Element,
        primary_multiplier_bp: u32,
        primary_sp_hit_milli: u32,
        bounce_count: u8,
        bounce_multiplier_bp: u32,
        bounce_sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    HealAllEnemies {
        max_hp_ratio_bp: u32,
    },
    SelfBarrierAndSingleAttack {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    EnterEnhancedState {
        target_phase: u8,
        next_flag: u8,
    },
    SelfAttackBuff {
        attack_bonus_bp: u32,
    },
    LockSingleTarget {
        disable_extra_action: bool,
        gusto_charges: u8,
        end_turn: bool,
    },
    ClearLockAndSingleAttack {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    EnterCounterStance {
        counter: EnemyCounterSpec,
    },
    ClearCounterAndSingleAttack {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    SummonAllies {
        count: u8,
        grant_extra_action: bool,
        inherit_current_hp: bool,
        delay_ratios_bp: [u32; 2],
    },
    DirewolfChainsaw {
        element: Element,
        hit_count: u8,
        per_hit_multiplier_bp: u32,
        per_hit_sp_milli: u32,
        on_hit: EnemyOnHit,
    },
    SingleAttackMaxHpRatio {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
        restore_extra_action: bool,
    },
    SearingOverheat {
        attack_bonus_bp: u32,
        speed_bonus_micros: u64,
    },
    BlastAttackPreferDot {
        element: Element,
        preferred_dot: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
        clear_aux_flag: bool,
    },
    AllAttackDetonateDot {
        element: Element,
        dot_element: Element,
        multiplier_bp: u32,
        bonus_multiplier_bp: u32,
        sp_hit_milli: u32,
        bonus_sp_hit_milli: u32,
    },
    LockAllWithDot {
        dot_element: Element,
        disable_extra_action: bool,
    },
    AttackMultiLocked {
        element: Element,
        dot_element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        restore_extra_action: bool,
    },
    SingleAttackPreferNonStrongReverberation {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    EnvoySkyfall {
        element: Element,
        base_multiplier_bp: u32,
        bonus_multiplier_bp: u32,
        base_sp_hit_milli: u32,
        bonus_sp_hit_milli: u32,
    },
    SelfTempDamageBuff {
        damage_bonus_bp: u32,
        max_stacks: u8,
        turns: u32,
    },
    MaleficApeSlam {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        enter_weak_after: bool,
    },
    ClearWeakState,
    AllAttackRandomDebuff {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        debuff: EnemyOnHit,
        max_targets_gt2: usize,
        max_targets_le2: usize,
    },
    BlastAttackMoonRageDot {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        moon_rage_on_hit: EnemyOnHit,
    },
    SingleAttackScaledByAuxStacks {
        element: Element,
        base_multiplier_bp: u32,
        per_stack_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ChargeRecollection {
        layers: u8,
    },
    LiberationOfTheGoldenAge {
        element: Element,
        per_hit_multiplier_bp: u32,
        per_hit_sp_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    ApplyEdict {
        rule: EdictRule,
    },
    ChargeSkill,
    InflictPranaSiphon {
        base_chance_bp: u32,
        max_hp_reduction_bp: u32,
        turns: u32,
    },
    BlastAttackBonusVsFear {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        fear_bonus_multiplier_bp: u32,
        main_sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
    },
    StoveIgnite,
    AllAttackExitEnhanced {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
        restore_extra_action: bool,
    },
    KitchenMishap {
        self_damage_max_hp_bp: u32,
        teammate_damage_max_hp_bp: u32,
        self_defense_down_bp: u32,
    },
    LockRandomTargetForSplit,
    SplitDamageMultiLocked {
        element: Element,
        total_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    InflictRandomDot {
        single_target: bool,
        dot_a: EnemyDotSpec,
        dot_b: EnemyDotSpec,
        apply_both: bool,
        enter_dot_charge: bool,
    },
    DetonateAndClearAllAllyDots {
        ratio_bp: u16,
    },
    SingleAttackGainStack {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        stack_gain: u8,
        max_stacks: u8,
    },
    AllAttackGainStack {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        stack_gain: u8,
        max_stacks: u8,
    },
    SelfGainStack {
        stack_gain: u8,
        max_stacks: u8,
    },
    StackScaledBounceAttack {
        element: Element,
        base_hits: u8,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    InspireTeammate {
        attack_bonus_bp: u32,
        turns: u32,
    },
    LinkSupportingFire,
    SelfDestructBlast {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
    },
    BuffAllEnemiesAttack {
        attack_bonus_bp: u32,
        turns: u32,
    },
    SplitSingleAttackPostDot {
        element: Element,
        hit_multipliers_bp: [u32; 3],
        hit_sp_milli: [u32; 3],
        hit_count: u8,
        post_dot: Option<(EnemyDotSpec, u8)>,
    },
    InflictAlchemistMark,
    BlastAttackGainEnhancedDamage {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
        damage_bonus_bp: u32,
    },
    SplitSingleAttack {
        element: Element,
        splits_bp: [u16; 3],
        multiplier_bp: u32,
        sp_hit_milli: u32,
        clear_enhanced_after: bool,
        set_overheat_after: bool,
        on_final_hit: Option<EnemyOnHit>,
    },
    SplitBlastAttack {
        element: Element,
        splits_bp: [u16; 4],
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
    },
    LockTeamTarget {
        vulnerability_bp: u32,
    },
    ClearTeamLockAndSingleAttack {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ClearOverheat,
    StingHornAttack {
        element: Element,
        hit_count: u8,
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
    },
    FrigidStorm {
        element: Element,
        hit_ratios_bp: [u16; 5],
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
        on_hit: EnemyOnHit,
    },
    DevourSummonAndLock {
        attack_bonus_bp: u32,
    },
    DevourFailedSelfDefDown {
        defense_down_bp: u32,
    },
    FrigidCrush {
        element: Element,
        hit_count: u8,
        per_hit_multiplier_bp: u32,
        per_hit_sp_milli: u32,
        on_hit: EnemyOnHit,
    },
    SanctionDread {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: EnemyOnHit,
    },
    SanctionEnchainment {
        element: Element,
        hit_ratios_bp: [u16; 2],
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
        on_hit: EnemyOnHit,
    },
    SodaSingleToss {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        bounce_max_hp_bp: u32,
        def_down_chance_bp: u32,
        def_down_bp: u32,
        def_down_turns: u32,
    },
    SodaQuadBounce {
        element: Element,
        hit_count: u8,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        bounce_max_hp_bp: u32,
        def_down_chance_bp: u32,
        def_down_bp: u32,
        def_down_turns: u32,
    },
    ChargeWithToughnessLock,
    SingleAttackPreferAlienDream {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    InflictAlienDream {
        aoe: bool,
        base_chance_bp: u32,
        turns: u32,
        vuln_bp: u32,
        heal_ratio_bp: u16,
    },
    GrantSingleAllyEnergyRatio {
        max_energy_ratio_bp: u32,
    },
    AllAttackDrainEnergyRatio {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        drain_max_energy_ratio_bp: u32,
    },
    DomescreenSwitchToFright,
    WinderGoonChargeAlarm,
    WinderGoonWakeUpAdvance,
    WinderGoonPunch {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    PossessTeammateVanity {
        heal_ratio_bp: u32,
        break_vulnerability_bp: u32,
    },
    NoOp,
    AllTaunt {
        base_chance_bp: u32,
        turns: u32,
    },
    GrizzlyOverload {
        damage_bonus_bp: u32,
        turns: u32,
    },
    GrizzlySummon {
        count: u8,
    },
    SplitAllAttack {
        element: Element,
        hit_count: u8,
        per_hit_split_bp: u16,
        final_hit_split_bp: u16,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        end_turn: bool,
        clear_enhanced_after: bool,
    },
    SplitSingleTailAttack {
        element: Element,
        hit_count: u8,
        per_hit_split_bp: u16,
        final_hit_split_bp: u16,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ShapeShifterSummon {
        self_hp_cost_bp: u32,
        count: u8,
    },
    TeamLeaderSummon {
        grunt_a_delay_bp: u32,
        grunt_b_delay_bp: u32,
        damage_per_stack_bp: u32,
    },
    TeamLeaderAppraisal,
    LoyalGuard {
        punchline_gain: u32,
    },
    GoldenBloodPheasantPeck {
        element: Element,
        main_multiplier_bp: u32,
        main_sp_hit_milli: u32,
        assist_multiplier_bp: u32,
        assist_sp_hit_milli: u32,
    },
    GoldenBloodPheasantResonance,
    CivilianMechCharge,
    CivilianMechWindmillPunch {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        shake_chance_bp: u32,
        shake_delay_bp: u16,
        normal_punchline: u32,
    },
    SplitBlastWithCorrosion {
        element: Element,
        hit_ratios_bp: [u16; 4],
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    AllAttackWithCorrosion {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    SharedSplitAllAttack {
        element: Element,
        total_multiplier_bp: u32,
        sp_hit_milli: u32,
        reset_revenge: bool,
    },
    EnterStealth {
        vulnerability_bp: u32,
    },
    SingleAttackClearStealth {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    MirageChildBite {
        element: Element,
        base_multiplier_bp: u32,
        bonus_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    MirageChildCharge,
    BlastSelfDestructOutrage {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
        outrage_chance_bp: u32,
        outrage_turns: u32,
    },
    StrongmanCharge {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        unstable_chance_bp: u32,
        unstable_turns: u32,
        shake_delay_bp: u16,
    },
    ScholarPreach {
        speed_ratio_bp: u32,
        damage_bonus_bp: u32,
    },
    ShooterVolley {
        element: Element,
        hit_multiplier_bp: u32,
        repeat_bonus_multiplier_bp: u32,
        shielded_shots: u8,
        sp_hit_milli: u32,
    },
    ChoirHymn {
        bonus_layers: u8,
    },
    HarpyFastAction,
    SingleAttackWithCorrosion {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    BounceAttackWithCorrosion {
        element: Element,
        hit_multiplier_bp: u32,
        total_hits: u8,
        sp_hit_milli: u32,
    },
    DevourerAbsorbCorrosion {
        charge_max: u8,
    },
    DevourerSelfDefDown {
        def_down_bp: u32,
        turns: u32,
    },
    DevourerCharge,
    DevourerSurge {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hp_loss_ratio_bp: u32,
    },
    ClaymoreDeadLock {
        hp_ratio_bp: u32,
        dr_bp: u32,
        self_speed_bp: u32,
        target_speed_bp: u32,
        powerup_bp: u32,
        win_bonus_bp: u32,
    },
    ClaymoreDuelStrike {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ClaymoreFinisher {
        element: Element,
        multiplier_bp: u32,
        hit_splits_bp: &'static [u16],
        sp_hit_milli: u32,
    },
    GriffinSummonShadows {
        count: u8,
        hp_ratio_bp: u32,
        atk_ratio_bp: u32,
        death_hp_loss_bp: u32,
    },
    GriffinEclipseCharge,
    GriffinHeatDeath {
        element: Element,
        multiplier_bp: u32,
        hit_splits_bp: &'static [u16],
        sp_hit_milli: u32,
        rally_detonate_ratio_bp: u32,
    },
    UnicornGestation {
        summon_count: u8,
        dr_bp: u32,
    },
    UnicornParturition {
        summon_per_cast: u8,
        weak_hp_ratio_bp: u32,
        weak_def_down_bp: u32,
        weak_delay_bp: u32,
        self_hp_loss_bp: u32,
    },
    RockRebelSweep {
        from_right: bool,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    RockRebelCharge,
    RockRebelFinale {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    RockRebelHypeUp {
        speed_ratio_bp: u32,
        speed_turns: u32,
        friendly_fire_max_hp_bp: u32,
        friendly_fire_toughness: u16,
        stun_chance_bp: u32,
        stun_max_targets: usize,
        stun_turns: u32,
        punchline_gain: u32,
    },
    PeacockSweepColor {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    PeacockWaveColor {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    PeacockOverflowColor {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    SplitBlastFiveAttack {
        element: Element,
        splits_bp: [u16; 5],
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
    },
    DawnRangerShield,
    DawnRangerRetreat {
        own_element: Element,
        vuln_bp: u32,
        res_down_bp: i16,
        turns: u32,
    },
    XpEliteBounce {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        elation_chance_bp: u32,
        assist_ratio_bp: u32,
        basic_sp_chance_bp: u32,
    },
    XpEliteCharge,
    XpEliteSpiral {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        elation_delay_bp: u16,
        sp_drain: u8,
    },
    W5EaterBite {
        element: Element,
        multiplier_bp: u32,
        hit_splits_bp: [u32; 2],
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    W5EaterDevour {
        dirty_hp_ratio_bp: u32,
        steal_atk_ratio_bp: u32,
        steal_atk_cap: u32,
        max_count: u8,
        self_atk_buff_bp: u32,
        return_atk_ratio_bp: u32,
        return_atk_turns: u32,
    },
    W5EaterFeast {
        element: Element,
        multiplier_bp: u32,
        hits: u8,
        sp_hit_milli: u32,
    },
    W5SnakemanBreath {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        hits: u8,
        sp_hit_milli: u32,
        fossil_chance_bp: u32,
        fatigue_bp: u32,
        fossil_turns: u32,
    },
    W5SnakemanCharge,
    W5SnakemanCommunion {
        element: Element,
        multiplier_bp: u32,
        hits: u8,
        sp_hit_milli: u32,
        paralyze_turns: u32,
        energy_drain_milli: u32,
    },
    W4ClaymoreSummon {
        delay_ratios_bp: [u32; 4],
    },
    W4ClaymoreCharge {
        honor_layers: u8,
    },
    W4ClaymoreAnnihilate {
        element: Element,
        base_multiplier_bp: u32,
        per_honor_bonus_bp: u32,
        hits: u8,
        sp_hit_milli: u32,
        delay_bp: u16,
    },
    W5GuardianStrike {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    FormationBlast {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        from_right: bool,
    },
    ClaymoreEnterCharge,
    ClaymoreSharedBloodbath {
        element: Element,
        base_total_multiplier_bp: u32,
        per_summon_multiplier_bp: u32,
        max_sacrificed_summons: u8,
        vuln_total_bp: u32,
        vuln_turns: u32,
        sp_hit_milli: u32,
    },
    SummonClaymoreSoldiers,
    GriffinDawnSweep {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        summon_delays_bp: [u32; 4],
    },
    GriffinLockTarget,
    GriffinPraiseAquila {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    UnicornCrescentSweep {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    UnicornLockTargets,
    UnicornFullMoon {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    MantaDefResDownAll {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        chance_bp: u32,
        def_down_bp: u32,
        all_res_down_bp: u32,
        turns: u32,
    },
    MantaSeaGift {
        threshold_reduction: u8,
        transfer_ratio_bp: u32,
        virus_turns: u32,
        virus_trigger_ratio_bp: u32,
    },
    MantaWaveEmbrace {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        transfer_ratio_bp: u32,
        virus_turns: u32,
        virus_trigger_ratio_bp: u32,
    },
    SerpentCoiledCharge {
        stacks: u8,
        delay_ratio_bp: u32,
    },
    SerpentSinbloodVortex {
        element: Element,
        base_multiplier_bp: u32,
        per_stack_multiplier_bp: u32,
        sp_hit_milli: u32,
        corrosion_transfer_bp: u32,
        corrosion_heal_bp: u32,
        corrosion_strongth_bp: u32,
    },
    MirrorMemeCopy {
        elite_chance_bp: u32,
    },
    MirrorMemeMimicAttack,
    CocoliaChillingSpikes {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    CocoliaSummonIceEdges,
    CocoliaCharge {
        damage_bonus_bp: u32,
    },
    CocoliaPunishment {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    GepardSummonAndLock {
        lock_turns: u32,
    },
    GepardBarrierAllTeammates,
    GepardFrigidWaterfall {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    BronyaRedeployTeammate,
    BronyaSummonGuards,
    SvarogSummonArm,
    SvarogBombardment {
        element: Element,
        hit_count: u8,
        per_hit_multiplier_bp: u32,
        per_hit_sp_milli: u32,
        def_down_chance_bp: u32,
        def_down_bp: u32,
        def_down_turns: u32,
    },
    SvarogArmCapture {
        max_hp_ratio_bp: u32,
        sp_hit_milli: u32,
    },
    SvarogArmSqueeze {
        max_hp_ratio_bp: u32,
        sp_hit_milli: u32,
    },
    SvarogArmOverload,
    SvarogArmSelfDestruct {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    SvarogArmWait,
    KafkaSingleShock {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        shock_chance_bp: u32,
        shock_turns: u32,
        shock_dot_bp: u16,
    },
    KafkaBlastShockSpread {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        shock_turns: u32,
        shock_dot_bp: u16,
    },
    KafkaAoEDetonate {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    KafkaSpiritWhisper {
        chance_bp: u32,
        turns: u32,
        damage_ratio_bp: u32,
        sp_hit_milli: u32,
    },
    YanqingSummonSwords {
        speed_bonus_micros: u64,
        break_hp_loss_bp: u32,
    },
    YanqingCharge,
    XuanluSummonTwig {
        enemy_id: &'static str,
        delay_ratio_bp: u32,
    },
    XuanluDefenseLock {
        def_bonus_bp: u32,
        turns: u32,
    },
    XuanluFlamboyantGore {
        base_multiplier_bp: u32,
        per_minion_bonus_bp: u32,
        sp_hit_milli: u32,
    },
    XuanluYellowTwigBuff {
        attack_bp: u32,
        turns: u32,
    },
    XuanluYellowTwigCounter,
    XuanluFruitTwigGrow {
        is_final: bool,
    },
    HoolayDevastation {
        ally_delay_bp: u32,
        enemy_delay_bp: u32,
        ally_multiplier_bp: u32,
        enemy_multiplier_bp: u32,
    },
    TrueStingDetonateWindShear {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    TrueStingBreed,
    TrueStingSwarmOnslaught {
        main_multiplier_bp: u32,
        sp_hit_milli: u32,
        wind_shear_bp: u16,
        wind_shear_turns: u32,
        wind_shear_max_stacks: u8,
        minion_multiplier_bp: u32,
        minion_sp_hit_milli: u32,
        rally_minions: bool,
    },
    StarcrusherRadiantVenom {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        entangle_chance_bp: u32,
        entangle_delay_bp: u16,
        entangle_dot_bp: u16,
    },
    StarcrusherCarapace {
        is_phase2: bool,
        dr_bp: u32,
        next_turn_delay_ratio_bp: u32,
    },
    SamSingleAttack {
        element: Element,
        multiplier_bp: u32,
        extra_per_sting_bp: u32,
        sp_hit_milli: u32,
    },
    SamBlastAttack {
        element: Element,
        main_multiplier_bp: u32,
        adj_multiplier_bp: u32,
        extra_per_sting_bp: u32,
        sp_hit_milli: u32,
    },
    SamGeneReplication {
        speed_ratio_bp: u32,
        predator_break_bp: u32,
        summon_count: u8,
        predator_turns: u32,
    },
    SamSwarmApocalypse {
        element: Element,
        multiplier_bp: u32,
        extra_per_sting_bp: u32,
        sp_hit_milli: u32,
    },
    SamPrimalHunger {
        speed_flat_micros: u64,
        turns: u32,
    },
    SamStingAttack {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        wind_shear_bp: u16,
        wind_shear_turns: u32,
    },
    SundayCharge {
        next_is_phase2: bool,
    },
    SundayChorusDance {
        echo_multiplier_bp: u32,
        failed: bool,
    },
    SundayTempest {
        main_multiplier_bp: u32,
        echo_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    SundayInTheLight {
        shield_max_hp_bp: u32,
        dmg_bonus_bp: u32,
        dr_bp: u32,
    },
    SundayWordCharge,
    SundayWordUnleash {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ArgentiSummonStatues {
        count: u8,
    },
    ArgentiSoulfree,
    ArgentiHonoredBuff {
        dmg_per_stack_bp: u32,
        normal_stacks: u8,
        soulfreed_stacks: u8,
    },
    ArgentiSpeartipAttack {
        normal_multiplier_bp: u32,
        soulfreed_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ArgentiShieldBarrier,
    AventurineBounce {
        element: Element,
        multiplier_bp: u32,
        phase1_hits: u8,
        phase2_hits: u8,
        sp_hit_milli: u32,
    },
    AventurinePointsFountain {
        element: Element,
        multiplier_bp: u32,
        energy_drain_milli: u32,
    },
    AventurineGambleSingle,
    AventurineGambleAll {
        next_turn_delay_ratio_bp: u32,
    },
    AventurineWinnerTakesAll {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        imprison_chance_bp: u32,
        imprison_delay_bp: u16,
    },
    ZandarPotentialRealize {
        damage_bp: u32,
        heal_bp: u32,
    },
    ZandarAntinomy {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        target_count: u8,
        duration_turns: u8,
        ult_hp_loss_bp: u32,
    },
    ZandarSwitchToPhase2,
    ZandarDefragOptimize {
        law_hp_loss_bp: u32,
    },
    ZandarFirstCause {
        element: Element,
        base_total_multiplier_bp: u32,
        per_stack_bonus_bp: u32,
        sp_hit_milli: u32,
        entangle_chance_bp: u32,
        entangle_delay_bp: u16,
        entangle_dmg_bp: u32,
        entangle_turns: u32,
    },
    JudgeOfOblivionBite {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        shield_self_toughness: u16,
        corrosion_transfer_bp: u32,
        corrosion_heal_bp: u32,
        corrosion_strongth_bp: u32,
    },
    JudgeOfOblivionSummon {
        summon_count: u8,
        death_toughness: u16,
    },
    JudgeOfOblivionGaze {
        speed_bonus_bp: u32,
        duration_turns: u8,
    },
    JudgeOfOblivionPincers {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        corrosion_transfer_bp: u32,
        corrosion_heal_bp: u32,
        corrosion_strongth_bp: u32,
    },
    JudgeOfOblivionIndict,
    JudgeOfOblivionBehead {
        element: Element,
        prime_multiplier_bp: u32,
        other_multiplier_bp: u32,
        sp_hit_milli: u32,
        sin_blood_dot_ratio_bp: u32,
    },
    ApoliHuntMark {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        decay_threshold: u8,
        phantom_turns: u8,
    },
    ApoliHungerRoar {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ApoliMacroEcosystem {
        dmg_bonus_bp: u32,
        dmg_turns: u32,
        heal_ratio_bp: u32,
        max_stacks: u8,
    },
    ApoliAllInMe {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hp_drain_bp: u32,
    },
    ApoliPhase1Ritual,
    ApoliSproutStrike {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        decay_threshold: u8,
        phantom_turns: u8,
        hp_drain_bp: u32,
    },
    ApoliSproutFeedforward {
        heal_ratio_bp: u32,
        dmg_bonus_bp: u32,
        dmg_turns: u32,
        max_stacks: u8,
    },
    GuijiFarceAoe {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    GuijiMockingGaze {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    GuijiSetupPunchline {
        total_stacks: u8,
        sp_hit_milli: u32,
    },
    GuijiDetonatePunchline {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        stun_chance_bp: u32,
        hp_drain_bp: u32,
    },
    GuijiFateGamble,
    GuijiExistenceOrb {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        stun_chance_bp: u32,
    },
    GuijiShowtimeUltimate {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hp_drain_bp: u32,
    },
    GuijiComedianStrike {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    AsFeixiaoSingleStrike {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        weaken_chance_bp: u32,
        weaken_bp: u32,
        weaken_turns: u32,
    },
    AsFeixiaoEnhanceResonate {
        delay_ratio_bp: u32,
    },
    AsFeixiaoChargeAllParts {
        delay_ratio_bp: u32,
    },
    AsFeixiaoTempestUltimate {
        element: Element,
        base_multiplier_bp: u32,
        per_part_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    AsFeixiaoWolfCurse {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    AsFeixiaoPartAttack {
        part_kind: u8,
        element: Element,
        normal_mult_bp: u32,
        resonant_mult_bp: u32,
        blast: bool,
        sp_hit_milli: u32,
    },
    AsInstigatorSummonLotuses {
        phase2: bool,
    },
    AsInstigatorSingleDelayTrigger {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        delay_bp: u16,
        trigger_destruction: bool,
    },
    AsInstigatorFormShiftAoe {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        next_form: u8,
    },
    AsInstigatorPhase2AllDelayTrigger {
        element: Element,
        multiplier_bp: u32,
        delay_bp: u16,
    },
    AsInstigatorLockAllies,
    AsInstigatorCalamityUltimate {
        element: Element,
        low_mult_bp: u32,
        high_mult_bp: u32,
        sp_hit_milli: u32,
    },
    AsInstigatorAbundanceDrain {
        energy_drain_milli: u32,
        phase2: bool,
    },
    AsInstigatorDestructionPrana {
        prana_bp: u32,
        prana_turns: u32,
        base_chance_bp: u32,
        sp_hit_milli: u32,
    },
    SingleSplitAttack {
        element: Element,
        multiplier_bp: u32,
        splits: &'static [u16],
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    BlastSplitAttack {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        splits: &'static [u16],
        sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    AllSplitAttack {
        element: Element,
        multiplier_bp: u32,
        splits: &'static [u16],
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    },
    DeathSharpEulogy {
        damage_bonus_bp: u32,
        turns: u32,
    },
    DeathFadingLight,
    DeathEnterNightfall,
    DeathWateryGrave,
    DeathTombIdle,
    SamEnterSecondaryCombustion,
    SamCombustionBlastAttack {
        element: Element,
        normal_main_bp: u32,
        normal_adj_bp: u32,
        enhanced_main_bp: u32,
        enhanced_adj_bp: u32,
        sp_hit_milli: u32,
    },
    SamSupernovaOverload {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        burn_multiplier_bp: u16,
        burn_turns: u32,
        burn_chance_bp: u32,
    },
    AquilaP1SweepAttack {
        base_bp: u32,
        temp_scale_bp: u32,
        temp_add: u32,
        sp_hit_milli: u32,
    },
    AquilaP1AoeAttack {
        base_bp: u32,
        temp_scale_bp: u32,
        temp_add: u32,
        delay_bp: u16,
        repair_both: bool,
        sp_hit_milli: u32,
    },
    AquilaP1ChargeHelium {
        initial_helium: u8,
    },
    AquilaP1UnleashHelium {
        base_bp: u32,
        sp_hit_milli: u32,
    },
    AquilaP2SweepAttack {
        base_bp: u32,
        thunder_add: u8,
        sp_hit_milli: u32,
    },
    AquilaP2AoeAttack {
        base_bp: u32,
        thunder_add: u8,
        repair_both: bool,
        sp_hit_milli: u32,
    },
    AquilaP2ChargeIonized {
        thunder_add: u8,
    },
    AquilaP2UnleashThunder {
        base_bp: u32,
        max_consume: u8,
        sp_hit_milli: u32,
    },
    AquilaP3SingleCorrupt {
        base_bp: u32,
        corruption: u32,
        sp_hit_milli: u32,
    },
    AquilaP3SharedAoe {
        base_bp: u32,
        sp_hit_milli: u32,
    },
    AquilaP3ChargeDarkTide,
    AquilaP3UnleashDarkTide {
        base_bp: u32,
        corruption: u32,
        sp_hit_milli: u32,
    },
    AquilaPartIdle,
    AquilaCrowAction {
        single_bp: u32,
        sp_hit_milli: u32,
        temp_add: u32,
        thunder_add: u8,
    },
    FlameReaverSummonBlast {
        main_bp: u32,
        adj_bp: u32,
        hp_cost_bp: u32,
        sp_hit_milli: u32,
    },
    FlameReaverSummonAoe {
        multiplier_bp: u32,
        hp_cost_bp: u32,
        sp_hit_milli: u32,
    },
    FlameReaverPrepareCoSacrifice,
    FlameReaverCoSacrificeAbsorb {
        sp_hit_milli: u32,
    },
    FlameReaverP1Finisher {
        final_bp: u32,
        per_stack_bp: u32,
        sp_hit_milli: u32,
    },
    FlameReaverP2Charge {
        calamity_gain: u8,
        hp_cost_bp: u32,
    },
    FlameReaverP2Finisher {
        base_bp: u32,
        per_stack_bp: u32,
        sp_hit_milli: u32,
    },
    FlameReaverVesselIdle,
    AntiCreatorAttack {
        element: Element,
        aoe: bool,
        use_part_locked: bool,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hate_gain_bp: u32,
        energy_drain_ratio_bp: u32,
        time_lock_value: u8,
        time_lock_advance_step: u8,
        clear_part_charge: u8,
    },
    AntiCreatorSkill07Charge,
    AntiCreatorSkill08Unleash {
        multiplier_bp: u32,
        sp_hit_milli: u32,
        hate_gain_bp: u32,
        energy_drain_ratio_bp: u32,
        time_lock_value: u8,
        time_lock_advance_step: u8,
    },
    AntiCreatorPartAttack {
        element: Element,
        mode: u8,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        hate_gain_bp: u32,
        delay_bp: u16,
        sp_drain: u8,
    },
    AntiCreatorPartCharge {
        is_logos: bool,
        lock_count: u8,
    },
    AntiCreatorPartRecover,
    IrontombFallOfErudition,
    NikadorCalamity {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        titan_layers: u8,
    },
    NikadorSplitJudgment {
        element: Element,
        total_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxDecaySingle {
        multiplier_bp: u32,
        decay_max_hp_bp: u32,
        hp_threshold_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxDecaySplitAoe {
        total_multiplier_bp: u32,
        decay_max_hp_bp: u32,
        hp_threshold_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxDecayRandomThree {
        decay_max_hp_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxEmpowerArms {
        advance_bp: u16,
        turns: u8,
    },
    PolluxEnterFragrance {
        leave_hp_ratio_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxDeathDesiresMore {
        base_decay_bp: u32,
        slumber_bonus_decay_bp: u32,
        slumber_delay_bp: u16,
        entangle_chance_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxArmBasic {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    PolluxArmEmpoweredBlast {
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        decay_max_hp_bp: u32,
        hp_threshold_bp: u32,
        sp_hit_milli: u32,
    },
    SparkleConOpenPk {
        main_dr_bp: u32,
    },
    SparkleConPushStream {
        advance_bp: u16,
        dmg_boost_bp: u32,
        turns: u32,
    },
    SparkleConOutputNodeAct {
        is_ally_node: bool,
    },
    PomPomKingSteamWash {
        dmg_boost_bp: u32,
        stacks: u8,
        dr_bp: u32,
    },
    PomPomKingAoEPunchline {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        punchline: u32,
    },
    PomPomKingSoapBubbles {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        punchline: u32,
        labor_turns: u8,
    },
    PomPomKingPrepareDuty,
    PomPomKingSaturatedClean {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        punchline: u32,
    },
    MurataPainterEmberSingle {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    MurataPainterInfernoSingle {
        multiplier_bp: u32,
        inferno_turns: u8,
        inferno_chance_bp: u32,
        sp_hit_milli: u32,
    },
    MurataPainterInfernoDual {
        multiplier_bp: u32,
        inferno_turns: u8,
        inferno_chance_bp: u32,
        sp_hit_milli: u32,
    },
    MurataPainterSummonEnhance {
        hp_per_stack_bp: u32,
        dmg_per_stack_bp: u32,
        death_boss_hp_bp: u32,
        death_sp_gain: u8,
    },
    MurataPainterSkyTowerAoe {
        multiplier_bp: u32,
        inferno_turns: u8,
        inferno_chance_bp: u32,
        sp_hit_milli: u32,
    },
    EvilLotusSpikeSingle {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    EvilLotusDrainAoe {
        drain_max_hp_bp: u32,
        boss_heal_max_hp_bp: u32,
        sp_hit_milli: u32,
    },
    EvilLotusScatterPetals {
        multiplier_bp: u32,
        puppet_threshold: u8,
        init_stacks: u8,
        turn_start_stacks: u8,
        target_count: u8,
        crit_punchline_chance_bp: u32,
        severance_crit_dmg_bp: u32,
        severance_turns: u32,
        puppet_turns: u8,
        sp_hit_milli: u32,
    },
    EvilLotusCharge,
    EvilLotusEmbraceAoe {
        multiplier_bp: u32,
        puppet_turns: u8,
        sp_hit_milli: u32,
    },
    EvilLotusBudBloom,
    AsDoomsdayCoreRecover,
    AsDoomsdayRightHandAttack {
        multiplier_bp: u32,
        sp_hit_milli: u32,
        enchant_count: u8,
    },
    AsDoomsdayLeftHandAttack {
        multiplier_bp: u32,
        sp_hit_milli: u32,
        inflict_enchant: bool,
    },
    AsDoomsdayEngineBuff {
        target_right: bool,
        target_left: bool,
    },
    AsDoomsdayEngineCurse,
    AsDoomsdayEngineSingle {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    AsDoomsdayEngineCharge,
    AsDoomsdayEngineAoe {
        multiplier_bp: u32,
        sp_hit_milli: u32,
        inflict_curse: bool,
    },
    AsStarcrusherRadiantVenom {
        multiplier_bp: u32,
        sp_hit_milli: u32,
        entangle_delay_bp: u16,
        entangle_dot_bp: u16,
    },
    AsStarcrusherCannibalism {
        growth_atk_bp: u32,
    },
    AsStarcrusherNestCharge {
        eggs_gain: u8,
        next_turn_delay_ratio_bp: u32,
    },
    AsStarcrusherCollapseAoe {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    AsStarcrusherGnawAttack {
        multiplier_bp: u32,
        sp_hit_milli: u32,
        entangle_delay_bp: u16,
        entangle_dot_bp: u16,
    },
    AsStarcrusherLesserCharge,
    AsStarcrusherLesserDetonate {
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
        outrage_turns: u32,
    },
    AsCocoliaSingleWithExtra {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        freeze_chance_bp: u32,
        freeze_turns: u32,
        freeze_dot_bp: u16,
        imprison_chance_bp: u32,
        imprison_delay_bp: u16,
        imprison_slow_bp: u16,
    },
    AsCocoliaSummonIceEdges,
    AsCocoliaShatterBlast {
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    AsCocoliaCharge {
        damage_bonus_bp: u32,
    },
    AsCocoliaUltimateAoe {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    AsCocoliaGepardGuard {
        shield_ratio_bp: u32,
    },
    AsCocoliaGepardCounter {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    AsCocoliaIceEdgeAoe {
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    AsKafkaWhisperOfDead {
        element: Element,
        single_multiplier_bp: u32,
        shocked_aoe_multiplier_bp: u32,
        sp_hit_milli: u32,
        shock_chance_bp: u32,
        shock_turns: u32,
        shock_dot_bp: u16,
    },
    AsKafkaPsychSuggestion {
        turns: u32,
        damage_ratio_bp: u32,
        chance_bp: u32,
    },
    AsImmortalRejuvenate {
        heal_boss_max_hp_bp: u32,
    },
    AsHoolaySoloDuel {
        element: Element,
        multiplier_bp: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EliteAiKind {
    IceOutOfSpace,
    BlazeOutOfSpace,
    VoidrangerTrampler,
    SilvermaneLieutenant,
    AutomatonDirewolf,
    AutomatonGrizzly,
    SearingProwler,
    Stormbringer,
    AurumatonSpectralEnvoy,
    MaleficApe,
    DisciplesShapeShifter,
    DecayingShadow,
    GuardianShadow,
    TheAscended,
    HowlingCasket,
    BeyondOvercooked,
    PastConfinedAndCaged,
    PresentInebriatedInRevelry,
    ShellOfFadedRage,
    SeniorStaffTeamLeader,
    Vagrant,
    SilvermaneCannoneer,
    MaskOfNoThought,
    MaraStruckSoldier,
    InternalAlchemist,
    MaraStruckWarden,
    ImaginaryWeaver,
    VoidrangerDistorter,
    VoidrangerEliminator,
    FrigidProwler,
    AurumatonGatekeeper,
    SweetGorilla,
    TomorrowInHarmoniousChords,
    MrDomescreen,
    WinderGoon,
    InsatiableVanity,
    WoodenLupus,
    LoyalHound,
    GoldenBloodPheasant,
    CivilianMech,
    BlackTideAxe,
    BlackTideScholar,
    MirageChild,
    LesserSting,
    Scholar,
    Choir,
    Harpy,
    BlackTideDevourer,
    BlackTideClaymore,
    BlackSunGriffin,
    HurricaneMother,
    RockRebel,
    PalettePeacock,
    DawnRanger,
    XpElite0203,
    W5Eater,
    W5Snakeman,
    W4Claymore04,
    W5Guardian,
    StrifeClaymore,
    SunGriffin,
    MoonUnicorn,
    LadyOfCrashingWaves,
    GoldenBloodSerpent,
    MirrorMeme,
    Cocolia,
    Gepard,
    Bronya,
    Svarog,
    SvarogArm,
    KafkaBoss,
    YanqingBoss,
    XuanluBoss,
    XuanluYellowTwig,
    XuanluFruitTwig,
    HoolayBoss,
    TrueStingBoss,
    StarcrusherSwarmKing,
    SamSwarmBoss,
    SundayBoss,
    ArgentiBoss,
    AventurineBoss,
    DeathMemeBoss,
    DeathTomb,
    SamBoss,
    AquilaBoss,
    AquilaPart,
    AquilaCrow,
    FlameReaverBoss,
    FlameReaverVessel,
    AntiCreatorCore,
    AntiCreatorPartMythos,
    AntiCreatorPartLogos,
    IrontombPhantom,
    NikadorBoss,
    PolluxBoss,
    PolluxArm,
    ZandarBoss,
    JudgeOfOblivionBoss,
    SparkleConBoss,
    SparkleConOutputNode,
    SparkleConAssistant,
    PomPomKingBoss,
    PomPomKingEnemyNanny,
    MurataPainterBoss,
    EvilLotusBoss,
    EvilLotusBud,
    ApoliBoss,
    GuijiBoss,
    AsDoomsdayCore,
    AsDoomsdayRightHand,
    AsDoomsdayEngine,
    AsDoomsdayLeftHand,
    AsStarcrusherBoss,
    AsStarcrusherGnawSting,
    AsStarcrusherLesserSting,
    AsCocoliaBoss,
    AsCocoliaGepard,
    AsCocoliaIceEdge,
    AsKafkaBoss,
    AsImmortalBoss,
    AsHoolayBoss,
    AsFeixiaoBoss,
    AsInstigatorBoss,
}

#[derive(Clone, Debug)]
pub(super) struct EnemySkillPlan {
    #[allow(dead_code)]
    pub id: String,
    pub action: EnemySkillAction,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(dead_code)]
pub(super) struct CooldownDecision {
    pub skill_index: usize,
    pub weight_bp: u32,
    pub initial_cd: u16,
    pub cd: u16,
}

#[derive(Clone, Debug)]
pub(super) enum EnemyActionSelector {
    Sequence(Vec<usize>),
    #[allow(dead_code)]
    CooldownWeighted(Vec<CooldownDecision>),
    Elite(EliteAiKind),
}

#[derive(Clone, Debug)]
pub(super) struct OfficialEnemyKit {
    #[allow(dead_code)]
    pub enemy_id: String,
    pub rank_tier: u8,
    pub max_toughness: u16,
    pub weakness: [bool; Element::COUNT],
    pub initial_delay_ratio_bp: u32,
    pub actions_per_turn: u8,
    pub starts_dormant: bool,
    pub prefers_team_target_lock: bool,
    pub summon_specs: Vec<String>,
    pub passive: EnemyPassiveKind,
    pub debuff_resist_bp: Vec<(String, u32)>,
    pub selector: EnemyActionSelector,
    pub skills: Vec<EnemySkillPlan>,
}

impl OfficialEnemyKit {
    pub fn max_boss_phases(&self) -> u8 {
        match self.selector {
            EnemyActionSelector::Elite(
                EliteAiKind::SundayBoss
                | EliteAiKind::AquilaBoss
                | EliteAiKind::AntiCreatorCore
                | EliteAiKind::GuijiBoss,
            ) => 3,
            EnemyActionSelector::Elite(
                EliteAiKind::SamSwarmBoss | EliteAiKind::IrontombPhantom | EliteAiKind::ZandarBoss,
            ) => 1,
            _ if self.enemy_id == "3024020" => 1,
            _ if self.rank_tier >= 3 => 2,
            _ => 1,
        }
    }

    #[expect(clippy::too_many_lines)]
    pub fn init_runtime_state(&self) -> EnemyRuntimeState {
        let skill_cooldowns = match &self.selector {
            EnemyActionSelector::Sequence(_) => Vec::new(),
            EnemyActionSelector::Elite(EliteAiKind::Vagrant) => vec![0],
            EnemyActionSelector::Elite(EliteAiKind::SilvermaneCannoneer) => vec![1],
            EnemyActionSelector::Elite(_) => Vec::new(),
            EnemyActionSelector::CooldownWeighted(decisions) => decisions
                .iter()
                .map(|decision| decision.initial_cd)
                .collect(),
        };
        let initial_phase = if matches!(
            self.selector,
            EnemyActionSelector::Elite(EliteAiKind::Stormbringer)
        ) {
            3
        } else {
            1
        };
        let initial_flag = match self.selector {
            EnemyActionSelector::Elite(
                EliteAiKind::MrDomescreen | EliteAiKind::PolluxBoss | EliteAiKind::AsInstigatorBoss,
            ) => 0,
            EnemyActionSelector::Elite(EliteAiKind::WoodenLupus | EliteAiKind::Bronya) => 2,
            _ => 1,
        };
        let initial_aux_counter = match self.selector {
            EnemyActionSelector::Elite(EliteAiKind::Gepard) => 1,
            _ => 0,
        };
        let initial_aux_flag = matches!(
            self.selector,
            EnemyActionSelector::Elite(EliteAiKind::SvarogArm)
        );
        let initial_extra_action_enabled = self.actions_per_turn >= 2
            && !matches!(
                self.selector,
                EnemyActionSelector::Elite(
                    EliteAiKind::WinderGoon
                        | EliteAiKind::AurumatonGatekeeper
                        | EliteAiKind::PalettePeacock
                        | EliteAiKind::SamBoss
                        | EliteAiKind::ApoliBoss
                        | EliteAiKind::AsFeixiaoBoss
                )
            );
        let (initial_enhanced_state, initial_enhanced_damage_bonus_bp, initial_damage_reduction_bp) =
            match self.passive {
                EnemyPassiveKind::Safeguard {
                    damage_reduction_bp,
                    ..
                } => (false, 0, damage_reduction_bp),
                EnemyPassiveKind::CurseOfKnowledge {
                    damage_bonus_bp,
                    damage_reduction_bp,
                    ..
                } => (true, damage_bonus_bp, damage_reduction_bp),
                EnemyPassiveKind::FlameReaverBoss {
                    dr_per_stack_bp,
                    initial_dr_stacks,
                    ..
                } => (
                    false,
                    0,
                    dr_per_stack_bp.saturating_mul(u32::from(initial_dr_stacks)),
                ),
                EnemyPassiveKind::WarArmor { dr_bp, .. }
                | EnemyPassiveKind::NikadorBoss { dr_bp, .. } => (false, 0, dr_bp),
                EnemyPassiveKind::PolluxBoss { init_dr_bp, .. }
                | EnemyPassiveKind::PolluxArmSharedHp { init_dr_bp } => (false, 0, init_dr_bp),
                EnemyPassiveKind::JudgeOfOblivionPassive { unbroken_dr_bp, .. }
                | EnemyPassiveKind::AsFeixiaoShadowGeneral { unbroken_dr_bp, .. }
                | EnemyPassiveKind::AsInstigatorPhantylia { unbroken_dr_bp, .. }
                | EnemyPassiveKind::AsInstigatorAbundanceLotus { unbroken_dr_bp, .. }
                | EnemyPassiveKind::AsInstigatorDestructionLotus { unbroken_dr_bp, .. } => {
                    (false, 0, unbroken_dr_bp)
                }
                EnemyPassiveKind::AsDoomsdayCore { unbroken_dr_bp, .. }
                | EnemyPassiveKind::AsStarcrusherBoss { unbroken_dr_bp, .. }
                | EnemyPassiveKind::AsCocoliaBoss { unbroken_dr_bp, .. } => {
                    (false, 0, unbroken_dr_bp)
                }
                EnemyPassiveKind::AsDoomsdayPart {
                    has_safeguard: true,
                    unbroken_dr_bp,
                    ..
                } => (false, 0, unbroken_dr_bp),
                EnemyPassiveKind::AsKafkaDominator {
                    steadfast_dr_bp, ..
                }
                | EnemyPassiveKind::AsImmortalDeer {
                    steadfast_dr_bp, ..
                }
                | EnemyPassiveKind::AsHoolayAlpha {
                    steadfast_dr_bp, ..
                } => (false, 0, steadfast_dr_bp),
                _ => (false, 0, 0),
            };
        let (war_armor_layers, war_armor_base_max) = match self.passive {
            EnemyPassiveKind::WarArmor { max_layers, .. }
            | EnemyPassiveKind::NikadorBoss { max_layers, .. } => (max_layers, max_layers),
            _ => (0, 0),
        };
        let incoming_direct_reduction_bp = match self.passive {
            EnemyPassiveKind::DecayingShadowVeil {
                direct_damage_reduction_bp,
            } => direct_damage_reduction_bp,
            _ => 0,
        };
        let mut dispellable_buffs = Vec::new();
        match self.passive {
            EnemyPassiveKind::MaraRebirth { .. } => {
                dispellable_buffs.push(EnemyBuffKind::Rebirth);
            }
            EnemyPassiveKind::MaraWrath => {
                dispellable_buffs.push(EnemyBuffKind::ValkyrieWrath);
            }
            _ => {}
        }
        let initial_gold_blood_dot_ratio_bp = match self.passive {
            EnemyPassiveKind::GoldenBloodHound { dot_ratio_bp } => dot_ratio_bp,
            _ => 0,
        };
        let (initial_all_res_bonus_bp, initial_min_toughness_one) = match self.passive {
            EnemyPassiveKind::PalettePeacock {
                all_res_bonus_bp, ..
            } => (all_res_bonus_bp, true),
            _ => (0, false),
        };
        EnemyRuntimeState {
            sequence_cursor: 0,
            locked_target: None,
            multi_locked_targets: Vec::new(),
            skill_cooldowns,
            barrier_active: false,
            ai_phase: initial_phase,
            ai_flag: initial_flag,
            boss_phase: 1,
            attack_bonus_bp: 0,
            enhanced_damage_bonus_bp: initial_enhanced_damage_bonus_bp,
            speed_bonus_micros: 0,
            speed_ratio_bonus_bp: 0,
            damage_reduction_bp: initial_damage_reduction_bp,
            incoming_vulnerability_bp: 0,
            incoming_direct_reduction_bp,
            temp_attack_stacks: 0,
            temp_attack_per_stack_bp: 0,
            temp_attack_expires_after_turn: 0,
            temp_damage_stacks: 0,
            temp_damage_per_stack_bp: 0,
            temp_damage_expires_after_turn: 0,
            dispellable_buffs,
            supported_by: Vec::new(),
            counter_stance: false,
            counter_attack: None,
            enhanced_state: initial_enhanced_state,
            moon_rage: false,
            deathrattle_triggered: false,
            revived_in_current_hit: false,
            last_hit_attack_index: 0,
            extra_action_enabled: initial_extra_action_enabled,
            aux_counter: initial_aux_counter,
            aux_flag: initial_aux_flag,
            dormant_summon: self.starts_dormant,
            summon_owner: None,
            toughness_locked: matches!(
                self.passive,
                EnemyPassiveKind::AventurineDice
                    | EnemyPassiveKind::SamSecondaryCombustion { .. }
                    | EnemyPassiveKind::AsHoolayAlpha { .. }
            ),
            vanity_crown: None,
            vanity_attack_damage: 0,
            performance_points: 0,
            performance_point_damage_bp: 0,
            performance_point_transferred: false,
            guarded_by: None,
            guard_triggered_in_attack: false,
            gold_blood_dot_ratio_bp: initial_gold_blood_dot_ratio_bp,
            limao_attack_damage: 0,
            limao_killer: None,
            stealth: false,
            stealth_break_vuln_pending_clear: false,
            action_suspended: matches!(
                self.passive,
                EnemyPassiveKind::AventurineDice
                    | EnemyPassiveKind::AquilaPart { .. }
                    | EnemyPassiveKind::FlameReaverVessel { .. }
            ),
            command_mark_cd: 0,
            war_armor_layers,
            war_armor_base_max,
            war_armor_halo_bonus: 0,
            war_armor_halo_active: false,
            war_armor_broken_this_attack: false,
            harpy_skill_used: false,
            deadlock_target: None,
            deadlock_hp_remaining: 0,
            deadlock_dr_bp: 0,
            deadlock_powerup_bp: 0,
            deadlock_win_bonus_bp: 0,
            shadow_archer: false,
            max_hp_scale_bp: match self.passive {
                EnemyPassiveKind::AntiCreatorCore {
                    phase1_hp_ratio_bp, ..
                } => phase1_hp_ratio_bp,
                _ => 0,
            },
            attack_scale_bp: 0,
            shadow_death_hp_loss_bp: 0,
            unicorn_summon_count: 0,
            temp_vulnerability_bp: 0,
            temp_vulnerability_expires_after_turn: 0,
            temp_element_res_delta_bp: [0; Element::COUNT],
            temp_element_res_expires_after_turn: 0,
            all_res_bonus_bp: initial_all_res_bonus_bp,
            dynamic_weaknesses: [false; Element::COUNT],
            dynamic_res_delta_bp: [0; Element::COUNT],
            min_toughness_one: initial_min_toughness_one,
            control_immune: matches!(
                self.passive,
                EnemyPassiveKind::AquilaBoss { .. }
                    | EnemyPassiveKind::AquilaPart { .. }
                    | EnemyPassiveKind::FlameReaverVessel { .. }
                    | EnemyPassiveKind::AsFeixiaoShadowGeneral { .. }
                    | EnemyPassiveKind::AsFeixiaoPart { .. }
                    | EnemyPassiveKind::AsInstigatorPhantylia { .. }
                    | EnemyPassiveKind::AsInstigatorAbundanceLotus { .. }
                    | EnemyPassiveKind::AsInstigatorDestructionLotus { .. }
            ),
            peacock_colorful: false,
            peacock_pigments: Vec::new(),
            peacock_hit_by_elation: false,
            rock_rebel_dizzy_caster: None,
            ranger_hit_this_attack: false,
            ranger_special_this_attack: false,
            eater_devour: None,
            beacon_honor_layers: 0,
            beacon_max_honor_layers: 0,
            beacon_in_skill04: false,
            beacon_enhanced_dr_bp: 0,
            serpent_retaliated_this_turn: Vec::new(),
            next_turn_delay_ratio_bp: None,
            svarog_captured_ally: None,
            svarog_arm_summon_cd: 0,
            mirror_copied_element: None,
            mirror_copied_multiplier_bp: 0,
            mirror_copied_sp_milli: 0,
            mirror_copied_blast: false,
            temp_defense_bonus_bp: 0,
            temp_defense_expires_after_turn: 0,
            kafka_pursuit_charges: match self.passive {
                EnemyPassiveKind::KafkaPursuit {
                    max_triggers_per_turn,
                    ..
                } => max_triggers_per_turn,
                EnemyPassiveKind::AsKafkaDominator { .. } => 1,
                _ => 0,
            },
            yanqing_sword_formation_active: false,
            yanqing_sword_secret_weakness: None,
            xuanlu_turn_flag: 1,
            xuanlu_can_use_ultra: false,
            hoolay_bloodlust: 0,
            hoolay_summon_cd: 0,
            rapid_evolution: false,
            sam_erosion_pool: 0,
            sam_break_vuln_active: false,
            toughness_layers_remaining: match self.passive {
                EnemyPassiveKind::SundayChoir { p12_layers, .. } => p12_layers,
                EnemyPassiveKind::JudgeOfOblivionPassive { stance_layers, .. }
                | EnemyPassiveKind::AsImmortalDeer { stance_layers, .. } => stance_layers,
                EnemyPassiveKind::AsStarcrusherBoss { stance_layers, .. } => stance_layers,
                _ => 0,
            },
            layer_max_toughness: match self.passive {
                EnemyPassiveKind::SundayChoir { .. }
                | EnemyPassiveKind::JudgeOfOblivionPassive { .. }
                | EnemyPassiveKind::AsStarcrusherBoss { .. }
                | EnemyPassiveKind::AsImmortalDeer { .. } => self.max_toughness,
                _ => 0,
            },
            sunday_time_pause_active: false,
            sunday_time_pause_counter: 0,
            attack_def_ignore_bp: 0,
            aventurine_gamble_active: false,
            aventurine_gamble_phase2: false,
            aventurine_boss_score: 0,
            aventurine_gamble_scores: Vec::new(),
            aventurine_no_gambling_allies: Vec::new(),
            aventurine_gamble_losers: Vec::new(),
            death_sunset_active: false,
            death_sunset_stacks: 0,
            death_nightfall_active: false,
            death_nightfall_locked: [None, None],
            death_used_eulogy_in_cycle: false,
            death_end_turn_after_action: false,
            death_tomb_captive: None,
            death_tomb_pips: match self.passive {
                EnemyPassiveKind::DeathTomb { max_pips, .. } => max_pips,
                _ => 0,
            },
            death_tomb_attack_index_hit: 0,
            sam_molten_energy: 0,
            sam_exit_vuln_bp: 0,
            aquila_temperature: 0,
            aquila_helium_flash: 0,
            aquila_thunder_dark: 0,
            aquila_thunder_light: 0,
            aquila_ionized: false,
            aquila_black_tide_sync: 0,
            aquila_part_disabled: false,
            aquila_last_hit_attack_index: 0,
            flame_reaver_skill_flag: 1,
            flame_reaver_dr_stacks: match self.passive {
                EnemyPassiveKind::FlameReaverBoss {
                    initial_dr_stacks, ..
                } => initial_dr_stacks,
                _ => 0,
            },
            flame_reaver_calamity_stacks: 0,
            flame_reaver_agony_pool: 0,
            flame_reaver_vessel_skill: 0,
            flame_reaver_vessel_hp_cost: 0,
            flame_reaver_co_sacrifice: false,
            anti_creator_hate_bp: 0,
            anti_creator_part_broken: false,
            anti_creator_part00_charge: false,
            anti_creator_part01_charge: false,
            anti_creator_skill07_charging: false,
            anti_creator_part_locked_targets: Vec::new(),
            irontomb_linked_to_core: false,
            irontomb_chaos_tier: 0,
            nikador_titan_body_layers: 0,
            nikador_glory_clear_pending: false,
            nikador_titan_imprison_this_action: false,
            pollux_blood_pool_bp: 0,
            pollux_fragrance_active: false,
            pollux_delay_immune: false,
            pollux_part_strong_turns: 0,
            pollux_arm_empowered_turns: 0,
            zandar_phase2: false,
            zandar_phase1_spawn_count: 0,
            zandar_phase2_defeat_count: 0,
            zandar_skill16_count: 1,
            zandar_form_switch_stacks: 0,
            zandar_observed_memosprite_gen: 0,
            zandar_in_fast_action_turn: false,
            zandar_law_punishment_bp: 0,
            zandar_law_source: None,
            judge_of_oblivion_charge01_turns: 0,
            judge_of_oblivion_charge01_target: None,
            judge_of_oblivion_attack_flag: 0,
            judge_of_oblivion_next_attack_flag: 1,
            judge_of_oblivion_charge02_active: false,
            judge_of_oblivion_charge02_target: None,
            judge_of_oblivion_marked_targets: Vec::new(),
            judge_of_oblivion_broken_vuln_active: false,
            judge_of_oblivion_execution_owner: None,
            sparkle_con_pk_active: false,
            sparkle_con_pk_opened_in_phase: false,
            sparkle_con_duelist: None,
            sparkle_con_ally_popularity: 0,
            sparkle_con_enemy_popularity_drop: 0,
            sparkle_con_retained_dr_bp: 0,
            pom_pom_king_steam_active: false,
            pom_pom_king_antibacterial_stacks: 0,
            pom_pom_king_charged: false,
            pom_pom_king_ally_nanny_active: false,
            pom_pom_king_ally_nanny_charge: 0,
            murata_painter_enhance_stacks: 0,
            murata_painter_enhance_hp_bp: 0,
            murata_painter_enhance_dmg_bp: 0,
            murata_painter_enhance_death_boss_hp_bp: 0,
            murata_painter_enhance_death_sp: 0,
            evil_lotus_smile_stacks: 0,
            evil_lotus_smile_dmg_bp: 0,
            evil_lotus_defeat_counter: 0,
            apoli_barrier_hp: 0,
            apoli_barrier_max: 0,
            apoli_barrier_triggered_phase: 0,
            apoli_gluttonous_eyes: 0,
            apoli_instability_charges: 0,
            guiji_charged: false,
            as_doomsday_enhance_level: 0,
            as_doomsday_charged: false,
            as_doomsday_broken_vuln_active: false,
            as_starcrusher_eggs: 0,
            as_starcrusher_charged: false,
            as_starcrusher_broken_vuln_active: false,
            as_starcrusher_growth_stacks: 0,
            as_starcrusher_growth_atk_bp: 0,
            as_cocolia_broken_vuln_active: false,
            as_cocolia_charged: false,
            as_cocolia_charge_dmg_bp: 0,
            as_cocolia_suppressed_weaknesses: [false; Element::COUNT],
            as_cocolia_gepard_guard_active: false,
            as_cocolia_phase2_imaginary: false,
            as_kafka_ai_flag_wait: 1,
            as_kafka_steadfast_broken: false,
            as_kafka_summon_frenzy: false,
            as_kafka_summon_madness: false,
            as_immortal_steadfast_broken: false,
            as_immortal_ultra_charge: 0,
            as_immortal_can_use_ultra: false,
            as_immortal_lieutenant: false,
            as_immortal_summon_cursor: 0,
            as_hoolay_steadfast_broken: false,
            as_hoolay_bloodthirst: 0,
            as_hoolay_fury: 0,
            as_hoolay_duel_ally: None,
            as_hoolay_summon_cursor: 0,
            as_feixiao_broken_vuln_active: false,
            as_feixiao_skill09_prepare: matches!(
                self.passive,
                EnemyPassiveKind::AsFeixiaoShadowGeneral { .. }
            ),
            as_feixiao_charging: false,
            as_feixiao_resonance_cursor: 0,
            as_feixiao_part_resonant: false,
            as_instigator_broken_vuln_active: false,
            as_instigator_form: 1,
            as_instigator_summon_times: 0,
            as_instigator_lotus_charge: false,
            as_instigator_lotus_dr_bp: 0,
            as_instigator_lotus_broken_vuln_active: false,
        }
    }

    pub fn select_next_skill(
        &self,
        state: &mut EnemyRuntimeState,
        ctx: EnemySelectContext,
        rng: &mut Rng,
    ) -> Option<usize> {
        match &self.selector {
            EnemyActionSelector::Sequence(sequence) => {
                if sequence.is_empty() {
                    return None;
                }
                let index = sequence[state.sequence_cursor % sequence.len()];
                state.sequence_cursor = state.sequence_cursor.wrapping_add(1);
                Some(index)
            }
            EnemyActionSelector::CooldownWeighted(decisions) => {
                if decisions.is_empty() {
                    return None;
                }
                if state.skill_cooldowns.len() != decisions.len() {
                    state.skill_cooldowns = decisions
                        .iter()
                        .map(|decision| decision.initial_cd)
                        .collect();
                }
                let chosen = decisions
                    .iter()
                    .enumerate()
                    .filter(|(slot, _)| state.skill_cooldowns[*slot] == 0)
                    .max_by(|(left_slot, left), (right_slot, right)| {
                        left.weight_bp
                            .cmp(&right.weight_bp)
                            .then_with(|| right_slot.cmp(left_slot))
                    })
                    .map(|(slot, _)| slot);
                for cd in &mut state.skill_cooldowns {
                    *cd = cd.saturating_sub(1);
                }
                let slot = chosen?;
                state.skill_cooldowns[slot] = decisions[slot].cd;
                Some(decisions[slot].skill_index)
            }
            EnemyActionSelector::Elite(kind) => select_elite_skill(*kind, state, ctx, rng),
        }
    }

    pub fn debuff_resist_for(&self, key: &str) -> u32 {
        self.debuff_resist_bp
            .iter()
            .find_map(|(entry_key, bp)| (entry_key == key).then_some(*bp))
            .unwrap_or(0)
    }
}

fn choose_guardian_edict(
    ctx: EnemySelectContext,
    rng: &mut Rng,
    ban_attack_chance_bp: u64,
    ban_basic_chance_bp: u64,
) -> usize {
    if ctx.living_teammates > 0 && rng.below(10_000) < ban_attack_chance_bp {
        return 2; // Skill03 宁静禁令 (BanAttackCaster)
    }
    if ctx.skill_points <= 2 {
        return 4; // Skill05 缄默禁令 (BanSkill)
    }
    if rng.below(10_000) < ban_basic_chance_bp {
        3 // Skill04 缴械禁令 (BanBasic)
    } else {
        4 // Skill05 缄默禁令 (BanSkill)
    }
}

#[expect(clippy::too_many_lines)]
fn select_elite_skill(
    kind: EliteAiKind,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match kind {
        EliteAiKind::IceOutOfSpace => match (state.ai_phase, state.ai_flag) {
            (1, 1) => {
                state.ai_flag = 2;
                Some(0) // Skill01 叹息之寒
            }
            (1, _) => {
                state.ai_flag = 3;
                Some(1) // Skill02 汲取霜晶 (sets phase=2)
            }
            (_, 3) => {
                state.ai_flag = 1;
                Some(2) // Skill03 永冬之雨
            }
            _ => {
                state.ai_flag = 3;
                Some(0) // Skill01 叹息之寒 (enhanced, prefers frozen)
            }
        },
        EliteAiKind::BlazeOutOfSpace => match (state.ai_phase, state.ai_flag) {
            (1, 1) => {
                state.ai_flag = 2;
                Some(0) // Skill01 咆哮之火
            }
            (1, _) => {
                state.ai_flag = 1;
                Some(1) // Skill03 汲取炎华 (sets phase=2)
            }
            (_, 1) => {
                state.ai_flag = 2;
                Some(2) // Skill05 净炎之雨
            }
            _ => {
                state.ai_flag = 1;
                Some(3) // Skill07 熔聚
            }
        },
        EliteAiKind::VoidrangerTrampler => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(1) // Skill02 侵略的铁蹄
            }
            2 => {
                state.ai_flag = 3;
                Some(3) // Skill04 螺旋的弓矢 (lock)
            }
            3 => {
                state.ai_flag = 4;
                if state.locked_target.is_some() {
                    Some(4) // Skill05 强弩的终结
                } else {
                    Some(1) // Skill02 fallback if broken before firing
                }
            }
            4 => {
                state.ai_flag = 5;
                Some(2) // Skill03 战争的践踏 (blast)
            }
            5 => {
                state.ai_flag = 6;
                Some(0) // Skill01 虚实的投影
            }
            _ => {
                state.ai_flag = 1;
                Some(2) // Skill03 战争的践踏 (blast)
            }
        },
        EliteAiKind::SilvermaneLieutenant => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 突击
            }
            2 => {
                if ctx.living_teammates <= 3 {
                    state.ai_flag = 3;
                    Some(3) // Skill08 增援 (summon + extra action)
                } else {
                    state.ai_flag = 4;
                    Some(2) // Skill07 盾反 (field full at 5 enemies)
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(2) // Skill07 盾反
            }
            _ => {
                state.ai_flag = 1;
                Some(1) // Skill06 穿刺 (clears counter stance)
            }
        },
        // 1013010 自动机兵•灰熊: AIFlag 1:Skill01->2, 2:Skill05(summon)->3, 3:Skill04(Taunt)->4 (disable OneMorePerTurn),
        // 4:Skill02(Overload, ends turn)->5, 5:Skill03(Annihilation, ends turn)->1 (restore OneMorePerTurn)
        EliteAiKind::AutomatonGrizzly => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                state.extra_action_enabled = true;
                Some(0) // Skill01 破坏指令
            }
            2 => {
                state.ai_flag = 3;
                state.extra_action_enabled = true;
                Some(4) // Skill05 爆裂指令
            }
            3 => {
                state.ai_flag = 4;
                state.extra_action_enabled = false;
                Some(3) // Skill04 愤怒指令
            }
            4 => {
                state.ai_flag = 5;
                state.extra_action_enabled = false;
                Some(1) // Skill02 过载指令
            }
            _ => {
                state.ai_flag = 1;
                state.extra_action_enabled = true;
                Some(2) // Skill03 剿灭指令
            }
        },
        // 2023010 「药王秘传」炼形者: Action 1 (OneMore) always Skill01 (震击); Action 2 advances W2_Abomi04_00_AICounter:
        // 1->2 Skill04(召遣), 2->3 Skill03(劫雷), 3->4 Skill02(霆罚), 4->5 Skill03, 5->6 Skill04, 6->7 Skill02, 7->6 Skill03
        EliteAiKind::DisciplesShapeShifter => {
            if ctx.has_more_actions {
                return Some(0); // Skill01 震击
            }
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(3) // Skill04 召遣
                }
                2 => {
                    state.ai_flag = 3;
                    Some(2) // Skill03 劫雷
                }
                3 => {
                    state.ai_flag = 4;
                    Some(1) // Skill02 霆罚
                }
                4 => {
                    state.ai_flag = 5;
                    Some(2) // Skill03 劫雷
                }
                5 => {
                    state.ai_flag = 6;
                    Some(3) // Skill04 召遣
                }
                6 => {
                    state.ai_flag = 7;
                    Some(1) // Skill02 霆罚
                }
                _ => {
                    state.ai_flag = 6;
                    Some(2) // Skill03 劫雷
                }
            }
        }
        // 8033010 资深员工•组长: 2 actions/turn. AIFlag 1:S1->2; 2:(OneMore? S1: (teammates<=3? S5:S6)->3);
        // 3:S4->4; 4:(OneMore? S1: S2->5); 5:S3->6; 6:(OneMore? S1: (teammates<=3? S5:S6)->7);
        // 7:S4->8; 8:(OneMore? S1: S6->1); break<=5 -> 9:(teammates<=3? S5:S6)->4; break>5 -> 10:S1->6
        EliteAiKind::SeniorStaffTeamLeader => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 处分
            }
            2 => {
                if ctx.has_more_actions {
                    Some(0) // Skill01 处分
                } else {
                    state.ai_flag = 3;
                    if ctx.living_teammates <= 3 {
                        Some(4) // Skill05 团建
                    } else {
                        Some(5) // Skill06 降本增效
                    }
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(3) // Skill04 720度考核
            }
            4 => {
                if ctx.has_more_actions {
                    Some(0) // Skill01 处分
                } else {
                    state.ai_flag = 5;
                    Some(1) // Skill02 培训中…
                }
            }
            5 => {
                state.ai_flag = 6;
                Some(2) // Skill03 企业文化冲击
            }
            6 => {
                if ctx.has_more_actions {
                    Some(0) // Skill01 处分
                } else {
                    state.ai_flag = 7;
                    if ctx.living_teammates <= 3 {
                        Some(4) // Skill05 团建
                    } else {
                        Some(5) // Skill06 降本增效
                    }
                }
            }
            7 => {
                state.ai_flag = 8;
                Some(3) // Skill04 720度考核
            }
            8 => {
                if ctx.has_more_actions {
                    Some(0) // Skill01 处分
                } else {
                    state.ai_flag = 1;
                    Some(5) // Skill06 降本增效
                }
            }
            9 => {
                state.ai_flag = 4;
                if ctx.living_teammates <= 3 {
                    Some(4) // Skill05 团建
                } else {
                    Some(5) // Skill06 降本增效
                }
            }
            10 => {
                state.ai_flag = 6;
                Some(0) // Skill01 处分
            }
            _ => {
                state.ai_flag = 2;
                Some(0)
            }
        },
        // 1013020 自动机兵•齿狼: InsertFlag -> Skill11; else 1:Skill09 -> 2:Skill07(if !OneMore else Skill09) -> 3:Skill06
        EliteAiKind::AutomatonDirewolf => {
            if state.aux_flag {
                state.aux_flag = false;
                return Some(3); // Skill11 解体拆除 (max HP ratio)
            }
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(2) // Skill09 解体指令
                }
                2 => {
                    if ctx.has_more_actions {
                        Some(2) // Skill09 if OneMore still active
                    } else {
                        state.ai_flag = 3;
                        Some(1) // Skill07 目标锁定 (disables extra action next turn)
                    }
                }
                _ => {
                    state.ai_flag = 1;
                    Some(0) // Skill06 砍伐指令 (chainsaw + unshielded Skill11 trigger)
                }
            }
        }
        // 1023010 炽燃徘徊者: 1:Skill06 -> 2:Skill07 -> 3:(if !Burning && !CD: Skill01; else if Burning: Skill02->4; else Skill07->4) -> 4:(if !Burning && !CD: Skill01; else Skill06->3)
        EliteAiKind::SearingProwler => {
            if matches!(state.ai_flag, 3 | 4) && !state.enhanced_state && !state.aux_flag {
                return Some(2); // Skill01 高温运转 (+20% ATK, +100 SPD)
            }
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(0) // Skill06 赤红刀锋
                }
                2 => {
                    state.ai_flag = 3;
                    Some(1) // Skill07 燃焰斩击 (prefers Burned)
                }
                3 => {
                    state.ai_flag = 4;
                    if state.enhanced_state {
                        Some(3) // Skill02 飞舞烬火 (AoE + Burn detonation)
                    } else {
                        Some(1) // Skill07 fallback while Burning_CD active
                    }
                }
                _ => {
                    state.ai_flag = 3;
                    Some(0) // Skill06 赤红刀锋
                }
            }
        }
        // 8003050 兴风者: (ai_phase=Counter1, ai_flag=Counter2), starts at (3,1)
        EliteAiKind::Stormbringer => match (state.ai_phase, state.ai_flag) {
            (3, 1) => {
                state.ai_phase = 4;
                state.ai_flag = 1;
                Some(1) // Skill03 踏风而行 (Blast + Wind Shear)
            }
            (4, 1) => {
                if ctx.has_more_actions {
                    Some(1) // Skill03 踏风而行
                } else {
                    state.ai_phase = 5;
                    state.ai_flag = 2;
                    Some(2) // Skill04 拈风张弩 (Lock Wind Sheared + disable OneMore)
                }
            }
            (5, 2) => {
                state.ai_phase = 1;
                state.ai_flag = 3;
                Some(3) // Skill05/06 风落暴矢 (AoE locked Wind Shear targets, restore OneMore)
            }
            (1, 3) => {
                state.ai_phase = 11;
                state.ai_flag = 3;
                Some(0) // Skill01 巡风光陨
            }
            (11, 3) => {
                state.ai_phase = 4;
                state.ai_flag = 1;
                if ctx.has_more_actions {
                    Some(1) // Skill03 踏风而行
                } else {
                    Some(0) // Skill01 巡风光陨
                }
            }
            _ => {
                state.ai_phase = 4;
                state.ai_flag = 1;
                Some(1)
            }
        },
        // 2013020 金人勾魂使: armed Skill04 (score 0.75) > normal 1:Skill01 -> 2:Skill02 -> 3:Skill02 -> 4:Skill03
        EliteAiKind::AurumatonSpectralEnvoy => {
            if state.aux_flag {
                return Some(3); // Skill04/Skill06 天坠
            }
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(0) // Skill01 剖判
                }
                2 => {
                    state.ai_flag = 3;
                    Some(1) // Skill02 镇魂 (prefers non-StrongReverberation)
                }
                3 => {
                    state.ai_flag = 4;
                    Some(1) // Skill02 镇魂
                }
                _ => {
                    state.ai_flag = 1;
                    Some(2) // Skill03 转阴阳 (AoE Reverberation)
                }
            }
        }
        // 2023020 丰饶灵兽•长右: 1:Skill04(end) -> 2:Skill03 -> 3:Skill01(end) -> 4:Skill03 -> 5:Skill01(end) -> 6:Skill03 -> 7:Skill02(end+Weak) -> 8:Skill05
        EliteAiKind::MaleficApe => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(3) // Skill04 怒啸 (3 Gusto charges + lock + end turn)
            }
            2 | 4 | 6 => {
                state.ai_flag += 1;
                Some(2) // Skill03 奋威 (+20% DMG buff, continues to slam)
            }
            3 | 5 => {
                state.ai_flag += 1;
                Some(0) // Skill01 猱击 (slam locked target, end turn)
            }
            7 => {
                state.ai_flag = 8;
                Some(1) // Skill02 猱击 (final slam + enter Weak, end turn)
            }
            _ => {
                state.ai_flag = 1;
                Some(4) // Skill05 (clear Weak, continues to Skill04)
            }
        },
        // 8003040 蚕食者之影: 1/2:Skill02 -> 3:Skill03 -> 4:Skill05(9 layers) -> 5:Skill04/06(liberation) -> 6:Skill03 -> 1
        EliteAiKind::DecayingShadow => match state.ai_flag {
            1 | 2 => {
                state.ai_flag = 3;
                Some(0) // Skill02 流年金刺
            }
            3 => {
                state.ai_flag = 4;
                Some(1) // Skill03 流年谴罚 (2 hits)
            }
            4 => {
                state.ai_flag = 5;
                Some(2) // Skill05 黄金年代的绸缪 (9 layers)
            }
            5 => {
                state.ai_flag = 6;
                Some(3) // Skill04/Skill06 黄金年代的解放
            }
            _ => {
                state.ai_flag = 1;
                Some(1) // Skill03 流年谴罚
            }
        },
        // 8003030 守护者之影: 1:Skill01 -> 2:(Edict or Blast) -> 3:(Edict or Single) -> 4/5:(HP<=35% upgrades) -> 6:Skill06(8-hit Bounce)
        EliteAiKind::GuardianShadow => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 追忆闪电
            }
            2 => {
                if ctx.has_active_edict {
                    state.ai_flag = 3;
                    Some(1) // Skill02 谴罚闪电
                } else if ctx.has_more_actions {
                    state.ai_flag = 4;
                    Some(choose_guardian_edict(ctx, rng, 6_000, 7_000))
                } else {
                    state.ai_flag = 3;
                    Some(choose_guardian_edict(ctx, rng, 6_000, 6_000))
                }
            }
            3 => {
                state.ai_flag = 4;
                if ctx.has_active_edict {
                    Some(0) // Skill01 追忆闪电
                } else {
                    Some(choose_guardian_edict(ctx, rng, 3_000, 7_000))
                }
            }
            4 => {
                if !state.aux_flag {
                    if ctx.has_more_actions {
                        state.ai_flag = 6;
                        Some(0) // Skill01
                    } else {
                        state.ai_flag = 5;
                        Some(1) // Skill02
                    }
                } else if ctx.has_more_actions {
                    state.ai_flag = 6;
                    Some(1) // Skill02
                } else {
                    state.ai_flag = 5;
                    Some(5) // Skill06
                }
            }
            5 => {
                state.ai_flag = 6;
                if !state.aux_flag {
                    Some(0) // Skill01
                } else {
                    Some(1) // Skill02
                }
            }
            _ => {
                state.ai_flag = 1;
                Some(5) // Skill06 谴罚雷暴
            }
        },
        // 2023030 承露天人: 1:Skill03 -> 2:Skill02 -> 3:Skill01(5-hit Bounce) -> 4:(if OneMore: Skill03 else Skill04 Charge) -> 5:Skill05(Prana Siphon) -> 6:Skill03
        EliteAiKind::TheAscended => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(2) // Skill03 若木棘
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 导引巽风
            }
            3 => {
                state.ai_flag = 4;
                Some(0) // Skill01 若木化生仪祷
            }
            4 => {
                if ctx.has_more_actions {
                    Some(2) // Skill03 若木棘
                } else {
                    state.ai_flag = 5;
                    Some(3) // Skill04 玄气咒厌法 (Charge)
                }
            }
            5 => {
                state.ai_flag = 6;
                Some(4) // Skill05 玄气噬身 (AoE Prana Siphon)
            }
            _ => {
                state.ai_flag = if ctx.has_more_actions { 2 } else { 1 };
                Some(2) // Skill03 若木棘
            }
        },
        // 2033010 咆哮灵柩: Phase 1 (Normal, 2 actions): 1:Skill01 <-> 2:Skill02; Phase 2 (Moon Rage, 1 action): 4:Skill04 <-> 5:Skill05
        EliteAiKind::HowlingCasket => {
            if state.ai_phase == 2 {
                match state.ai_flag {
                    4 => {
                        state.ai_flag = 5;
                        Some(2) // Skill04 合成狼毒 (AoE + Terrified)
                    }
                    _ => {
                        state.ai_flag = 4;
                        Some(3) // Skill05 杀戮算法 (Blast + bonus vs Fear/Terrified)
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill01 仿生利爪
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(1) // Skill02 电震咆哮
                    }
                }
            }
        }
        // 3003010 惊梦剧团的十七分熟: 1:Skill01 -> 2:Skill02 -> 3:Skill02 -> 4:Skill01; 6:Skill05(Mishap)->1, 7:Skill06(Ignite)->8, 8:Skill04(AoE)->1
        EliteAiKind::BeyondOvercooked => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 大力颠勺
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 旋风翻锅
            }
            3 => {
                state.ai_flag = 4;
                Some(1) // Skill02 旋风翻锅
            }
            4 => {
                state.ai_flag = 1;
                Some(0) // Skill01 大力颠勺
            }
            5 => {
                state.ai_flag = 7;
                Some(1) // Skill02 旋风翻锅
            }
            6 => {
                state.ai_flag = 1;
                Some(4) // Skill05 厨房事故
            }
            7 => {
                state.ai_flag = 8;
                Some(2) // Skill06 点燃炉灶
            }
            8 => {
                state.ai_flag = 1;
                Some(3) // Skill04 烈焰爆炒
            }
            _ => {
                state.ai_flag = 2;
                Some(0)
            }
        },
        // 3003030 「身陷樊笼的往昔」: 1:Skill01 -> 2:Skill03 -> 3:Skill03 -> 4:(OneMore? Skill03: Skill04->5) -> 5:Skill05 -> 6:Skill01->1; 7(break):Skill03->6
        EliteAiKind::PastConfinedAndCaged => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 鞭伤除净恶
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill03 责打入人心
            }
            3 => {
                state.ai_flag = 4;
                Some(1) // Skill03 责打入人心
            }
            4 => {
                if ctx.has_more_actions {
                    Some(1) // Skill03 while OneMore still active
                } else {
                    state.ai_flag = 5;
                    Some(2) // Skill04 使者带锁链
                }
            }
            5 => {
                state.ai_flag = 6;
                Some(3) // Skill05 笼中传福音
            }
            6 => {
                state.ai_flag = 1;
                Some(0) // Skill01 鞭伤除净恶
            }
            7 => {
                state.ai_flag = 6;
                Some(1) // Skill03 recovery after break
            }
            _ => {
                state.ai_flag = 2;
                Some(0)
            }
        },
        // 3003050 「醉于盛会的此刻」: 1:Skill02 -> 2:(OneMore? Skill02 : any_dot? Skill04->3 : Skill01->1) -> 3:Skill05->4 -> 4:Skill01->1; 7:Skill02->6 -> 6:Skill01->1
        EliteAiKind::PresentInebriatedInRevelry => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(1) // Skill02 为你摆设筵席
            }
            2 => {
                if ctx.has_more_actions {
                    Some(1) // Skill02 while OneMore still active
                } else if ctx.any_ally_has_dot {
                    state.ai_flag = 3;
                    Some(2) // Skill04 使你福杯满溢
                } else {
                    state.ai_flag = 1;
                    Some(0) // Skill01 为你倾流宝血
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(3) // Skill05 为你洗去一切罪
            }
            4 | 6 => {
                state.ai_flag = 1;
                Some(0) // Skill01 为你倾流宝血
            }
            7 => {
                state.ai_flag = 6;
                Some(1) // Skill02 recovery after break or cleanse
            }
            _ => {
                state.ai_flag = 2;
                Some(1)
            }
        },
        // 3013010 忆域迷因「狂怒褪去之壳」: Action 1 (OneMore): 1:Skill01->2, 2:Skill06->3, 3:Skill04->1; Action 2 (!OneMore): Skill07
        EliteAiKind::ShellOfFadedRage => {
            if !ctx.has_more_actions {
                return Some(3); // Skill07 痛恶如刺剔骨
            }
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(0) // Skill01 怀恨礼 (+1 无明火)
                }
                2 => {
                    state.ai_flag = 3;
                    Some(1) // Skill06 宿怨如浪翻涌 (+1 无明火)
                }
                _ => {
                    state.ai_flag = 1;
                    Some(2) // Skill04 怒叱如雷轰鸣 (+3 无明火)
                }
            }
        }
        // 1002020 流浪者: Skill02 (鼓舞, InitialCD=1 -> 0, CD=2 -> 1) when an eligible non-1002020 unbuffed teammate exists; else Skill01 (铲击)
        EliteAiKind::Vagrant => {
            let ready = state.skill_cooldowns.first().copied().unwrap_or(0) == 0;
            if let Some(cd) = state.skill_cooldowns.first_mut() {
                *cd = cd.saturating_sub(1);
            }
            if ready && ctx.has_vagrant_inspire_target {
                if let Some(cd) = state.skill_cooldowns.first_mut() {
                    *cd = 1;
                }
                Some(1) // Skill02 鼓舞
            } else {
                Some(0) // Skill01 铲击
            }
        }
        // 1002030 银鬃炮手: if self is supported -> Skill01 (0.5); else Skill02 (InitialCD=2 -> 1, CD=2 -> 1) when unsupported teammate exists (0.2 > 0.1); else Skill01
        EliteAiKind::SilvermaneCannoneer => {
            let ready = state.skill_cooldowns.first().copied().unwrap_or(1) == 0;
            if let Some(cd) = state.skill_cooldowns.first_mut() {
                *cd = cd.saturating_sub(1);
            }
            if state.supported_by.is_empty() && ready && ctx.has_unsupported_teammate {
                if let Some(cd) = state.skill_cooldowns.first_mut() {
                    *cd = 1;
                }
                Some(1) // Skill02 掩护支援
            } else {
                Some(0) // Skill01 炮击
            }
        }
        // 8001030 无想面具: flag 1 -> (alone ? Skill01 : Skill02) & flag=2; flag 2 -> Skill01 & flag=1
        EliteAiKind::MaskOfNoThought => {
            if state.ai_flag == 1 {
                state.ai_flag = 2;
                if ctx.living_teammates == 0 {
                    Some(0) // Skill01 虹彩光束
                } else {
                    Some(1) // Skill02 聚焦充能
                }
            } else {
                state.ai_flag = 1;
                Some(0) // Skill01 虹彩光束
            }
        }
        // 2022010 魔阴身士卒: if has Rebirth -> Skill01 (梢杀), else Skill02 (梢杀)
        EliteAiKind::MaraStruckSoldier => {
            if state.has_rebirth() {
                Some(0)
            } else {
                Some(1)
            }
        }
        // 2022020 「药王秘传」内丹士: if AttackCount < 2 && unmarked living party target exists -> Skill01 (种丹); else Skill02 (役雷)
        EliteAiKind::InternalAlchemist => {
            if state.aux_counter < 2 && ctx.has_unmarked_party_target {
                Some(0) // Skill01 种丹
            } else {
                Some(1) // Skill02 役雷
            }
        }
        // 2022110 魔阴武弁: if has 嗔恚 -> Skill02 (锯恶•斩), else Skill01 (锯恶•斫)
        EliteAiKind::MaraStruckWarden => {
            if state.has_valkyrie_wrath() {
                Some(1) // Skill02 锯恶•斩
            } else {
                Some(0) // Skill01 锯恶•斫
            }
        }
        // 8002010 虚数织叶者: AIFlag 1 -> Skill03 (set 2); AIFlag 2 -> set 1, if 后手 -> Skill02 else Skill01
        EliteAiKind::ImaginaryWeaver => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(2) // Skill03 颂歌震荡 (Blast + 后手 +100% DMG)
            }
            _ => {
                state.ai_flag = 1;
                if state.enhanced_state {
                    Some(1) // Skill02 颂歌爆发 (3-hit boosted Single, clears 后手)
                } else {
                    Some(0) // Skill01 颂歌光束 (unboosted fallback)
                }
            }
        },
        // 8012020 虚卒•篡改者: Lock team target iff teammates>=1 && living_allies>1 && no ally locked; else Skill02
        EliteAiKind::VoidrangerDistorter => {
            if ctx.living_teammates >= 1 && ctx.living_allies > 1 && !ctx.any_ally_team_locked {
                Some(0) // Skill01 虚无命意 (team TargetLock + 10% Vulnerability)
            } else {
                Some(1) // Skill02 无影虚击 (500% Quantum Single, clears own lock)
            }
        }
        // 8012030 虚卒•抹消者: Overheated (aux_flag) -> Skill02 (clear Overheat); else Skill01 (sets Overheat)
        EliteAiKind::VoidrangerEliminator => {
            if state.aux_flag {
                Some(1) // Skill02 热障阻塞 (clears Overheat)
            } else {
                Some(0) // Skill01 虚灼炮攻 (3-hit 400% Imaginary + DetonateMark + Overheat)
            }
        }
        // 1023020 深寒徘徊者: AICounter 1:(<=4 enemies & 0 summons? Skill05 : Skill01)->2 -> 2:Skill06->3
        // -> 3:Skill01->(SummonFlag? 4 : 8) -> 4:(OneMore? Skill06->8 : summons<1? Skill08->9 : Skill07->7)
        // -> 7:Skill09->8 | 9:Skill01->8 -> 8:(<=4 enemies & 0 summons? Skill05 : Skill06)->3
        EliteAiKind::FrigidProwler => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                if ctx.living_teammates <= 3 && ctx.living_own_summons == 0 {
                    state.aux_flag = true; // Monster_SummonFlag = 1
                    Some(1) // Skill05 召来衍生物
                } else {
                    Some(0) // Skill01 冰轮铁拳
                }
            }
            2 => {
                state.ai_flag = 3;
                Some(2) // Skill06 冻结风暴
            }
            3 => {
                if state.aux_flag {
                    state.aux_flag = false;
                    state.ai_flag = 4;
                } else {
                    state.ai_flag = 8;
                }
                Some(0) // Skill01 冰轮铁拳
            }
            4 => {
                if ctx.has_more_actions {
                    state.ai_flag = 8;
                    Some(2) // Skill06 冻结风暴
                } else if ctx.living_own_summons < 1 {
                    state.ai_flag = 9;
                    Some(4) // Skill08 吞噬衍生物 (失败, 自身减防50%)
                } else {
                    state.ai_flag = 7;
                    Some(3) // Skill07 吞噬衍生物 (成功, 击杀1只召唤物, +50%攻击, 锁定目标)
                }
            }
            7 => {
                state.ai_flag = 8;
                Some(5) // Skill09 冰轮碎碾
            }
            9 => {
                state.ai_flag = 8;
                Some(0) // Skill01 冰轮铁拳
            }
            _ => {
                state.ai_flag = 3;
                if ctx.living_teammates <= 3 && ctx.living_own_summons == 0 {
                    state.aux_flag = true;
                    Some(1) // Skill05 召来衍生物
                } else {
                    Some(2) // Skill06 冻结风暴
                }
            }
        },
        // 2013010 金人司阍: AICounter 1:Skill01(儆惧); AICounter 2 (罚恶模式): OneMore? Skill02(戒退) : Skill03(缚束)
        EliteAiKind::AurumatonGatekeeper => {
            if state.ai_flag == 2 {
                if ctx.has_more_actions {
                    Some(1) // Skill02 戒退
                } else {
                    Some(2) // Skill03 缚束
                }
            } else {
                Some(0) // Skill01 儆惧
            }
        }
        // 3003020 惊梦剧团的甜猿泰山: 1:Skill01->2 -> 2:(<=3 teammates? Skill03 : Skill01)->3 -> 3:Skill01->4
        // -> 4:Skill04(酬宾喷泉)->5 -> 5:Skill02(无限畅饮)->1; 6(break during charge): (<=3? Skill03 : Skill01)->4
        EliteAiKind::SweetGorilla => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 限量赠饮
            }
            2 => {
                state.ai_flag = 3;
                if ctx.living_teammates <= 3 {
                    Some(2) // Skill03 苏乐达派对 (召唤2只气泡锂犬)
                } else {
                    Some(0) // Skill01 限量赠饮
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(0) // Skill01 限量赠饮
            }
            4 => {
                state.ai_flag = 5;
                Some(3) // Skill04 酬宾喷泉 (蓄力 + 韧性保护)
            }
            5 => {
                state.ai_flag = 1;
                Some(1) // Skill02 无限畅饮 (4次弹射 + 结束回合)
            }
            _ => {
                state.ai_flag = 4;
                if ctx.living_teammates <= 3 {
                    Some(2) // Skill03 苏乐达派对
                } else {
                    Some(0) // Skill01 限量赠饮
                }
            }
        },
        // 3003040 「同音共律的来日」: 1:Skill01->2 -> 2:Skill02->3 -> 3:Skill03->4 -> 4:Skill04->5 -> 5:Skill05->6 -> 6:Skill01->1
        EliteAiKind::TomorrowInHarmoniousChords => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 光华射 (优先异梦目标)
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 万暗中 (优先非异梦目标)
            }
            3 => {
                state.ai_flag = 4;
                Some(2) // Skill03 救赎恩典 (优先异梦目标)
            }
            4 => {
                state.ai_flag = 5;
                Some(3) // Skill04 圣善夜 (蓄力)
            }
            5 => {
                state.ai_flag = 6;
                Some(4) // Skill05 静享天赐安眠 (全体异梦)
            }
            _ => {
                state.ai_flag = 1;
                Some(0) // Skill01 光华射 (优先异梦目标)
            }
        },
        // 3002010 惊梦剧团的圆幕先生: Fright (enhanced_state=false) -> Skill02 (惊吓播报);
        // Surprise (enhanced_state=true): ai_flag != 1 -> Skill01 (惊喜综艺, sets ai_flag=1); ai_flag == 1 -> Skill03 (频道切换 -> Fright)
        EliteAiKind::MrDomescreen => {
            if !state.enhanced_state {
                state.ai_flag = 2;
                Some(1) // Skill02 惊吓播报
            } else if state.ai_flag != 1 {
                state.ai_flag = 1;
                Some(0) // Skill01 惊喜综艺
            } else {
                state.ai_flag = 3;
                Some(2) // Skill03 频道切换
            }
        }
        // 3002040 惊梦剧团的发条暴徒: 1:(usage<12 ? Skill01->2 : Skill03) -> 2:Skill02->3 -> 3:Skill03->1
        EliteAiKind::WinderGoon => match state.ai_flag {
            1 => {
                if state.aux_counter < 12 {
                    state.aux_counter = state.aux_counter.saturating_add(1);
                    state.ai_flag = 2;
                    Some(0) // Skill01 预定闹钟 (Charge + OneMorePerTurn next turn)
                } else {
                    Some(2) // Skill03 清醒铁拳 fallback after Skill01 usage limit
                }
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 起床铃声 (advance all other enemies to 0 AV)
            }
            _ => {
                state.ai_flag = 1;
                Some(2) // Skill03 清醒铁拳 (clears OneMorePerTurn)
            }
        },
        // 3012040 忆域迷因「虚荣永无餍足」: if eligible non-ghost unpossessed teammate exists -> Skill01 (浮名加封), else Skill02 (NoOp)
        EliteAiKind::InsatiableVanity => {
            if ctx.has_vanity_possess_target {
                Some(0) // Skill01 浮名加封
            } else {
                Some(1) // Skill02 (NoOp)
            }
        }
        // 2022050 丰饶灵兽•奎木: starts at AIFlag=2 -> (living_teammates >= 4 ? Skill01 : Skill02) & set 1; AIFlag=1 -> Skill01 & set 2
        EliteAiKind::WoodenLupus => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 狼餐
            }
            _ => {
                state.ai_flag = 1;
                if ctx.living_teammates >= 4 {
                    Some(0) // Skill01 狼餐 (field full at 5 enemies)
                } else {
                    Some(1) // Skill02 啸聚 (summon Shadow Jackhyena 2022051)
                }
            }
        },
        // 5012020 治安忠犬: if not guarding and a valid unguarded teammate (rank <= 3) exists -> Skill02 护卫; else Skill01 缉拿
        EliteAiKind::LoyalHound => {
            if ctx.has_loyal_guard_target {
                Some(1) // Skill02 护卫
            } else {
                Some(0) // Skill01 缉拿
            }
        }
        // 4062010 金血忆灵•雉形: Monster_W4_Turkey_00_AI.json
        // Has MMonster_W4_Turkey_00_Skill02_Power (enhanced_state) -> Skill01 (罪血啄食), else Skill02 (罪血共鸣).
        EliteAiKind::GoldenBloodPheasant => {
            if state.enhanced_state {
                Some(0) // Skill01 罪血啄食
            } else {
                Some(1) // Skill02 罪血共鸣
            }
        }
        // 5012090 SD民用机铠: Monster_W3_Clock_03_AI.json
        // Starts at AIFlag=1 -> set 2 & Skill01 (力量强化中); AIFlag=2 -> set 1 & Skill02 (风车破颜拳).
        EliteAiKind::CivilianMech => match state.ai_flag {
            2 => {
                state.ai_flag = 1;
                Some(1) // Skill02 风车破颜拳
            }
            _ => {
                state.ai_flag = 2;
                Some(0) // Skill01 力量强化中
            }
        },
        // 4032030 黑潮蚀斧: AIFlag=1 -> Skill01 (怒潮炽斧); AIFlag=2 (set by 仇隙 on ally death) -> set AIFlag=1, Skill02 (仇心忿火)
        EliteAiKind::BlackTideAxe => match state.ai_flag {
            2 => {
                state.ai_flag = 1;
                Some(1) // Skill02 仇心忿火
            }
            _ => Some(0), // Skill01 怒潮炽斧
        },
        // 4032040 黑潮参议: AIFlag=1 -> if floor(DarkTeamCount/2) - DarkTeamStealthCount >= 1 then AIFlag=2 + Skill01 (潜伏) else Skill02;
        // AIFlag=2 -> AIFlag=1 + (has Stealth ? Skill03 (阴谋的躁动) : Skill02 (破灭的理性))
        EliteAiKind::BlackTideScholar => match state.ai_flag {
            2 => {
                state.ai_flag = 1;
                if state.stealth {
                    Some(2) // Skill03 阴谋的躁动
                } else {
                    Some(1) // Skill02 破灭的理性
                }
            }
            _ => {
                let stealth_limit = ctx.living_dark_team_count / 2;
                if stealth_limit > ctx.living_dark_team_stealth_count {
                    state.ai_flag = 2;
                    Some(0) // Skill01 潜伏
                } else {
                    Some(1) // Skill02 破灭的理性
                }
            }
        },
        // 4052020 泡影稚子: if !CommandMarkLevel && !CommandMarkLevelCD && !CommandMarkDarkTeam && living MirageChild >= 2 -> Skill02 (向蜃楼冲锋),
        // else Skill01 (反刍腐烂的梦)
        EliteAiKind::MirageChild => {
            if !ctx.any_mirage_command_active
                && !ctx.any_mirage_command_cd
                && state.command_mark_cd == 0
                && ctx.living_mirage_children >= 2
            {
                Some(1) // Skill02 向蜃楼冲锋
            } else {
                Some(0) // Skill01 反刍腐烂的梦
            }
        }
        // 8022020 次蛰虫: AIFlag 1 -> Skill01 预备兵器 (set AIFlag=2); AIFlag 2 -> Skill02 引爆扩散 (set AIFlag=1).
        // Weakness break resets AIFlag back to 1.
        EliteAiKind::LesserSting => match state.ai_flag {
            2 => {
                state.ai_flag = 1;
                Some(1) // Skill02 引爆扩散
            }
            _ => {
                state.ai_flag = 2;
                Some(0) // Skill01 预备兵器
            }
        },
        // 4012020 天谴哲人: prefers Skill01 「斗争即正义」 if any living enemy teammate lacks BookTarget; otherwise Skill02 「战是万物父」.
        EliteAiKind::Scholar => {
            if ctx.has_scholar_preach_target {
                Some(0) // Skill01 「斗争即正义」
            } else {
                Some(1) // Skill02 「战是万物父」
            }
        }
        // 4012040 天谴歌队: uses Skill03 礼赞尼卡多利 if not in Halo state, not enhanced by another Choir, and has >=1 teammate; else Skill02 投进柔软的火焰.
        EliteAiKind::Choir => {
            if !state.war_armor_halo_active
                && state.war_armor_halo_bonus == 0
                && ctx.living_teammates >= 1
            {
                Some(0) // Skill03 礼赞尼卡多利
            } else {
                Some(1) // Skill02 投进柔软的火焰
            }
        }
        // 4022010 流星铁鹰: uses Skill02 如流星闪耀 once _ListenSkillUsed == 1 and >=1 teammate lacks FastAction; else Skill01 划破夜空.
        EliteAiKind::Harpy => {
            if state.harpy_skill_used && ctx.has_harpy_fast_action_target {
                Some(1) // Skill02 如流星闪耀
            } else {
                Some(0) // Skill01 划破夜空
            }
        }
        // 4033010 黑潮蚀魔: AIFlag 1->Skill01(->2), 2->Skill02(->3), 3->(any_ally_corroded ? Skill03 : Skill06)(->4),
        // 4->if Charge_Complete (enhanced_state): (OneMore ? Skill01 : Skill04(->5)), else Skill02(->3),
        // 5->Skill05(->3).
        EliteAiKind::BlackTideDevourer => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 凋敝岩流
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 腐败骤陨
            }
            3 => {
                state.ai_flag = 4;
                if ctx.any_ally_corroded {
                    Some(2) // Skill03 吞浊纳污 (Absorb Corrosion)
                } else {
                    Some(5) // Skill06 吞浊纳污 (Fail -> -30% DEF 1t)
                }
            }
            4 => {
                if state.enhanced_state {
                    if ctx.has_more_actions {
                        Some(0) // Skill01 凋敝岩流 (keeps AIFlag=4)
                    } else {
                        state.ai_flag = 5;
                        Some(3) // Skill04 堕化
                    }
                } else {
                    state.ai_flag = 3;
                    Some(1) // Skill02 腐败骤陨
                }
            }
            5 => {
                state.ai_flag = 3;
                Some(4) // Skill05 浑流奔涌
            }
            _ => {
                state.ai_flag = 2;
                Some(0)
            }
        },
        // 4033020 黑潮斗将: AIFlag 1->Skill01(->2), 2->(!any_enemy_deadlock ? Skill02(->3) : Skill01(->2)),
        // 3/4/5->Skill03(+=1), 6->Skill04(->1).
        EliteAiKind::BlackTideClaymore => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 慑敌怖军
            }
            2 if !ctx.any_enemy_deadlock => {
                state.ai_flag = 3;
                Some(1) // Skill02 死斗绝命
            }
            2 => {
                state.ai_flag = 2;
                Some(0) // Skill01 慑敌怖军
            }
            3..=5 => {
                state.ai_flag = state.ai_flag.saturating_add(1);
                Some(2) // Skill03 力拔云石
            }
            6 => {
                state.ai_flag = 1;
                Some(3) // Skill04 破心灭道
            }
            _ => {
                state.ai_flag = 2;
                Some(0)
            }
        },
        // 4033030 黑日狮鹫: AIFlag 1->Skill01(->2),
        // 2->if OneMore: Skill01 (keep 2), else (->3, living_teammates >= 4 ? Skill01 : Skill02),
        // 3->Skill01(->4),
        // 4->if OneMore: Skill01 (keep 4), else (->5, Skill03),
        // 5->Skill04(->1).
        EliteAiKind::BlackSunGriffin => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 黑光透射
            }
            2 => {
                if ctx.has_more_actions {
                    Some(0) // Skill01 黑光透射
                } else {
                    state.ai_flag = 3;
                    if ctx.living_teammates >= 4 {
                        Some(0) // Skill01 黑光透射
                    } else {
                        Some(1) // Skill02 永夜颁示
                    }
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(0) // Skill01 黑光透射
            }
            4 => {
                if ctx.has_more_actions {
                    Some(0) // Skill01 黑光透射
                } else {
                    state.ai_flag = 5;
                    Some(2) // Skill03 日蚀预言
                }
            }
            5 => {
                state.ai_flag = 1;
                Some(3) // Skill04 热寂颂歌
            }
            _ => {
                state.ai_flag = 2;
                Some(0)
            }
        },
        // 4053020 飓风大母: AIFlag 1->Skill01(->2), 2->Skill02(->3), 3->Skill01(->4),
        // 4->if OneMore: Skill01(->4), else Skill03(->5),
        // 5->Skill05(->5), 6->Skill04(->6).
        EliteAiKind::HurricaneMother => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 唾弃深渊的黑
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 啼哭落在岸上
            }
            3 => {
                state.ai_flag = 4;
                Some(0) // Skill01 唾弃深渊的黑
            }
            4 => {
                if ctx.has_more_actions {
                    Some(0) // Skill01 唾弃深渊的黑
                } else {
                    state.ai_flag = 5;
                    Some(2) // Skill03 风雨雷的妊娠
                }
            }
            5 => Some(4), // Skill05 洪潮浪的分娩
            6 => Some(3), // Skill04 雨自初生便落坠
            _ => {
                state.ai_flag = 2;
                Some(0)
            }
        },
        // 5013010 摇滚狂徒: Monster_W4_Claymore_02_AI.json
        // AIFlag 1 -> set 3, Skill01 (左扫弦！);
        // AIFlag 3 -> if OneMore (has_more_actions) or another RockRebel is charging: (if another charging set 5) Skill02 (右扫弦！); else set 4, Skill03 (演出彩排);
        // AIFlag 4 -> set 2, Skill04 (摇滚时刻！);
        // AIFlag 2 -> set 5, Skill02 (右扫弦！);
        // AIFlag 5 -> set 1, Skill05 (燥起来吧！).
        EliteAiKind::RockRebel => match state.ai_flag {
            3 => {
                if ctx.has_more_actions || ctx.any_rock_rebel_charging {
                    if ctx.any_rock_rebel_charging {
                        state.ai_flag = 5;
                    }
                    Some(1) // Skill02 右扫弦！
                } else {
                    state.ai_flag = 4;
                    Some(2) // Skill03 演出彩排
                }
            }
            4 => {
                state.ai_flag = 2;
                Some(3) // Skill04 摇滚时刻！
            }
            2 => {
                state.ai_flag = 5;
                Some(1) // Skill02 右扫弦！
            }
            5 => {
                state.ai_flag = 1;
                Some(4) // Skill05 燥起来吧！
            }
            _ => {
                state.ai_flag = 3;
                Some(0) // Skill01 左扫弦！
            }
        },
        // 5013030 画板孔雀: Monster_W5_Peacock_00_AI.json
        // Colorless -> Skill01 (妙手);
        // Colorful + OneMore (has_more_actions) -> Skill03 (扫色);
        // Colorful + !OneMore -> AIFlag 1 sets 2 & Skill04 (挥舞斑斓), AIFlag 2 sets 1 & Skill05 (调色盘溃流).
        EliteAiKind::PalettePeacock => {
            if !state.peacock_colorful {
                Some(0) // Skill01 妙手
            } else if ctx.has_more_actions {
                Some(1) // Skill03 扫色
            } else if state.ai_flag == 2 {
                state.ai_flag = 1;
                Some(3) // Skill05 调色盘溃流
            } else {
                state.ai_flag = 2;
                Some(2) // Skill04 挥舞斑斓
            }
        }
        // 5013040-5013070 破晓战队 (苍翼/赤焰/曙光/灰烬): Monster_W5_Ranger_00_AI.json
        // AIFlag 1->2 Skill01 (破晓战刃); 2->3 Skill02 (破晓飞轮); 3->4 Skill02;
        // 4->5 Skill03 (破晓意志/开盾); 5->5 Skill04 (破晓剑影舞); 6->1 Skill05 (破晓退散).
        EliteAiKind::DawnRanger => match state.ai_flag {
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 破晓飞轮
            }
            3 => {
                state.ai_flag = 4;
                Some(1) // Skill02 破晓飞轮
            }
            4 => {
                state.ai_flag = 5;
                Some(2) // Skill03 破晓意志
            }
            5 => Some(3), // Skill04 破晓剑影舞
            6 => {
                state.ai_flag = 1;
                Some(4) // Skill05 破晓退散
            }
            _ => {
                state.ai_flag = 2;
                Some(0) // Skill01 破晓战刃
            }
        },
        // 5023010 乐变化天人 (and split clones 5023011 / 5023012): 2 actions/turn (OneMorePerTurn).
        // Skill indices: 0 = Skill01 狂喜吐息, 1 = Skill02 欢乐笑语, 2 = Skill03 笑蕾, 3 = Skill04 极乐螺旋.
        // AIFlag 1: S1->2; 2: (OneMore? S1->2 : S2->3); 3: S2->4; 4: (OneMore? S1->4 : S3->5);
        // 5: S4->6; 6: (OneMore? S2->8 : S1->7); 7: S2->8; 8: (OneMore? S2->8 : S3->5).
        EliteAiKind::XpElite0203 => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0)
            }
            2 => {
                if ctx.has_more_actions {
                    state.ai_flag = 2;
                    Some(0)
                } else {
                    state.ai_flag = 3;
                    Some(1)
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(1)
            }
            4 => {
                if ctx.has_more_actions {
                    state.ai_flag = 4;
                    Some(0)
                } else {
                    state.ai_flag = 5;
                    Some(2)
                }
            }
            5 => {
                state.ai_flag = 6;
                Some(3)
            }
            6 => {
                if ctx.has_more_actions {
                    state.ai_flag = 8;
                    Some(1)
                } else {
                    state.ai_flag = 7;
                    Some(0)
                }
            }
            7 => {
                state.ai_flag = 8;
                Some(1)
            }
            8 => {
                if ctx.has_more_actions {
                    state.ai_flag = 8;
                    Some(1)
                } else {
                    state.ai_flag = 5;
                    Some(2)
                }
            }
            _ => {
                state.ai_flag = 2;
                Some(0)
            }
        },
        // 5023020 吞神子嗣: 2 actions/turn (OneMorePerTurn).
        // Skill indices: 0 = Skill01 暴食祭, 1 = Skill02 生贽的饱食, 2 = Skill04 群兽的飨宴.
        // AIFlag 1: S1->2; 2: ->1, if Eater active -> S4, else if valid un-devoured non-servant ally -> S2, else S4.
        EliteAiKind::W5Eater => match state.ai_flag {
            2 => {
                state.ai_flag = 1;
                if state.eater_devour.is_some() || !ctx.has_eater_devour_target {
                    Some(2) // Skill04 群兽的飨宴
                } else {
                    Some(1) // Skill02 生贽的饱食
                }
            }
            _ => {
                state.ai_flag = 2;
                Some(0) // Skill01 暴食祭
            }
        },
        // 5033010 渊兽原体: 2 actions/turn (OneMorePerTurn).
        // Skill indices: 0 = Skill01 截击捕食行为, 1 = Skill02 饥饿的吐息, 2 = Skill03 拟态发光诱饵, 3 = Skill04 原初的圣餐.
        // AIFlag 1: S2->2; 2: S3->3; 3: S4->4; 4: S1->1. OnBeingBreak resets AIFlag=1.
        EliteAiKind::W5Snakeman => match state.ai_flag {
            2 => {
                state.ai_flag = 3;
                Some(2) // Skill03 拟态发光诱饵
            }
            3 => {
                state.ai_flag = 4;
                Some(3) // Skill04 原初的圣餐
            }
            4 => {
                state.ai_flag = 1;
                Some(0) // Skill01 截击捕食行为
            }
            _ => {
                state.ai_flag = 2;
                Some(1) // Skill02 饥饿的吐息
            }
        },
        // 8033020 「灯塔」: 2 actions/turn (OneMorePerTurn).
        // Skill indices: 0 = Skill01 光辉扫击, 1 = Skill02 正道战线, 2 = Skill03 不屈正义, 3 = Skill04 除恶务尽.
        // AIFlag 1: (living_dark_team_count < 5 ? S2 : S1)->5; 5: (OneMore? S1->5 : S3->6); 6: S4->7; 7: S1->1.
        EliteAiKind::W4Claymore04 => match state.ai_flag {
            5 => {
                if ctx.has_more_actions {
                    state.ai_flag = 5;
                    Some(0) // Skill01 光辉扫击
                } else {
                    state.ai_flag = 6;
                    Some(2) // Skill03 不屈正义
                }
            }
            6 => {
                state.ai_flag = 7;
                Some(3) // Skill04 除恶务尽
            }
            7 => {
                state.ai_flag = 1;
                Some(0) // Skill01 光辉扫击
            }
            _ => {
                state.ai_flag = 5;
                if ctx.living_dark_team_count < 5 {
                    Some(1) // Skill02 正道战线
                } else {
                    Some(0) // Skill01 光辉扫击
                }
            }
        },
        // 8032040 千星戍卫: always casts Skill01 何物从天而降？ (SkillP01 toggles 正义执行 and follows up with Skill02).
        EliteAiKind::W5Guardian => Some(0),
        // 4013010 天谴先锋: 2 actions/turn. AIFlag 1: Skill01(or 02)->5; 5: Skill05(Summon)->2;
        // 2: Skill02(or 01)->3; 3: if OneMore: Skill01(or 02) else Skill03(Charge, disables OneMore)->4;
        // 4: Skill04(Shared Bloodbath, restores OneMore)->1.
        EliteAiKind::StrifeClaymore => match state.ai_flag {
            1 => {
                state.ai_flag = 5;
                Some(if ctx.has_left_three_ally { 0 } else { 1 })
            }
            5 => {
                state.ai_flag = 2;
                Some(4) // Skill05 快从坟墓中苏生
            }
            2 => {
                state.ai_flag = 3;
                Some(if ctx.has_right_three_ally { 1 } else { 0 })
            }
            3 => {
                if ctx.has_more_actions {
                    Some(if ctx.has_left_three_ally { 0 } else { 1 })
                } else {
                    state.ai_flag = 4;
                    state.extra_action_enabled = false;
                    Some(2) // Skill03 像威猛暴怒的雄狮
                }
            }
            _ => {
                state.ai_flag = 1;
                Some(3) // Skill04 在滔滔血海中沉溺
            }
        },
        // 4023010 正阳狮鹫: 2 actions/turn. AIFlag 1: Skill01->2; 2: Skill02(Summon+Sweep)->3;
        // 3: Skill01->4; 4: Skill03(Lock+Charge, disables OneMore)->5; 5: Skill04(Praise Aquila, restores OneMore)->1.
        EliteAiKind::SunGriffin => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 穿透黑暗
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 降示黎明
            }
            3 => {
                state.ai_flag = 4;
                Some(0) // Skill01 穿透黑暗
            }
            4 => {
                state.ai_flag = 5;
                state.extra_action_enabled = false;
                Some(2) // Skill03 点亮未来
            }
            _ => {
                state.ai_flag = 1;
                Some(3) // Skill04 赞美艾格勒
            }
        },
        // 4023020 月夜天马: 2 actions/turn. AIFlag 1: Skill01->2; 2: Skill03(Lock2+Charge, disables OneMore)->3;
        // 3: Skill04(Sixfold Full Moon, restores OneMore)->4; 4: Skill01->5; 5: Skill02(Sweep)->1.
        EliteAiKind::MoonUnicorn => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 创造月光
            }
            2 => {
                state.ai_flag = 3;
                state.extra_action_enabled = false;
                Some(2) // Skill03 两倍上弦月
            }
            3 => {
                state.ai_flag = 4;
                Some(3) // Skill04 六倍满月
            }
            4 => {
                state.ai_flag = 5;
                Some(0) // Skill01 创造月光
            }
            _ => {
                state.ai_flag = 1;
                Some(1) // Skill02 三倍下弦月
            }
        },
        // 4053010 波涛夫人: 2 actions/turn. AIFlag 1: Skill01->2; 2: Skill02->3;
        // 3: (dark<5? Skill03: Skill01)->4; 4: (OneMore? Skill01: Skill04+disable OneMore->5);
        // 5: (OneMore? Skill02: Skill05, stays 5 until BattleEvent 20020 or Break resets to 1).
        EliteAiKind::LadyOfCrashingWaves => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 摆袖醉意袭人
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 蜜酿泼洒如星
            }
            3 => {
                state.ai_flag = 4;
                if ctx.living_dark_team_count < 5 {
                    Some(2) // Skill03 高歌邀客入席
                } else {
                    Some(0) // Skill01 摆袖醉意袭人
                }
            }
            4 => {
                if ctx.has_more_actions {
                    Some(0) // Skill01 摆袖醉意袭人
                } else {
                    state.ai_flag = 5;
                    state.extra_action_enabled = false;
                    Some(3) // Skill04 聆听海的礼赠
                }
            }
            _ => {
                if ctx.has_more_actions {
                    Some(1) // Skill02 蜜酿泼洒如星
                } else {
                    state.ai_flag = 5;
                    Some(4) // Skill05 波涛与你相拥
                }
            }
        },
        // 4063010 金血忆灵•翼蛇形: 2 actions/turn.
        // 1: Skill02->2; 2: (OneMore? Skill01: Skill03 Charge->3); 3: Skill04->4;
        // 4: Skill01->5; 5: (OneMore? Skill02: Skill03 Charge->6); 6: Skill04->1.
        EliteAiKind::GoldenBloodSerpent => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(1) // Skill02 罪血呛吐
            }
            2 => {
                if ctx.has_more_actions {
                    Some(0) // Skill01 罪血鞭笞
                } else {
                    state.ai_flag = 3;
                    state.extra_action_enabled = false;
                    Some(2) // Skill03 威慑警戒
                }
            }
            3 => {
                state.ai_flag = 4;
                Some(3) // Skill04 罪血涡旋
            }
            4 => {
                state.ai_flag = 5;
                Some(0) // Skill01 罪血鞭笞
            }
            5 => {
                if ctx.has_more_actions {
                    Some(1) // Skill02 罪血呛吐
                } else {
                    state.ai_flag = 6;
                    state.extra_action_enabled = false;
                    Some(2) // Skill03 威慑警戒
                }
            }
            _ => {
                state.ai_flag = 1;
                Some(3) // Skill04 罪血涡旋
            }
        },
        // 3012010 忆域迷因「何物藏于镜中」: AIFlag 1 -> Skill01 镜像认同 (-> 2); AIFlag 2 -> Skill02 (mimic attack).
        EliteAiKind::MirrorMeme => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 镜像认同
            }
            _ => Some(1), // Skill02 copied attack
        },
        // 1004010 可可利亚: 2 actions/turn (OneMorePerTurn).
        // AIFlag 1->2: Skill06; 2->3: Skill06; 3->4: (living_teammates<1? Skill02 : Skill06);
        // 4->5: Skill04 (Freeze); 5->6: Skill05 (Charge, ends turn); 6->1: Skill03 (Punishment AoE, ends turn).
        EliteAiKind::Cocolia => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill06 刺骨凝血的寒芒
            }
            2 => {
                state.ai_flag = 3;
                Some(0) // Skill06 刺骨凝血的寒芒
            }
            3 => {
                state.ai_flag = 4;
                if ctx.living_teammates < 1 {
                    Some(1) // Skill02 漫长冰期的预兆
                } else {
                    Some(0) // Skill06 刺骨凝血的寒芒
                }
            }
            4 => {
                state.ai_flag = 5;
                Some(3) // Skill04 永囚于此的白霜
            }
            5 => {
                state.ai_flag = 6;
                Some(4) // Skill05 雪国圣徒的烈怒
            }
            _ => {
                state.ai_flag = 1;
                Some(2) // Skill03 无尽长冬的绝罚
            }
        },
        // 1004020 杰帕德: 2 actions/turn (OneMorePerTurn).
        // Gepard_AICounter 1->2: Skill01; 2->3: Skill02; 3->4: Skill12 (Summon+Lock);
        // 4->5: Skill03 (Barrier all teammates); 5->1: Skill04 (AoE, ends turn).
        EliteAiKind::Gepard => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 一意之拳
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 霜之惩击
            }
            3 => {
                state.ai_flag = 4;
                Some(4) // Skill12 围攻打援
            }
            4 => {
                state.ai_flag = 5;
                Some(2) // Skill03 戍卫气场
            }
            _ => {
                state.ai_flag = 1;
                Some(3) // Skill04 极寒瀑流
            }
        },
        // 1004030 布洛妮娅: 2 actions/turn (OneMorePerTurn).
        // 1st action (OneMore present): Skill01 驭风的子弹.
        // 2nd action: Bronya_AICounter_Act2==2 -> (teammates>=1? Skill02 Redeploy : Skill03 Summon) -> 1;
        //             Bronya_AICounter_Act2==1 -> Skill04 Suppressing Shot -> 2.
        EliteAiKind::Bronya => {
            if ctx.has_more_actions {
                Some(0) // Skill01 驭风的子弹
            } else if state.ai_flag == 2 {
                state.ai_flag = 1;
                if ctx.living_teammates >= 1 {
                    Some(1) // Skill02 作战再部署
                } else {
                    Some(2) // Skill03 增援协同
                }
            } else {
                state.ai_flag = 2;
                Some(3) // Skill04 压制射击
            }
        }
        // 1014010 史瓦罗: 2 actions/turn (OneMorePerTurn).
        // DecisionFlag 1->2: Skill01; 2->(OneMore? 4 : 3): Skill02;
        // 3->4: (living_own_summons<1 && arm_cd==0 ? Skill07 Summon Arm : Skill02); 4->1: Skill04 Bombardment.
        EliteAiKind::Svarog => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 驱逐拳击
            }
            2 => {
                state.ai_flag = if ctx.has_more_actions { 4 } else { 3 };
                Some(1) // Skill02 延烧光束
            }
            3 => {
                state.ai_flag = 4;
                if ctx.living_own_summons < 1 && state.svarog_arm_summon_cd == 0 {
                    Some(3) // Skill07 增效部署
                } else {
                    Some(1) // Skill02 延烧光束
                }
            }
            _ => {
                state.ai_flag = 1;
                Some(2) // Skill04 高效轰炸
            }
        },
        // 1012040 辅助机械臂单元: PartDecisionFlag 1 -> Capture (Skill03) if ready & >1 allies & none captured & Svarog active,
        // else Squeeze (Skill04) if holding captured ally, else Wait (Skill02).
        // PartDecisionFlag 2 -> Overload (Skill06) -> 3; PartDecisionFlag 3 -> Self-Destruct (Skill05).
        EliteAiKind::SvarogArm => match state.ai_flag {
            1 => {
                if state.aux_flag
                    && ctx.living_allies > 1
                    && !ctx.any_ally_captured_by_svarog
                    && !ctx.svarog_summoner_disabled
                {
                    state.aux_flag = false;
                    Some(1) // Skill03 巨掌之间
                } else if state.svarog_captured_ally.is_some() {
                    Some(2) // Skill04 失能电场
                } else {
                    Some(0) // Skill02 等待指令
                }
            }
            2 => {
                if ctx.svarog_summoner_disabled {
                    Some(0) // Skill02 等待指令
                } else {
                    state.ai_flag = 3;
                    Some(4) // Skill06 过载警告
                }
            }
            _ => {
                if ctx.svarog_summoner_disabled {
                    Some(0) // Skill02 等待指令
                } else {
                    Some(3) // Skill05 控场起爆
                }
            }
        },
        // 2004010 「星核猎手」卡芙卡: 2 actions/turn (OneMorePerTurn).
        // 1: Skill01 -> (OneMore? 2 : 3); 2: Skill05 -> 3; 3: Skill02 -> 4;
        // 4: Skill01 -> 5; 5: Skill02 -> (OneMore? 6 : 1); 6: Skill03 -> (OneMore? 2 : 1).
        EliteAiKind::KafkaBoss => match state.ai_flag {
            1 => {
                state.ai_flag = if ctx.has_more_actions { 2 } else { 3 };
                Some(0) // Skill01 夜间喧嚣不止
            }
            2 => {
                state.ai_flag = 3;
                Some(3) // Skill05 言灵
            }
            3 => {
                state.ai_flag = 4;
                Some(1) // Skill02 月光摩挲连绵
            }
            4 => {
                state.ai_flag = 5;
                Some(0) // Skill01 夜间喧嚣不止
            }
            5 => {
                state.ai_flag = if ctx.has_more_actions { 6 } else { 1 };
                Some(1) // Skill02 月光摩挲连绵
            }
            _ => {
                state.ai_flag = if ctx.has_more_actions { 2 } else { 1 };
                Some(2) // Skill03 缄默厉声嘲笑
            }
        },
        // 2004020 云骑骁卫•彦卿: 2 actions/turn (OneMorePerTurn).
        // Counter 1,4,7: Skill01; 2: (>=3 enemies? Skill03 : Skill02 Summon Swords);
        // 3,5: Skill04; 6: Skill03; 8: Skill05 Charge; 9: Skill06 AoE -> reset 1.
        EliteAiKind::YanqingBoss => match state.ai_flag {
            1 | 4 | 7 => {
                state.ai_flag = state.ai_flag.saturating_add(1);
                Some(0) // Skill01 快哉风
            }
            2 => {
                state.ai_flag = 3;
                if ctx.living_dark_team_count >= 3 {
                    Some(2) // Skill03 三尺水
                } else {
                    Some(1) // Skill02 燕归来
                }
            }
            3 | 5 => {
                state.ai_flag = state.ai_flag.saturating_add(1);
                Some(3) // Skill04 破阵歌
            }
            6 => {
                state.ai_flag = 7;
                Some(2) // Skill03 三尺水
            }
            8 => {
                state.ai_flag = 9;
                Some(4) // Skill05 剑气近
            }
            _ => {
                state.ai_flag = 1;
                Some(5) // Skill06 天河泻
            }
        },
        // 2024010 丰饶玄鹿: 2 actions/turn, 2 phases + CanUseUltra override -> Skill08 斑龙触.
        EliteAiKind::XuanluBoss => {
            if state.xuanlu_can_use_ultra {
                state.xuanlu_can_use_ultra = false;
                state.xuanlu_turn_flag = 3;
                state.ai_flag = 1;
                return Some(7); // Skill08 斑龙触
            }
            let turn_flag = state.xuanlu_turn_flag;
            if state.boss_phase <= 1 {
                match turn_flag {
                    1 => {
                        if state.ai_flag == 1 {
                            state.ai_flag = 2;
                            if ctx.xuanlu_twig_counts[0] < 2 {
                                Some(0) // Skill01 衔枝•肃风
                            } else {
                                Some(5) // Skill06 绾风
                            }
                        } else {
                            state.xuanlu_turn_flag = 2;
                            state.ai_flag = 1;
                            Some(4) // Skill05 呦鸣
                        }
                    }
                    2 => {
                        if state.ai_flag == 1 {
                            state.ai_flag = 2;
                            if ctx.xuanlu_twig_counts[1] < 2 {
                                Some(1) // Skill02 衔枝•缃叶
                            } else {
                                Some(5) // Skill06 绾风
                            }
                        } else {
                            state.xuanlu_turn_flag = 3;
                            state.ai_flag = 1;
                            Some(4) // Skill05 呦鸣
                        }
                    }
                    _ => {
                        if state.ai_flag == 1 {
                            state.ai_flag = 2;
                            Some(4) // Skill05 呦鸣
                        } else {
                            state.xuanlu_turn_flag = 1;
                            state.ai_flag = 1;
                            Some(5) // Skill06 绾风
                        }
                    }
                }
            } else {
                match turn_flag {
                    1 => {
                        if state.ai_flag == 1 {
                            state.ai_flag = 2;
                            if ctx.xuanlu_twig_counts[3] < 1 {
                                Some(3) // Skill04 衔枝•嘉实
                            } else {
                                Some(4) // Skill05 呦鸣
                            }
                        } else {
                            state.xuanlu_turn_flag = 2;
                            state.ai_flag = 1;
                            if ctx.xuanlu_twig_counts[2] < 1 {
                                Some(2) // Skill03 衔枝•繁花
                            } else {
                                Some(4) // Skill05 呦鸣
                            }
                        }
                    }
                    2 => {
                        if state.ai_flag == 1 {
                            state.ai_flag = 2;
                            if ctx.xuanlu_twig_counts[0] < 1 {
                                Some(0) // Skill01 衔枝•肃风
                            } else {
                                Some(4) // Skill05 呦鸣
                            }
                        } else {
                            state.xuanlu_turn_flag = 3;
                            state.ai_flag = 1;
                            if ctx.xuanlu_twig_counts[1] < 1 {
                                Some(1) // Skill02 衔枝•缃叶
                            } else {
                                Some(4) // Skill05 呦鸣
                            }
                        }
                    }
                    _ => {
                        if state.ai_flag == 1 {
                            state.ai_flag = 2;
                            Some(5) // Skill06 绾风
                        } else {
                            state.xuanlu_turn_flag = 1;
                            state.ai_flag = 1;
                            Some(6) // Skill07 蕉覆
                        }
                    }
                }
            }
        }
        // 2022080 缃叶之梢: 1: Skill02 Counter -> 2; 2: (!boss_atk_buff? Skill01 Buff : Skill03 Attack).
        EliteAiKind::XuanluYellowTwig => {
            if state.ai_flag == 1 {
                state.ai_flag = 2;
                Some(1) // Skill02 反击姿态
            } else if !ctx.xuanlu_boss_has_atk_buff {
                Some(0) // Skill01 +20% ATK Buff
            } else {
                Some(2) // Skill03 雷击
            }
        }
        // 2022100 嘉实之梢: 1: Skill01 (1st fruit) -> 2; 2: Skill02 (2nd fruit -> Ebon Deer Ultra).
        EliteAiKind::XuanluFruitTwig => {
            if state.ai_flag == 1 {
                state.ai_flag = 2;
                Some(0)
            } else {
                Some(1)
            }
        }
        // 2034010 步离战首•呼雷: 2 actions/turn.
        // Normal / Phase 1 (1..4): Skill01 -> Skill02 -> Skill01 -> Skill03 -> 1.
        // Phase 2 Moon Rage (5..10): Skill04 -> Skill02 -> Skill01 -> Skill02 -> Skill01 -> Skill03 -> 5.
        EliteAiKind::HoolayBoss => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01 碎剑为牙
            }
            2 => {
                state.ai_flag = 3;
                Some(1) // Skill02 斩铁成爪
            }
            3 => {
                state.ai_flag = 4;
                Some(0) // Skill01 碎剑为牙
            }
            4 => {
                state.ai_flag = 1;
                Some(2) // Skill03 雷动风咆
            }
            5 => {
                state.ai_flag = 6;
                Some(3) // Skill04 裂地三舍，寸草不留
            }
            6 => {
                state.ai_flag = 7;
                Some(1) // Skill02 斩铁成爪
            }
            7 => {
                state.ai_flag = 8;
                Some(0) // Skill01 碎剑为牙
            }
            8 => {
                state.ai_flag = 9;
                Some(1) // Skill02 斩铁成爪
            }
            9 => {
                state.ai_flag = 10;
                Some(0) // Skill01 碎剑为牙
            }
            _ => {
                state.ai_flag = 5;
                Some(2) // Skill03 雷动风咆
            }
        },
        // 8024011 虫群•真蛰虫: 2 actions/turn, 2 phases (Monster_SW_Boss_00_AI).
        // Phase 1: 1:(<5 enemies ? Skill04 繁殖 : Skill03 飓风)->2; 2:Skill01->3; 3:Skill03->4;
        //          4:Skill01->5; 5:Skill02 战争兵器->6; 6:Skill03->1.
        // Phase 2: 1..3 same; 4:(has_more ? Skill01 keep 4 : <3 enemies ? Skill02->7 : Skill05 指挥准备->5);
        //          5:(living_swarm_teammates<1 ? Skill07 : Skill06 虫群突袭)->6; 6:Skill02->1; 7:Skill01->1.
        EliteAiKind::TrueStingBoss => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        if ctx.living_dark_team_count < 5 {
                            Some(3) // Skill04 繁殖
                        } else {
                            Some(2) // Skill03 飓风
                        }
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(0) // Skill01 作战时刻
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(2) // Skill03 飓风
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(0) // Skill01 作战时刻
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(1) // Skill02 战争兵器
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(2) // Skill03 飓风
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        if ctx.living_dark_team_count < 5 {
                            Some(3) // Skill04 繁殖
                        } else {
                            Some(2) // Skill03 飓风
                        }
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(0) // Skill01 作战时刻
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(2) // Skill03 飓风
                    }
                    4 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 4;
                            Some(0) // Skill01 作战时刻
                        } else if ctx.living_dark_team_count < 3 {
                            state.ai_flag = 7;
                            Some(1) // Skill02 战争兵器
                        } else {
                            state.ai_flag = 5;
                            Some(4) // Skill05 指挥准备
                        }
                    }
                    5 => {
                        state.ai_flag = 6;
                        if ctx.living_swarm_teammates < 1 {
                            Some(6) // Skill07 虫群突袭 (solo)
                        } else {
                            Some(5) // Skill06 虫群突袭 (swarm)
                        }
                    }
                    6 => {
                        state.ai_flag = 1;
                        Some(1) // Skill02 战争兵器
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(0) // Skill01 作战时刻
                    }
                }
            }
        }
        // 8025010 碎星王虫•斯喀拉卡巴兹（拟造）: 2 actions/turn, 2 phases (Monster_SW_Boss_01_AI).
        // Phase 1: 1:Skill01->2; 2:Skill03->3; 3:Skill02->4;
        //          4:(has_more ? Skill02 keep 4 : Skill04 孳孽虫甲->5); 5:Skill03->6; 6:Skill01->1.
        // Phase 2: 1:Skill02->2; 2:(has_more ? Skill02 keep 2 : Skill05 孕灾虫甲->3);
        //          3:Skill06 坍星之卵->4; 4:Skill01->1.
        EliteAiKind::StarcrusherSwarmKing => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill01 王虫炮
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(2) // Skill03 热解死光
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(1) // Skill02 辐裂蛰毒
                    }
                    4 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 4;
                            Some(1) // Skill02 辐裂蛰毒
                        } else {
                            state.ai_flag = 5;
                            Some(3) // Skill04 孳孽虫甲
                        }
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(2) // Skill03 热解死光
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(0) // Skill01 王虫炮
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(1) // Skill02 辐裂蛰毒
                    }
                    2 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 2;
                            Some(1) // Skill02 辐裂蛰毒
                        } else {
                            state.ai_flag = 3;
                            Some(4) // Skill05 孕灾虫甲
                        }
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(5) // Skill06 坍星之卵
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(0) // Skill01 王虫炮
                    }
                }
            }
        }
        // 3024030 示死祸源：深魇蝗灾 (Monster_W3_Sam_01_AI): 1 phase, 2 actions/turn.
        // AIFlag 1:Skill01Pre->2; 2:Skill04 变身->3; 3:Skill03 超单攻->4; 4:Skill06 提速->5;
        // 5:Skill01 单攻->6; 6:Skill02 扩散->3; 7:Skill05 群攻(死灭本能满)->5.
        EliteAiKind::SamSwarmBoss => match state.ai_flag {
            1 => {
                state.ai_flag = 2;
                Some(0) // Skill01Pre
            }
            2 => {
                state.ai_flag = 3;
                Some(4) // Skill04 分裂，腐化，吞吃
            }
            3 => {
                state.ai_flag = 4;
                Some(3) // Skill03 侵掠，撕碎，进食
            }
            4 => {
                state.ai_flag = 5;
                Some(6) // Skill06 原始饥饿
            }
            5 => {
                state.ai_flag = 6;
                Some(1) // Skill01 恶变鞘翅
            }
            6 => {
                state.ai_flag = 3;
                Some(2) // Skill02 饕虐外肢
            }
            7 => {
                state.ai_flag = 5;
                Some(5) // Skill05 荒潮到临，蝗灾示死
            }
            _ => {
                state.ai_flag = 2;
                Some(0)
            }
        },
        // 3025010 「齐响诗班」神主日 (Monster_W3_Sunday_00_AI): 3 phases, 2 actions/turn (P1-2), 1/turn (P3).
        // P1: 1:Skill01->2; 2:Skill04 渐快->3; 3:(active_echoes>=1 ? Skill05 : Skill052)->4;
        //     4:Skill02->5; 5:Skill01->6; 6:Skill03 在梦中的->1.
        // P2: 1|8:Skill01->+1; 2:Skill07 渐宽广->3; 9:Skill07->5; 3|5:Skill02->+1; 4:Skill03->5;
        //     6:(OneMore ? Skill02 keep 6 : Skill042 渐强->7); 7:Skill06 暴风骤雨的->1.
        // P3: (!time_pause || counter>=1) -> Skill09 太初有道; else -> Skill10 太初有为 (AIFlag=1).
        EliteAiKind::SundayBoss => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 | 5 => {
                        state.ai_flag = state.ai_flag.saturating_add(1);
                        Some(0) // Skill01 幽雅的
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(3) // Skill04 渐快
                    }
                    3 => {
                        state.ai_flag = 4;
                        if ctx.sunday_active_echoes >= 1 {
                            Some(5) // Skill05 翩翩起舞的
                        } else {
                            Some(6) // Skill052 施放失败
                        }
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(1) // Skill02 庄严的
                    }
                    6 => {
                        state.ai_flag = 1;
                        Some(2) // Skill03 在梦中的
                    }
                    _ => {
                        state.ai_flag = 2;
                        Some(0)
                    }
                }
            } else if state.boss_phase == 2 {
                match state.ai_flag {
                    1 | 8 => {
                        state.ai_flag = state.ai_flag.saturating_add(1);
                        Some(0) // Skill01 幽雅的
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(8) // Skill07 渐宽广
                    }
                    9 => {
                        state.ai_flag = 5;
                        Some(8) // Skill07 渐宽广
                    }
                    3 | 5 => {
                        state.ai_flag = state.ai_flag.saturating_add(1);
                        Some(1) // Skill02 庄严的
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(2) // Skill03 在梦中的
                    }
                    6 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 6;
                            Some(1) // Skill02 庄严的 (OneMore)
                        } else {
                            state.ai_flag = 7;
                            Some(4) // Skill042 渐强
                        }
                    }
                    7 => {
                        state.ai_flag = 1;
                        Some(7) // Skill06 暴风骤雨的
                    }
                    _ => {
                        state.ai_flag = 2;
                        Some(0)
                    }
                }
            } else if !state.sunday_time_pause_active || state.sunday_time_pause_counter >= 1 {
                Some(9) // Skill09 太初有道
            } else {
                state.ai_flag = 1;
                Some(10) // Skill10 太初有为
            }
        }
        // 3024010 银枝: 2 actions/turn, 2 phases (Monster_W2_Argenti_00_AI).
        // Skills: 0=Skill01 虔诚, 1=Skill02 渐臻虔诚, 2=Skill03 枪与盾(P1), 3=Skill04 坚韧灵魂,
        //         4=Skill05 纯美的勇气赞歌, 5=Skill07 枪与盾(P2).
        EliteAiKind::ArgentiBoss => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        if ctx.living_teammates >= 4 {
                            if ctx.has_unsoulfreed_statue {
                                Some(3) // Skill04 坚韧灵魂
                            } else {
                                Some(1) // Skill02 渐臻虔诚
                            }
                        } else {
                            Some(2) // Skill03 枪与盾
                        }
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(0) // Skill01 虔诚
                    }
                    3 => {
                        state.ai_flag = 4;
                        if ctx.living_teammates < 1 {
                            Some(1) // Skill02 渐臻虔诚
                        } else if ctx.has_unsoulfreed_statue {
                            Some(3) // Skill04 坚韧灵魂
                        } else {
                            Some(1) // Skill02 渐臻虔诚
                        }
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(4) // Skill05 纯美的勇气赞歌
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(0) // Skill01 虔诚
                    }
                    6 => {
                        state.ai_flag = 7;
                        Some(1) // Skill02 渐臻虔诚
                    }
                    7 => {
                        state.ai_flag = 8;
                        if ctx.living_teammates >= 4 {
                            if ctx.has_unsoulfreed_statue {
                                Some(3) // Skill04 坚韧灵魂
                            } else {
                                Some(1) // Skill02 渐臻虔诚
                            }
                        } else {
                            Some(2) // Skill03 枪与盾
                        }
                    }
                    8 => {
                        state.ai_flag = 9;
                        Some(0) // Skill01 虔诚
                    }
                    9 => {
                        state.ai_flag = 10;
                        if ctx.living_teammates < 1 {
                            Some(0) // Skill01 虔诚
                        } else if ctx.has_unsoulfreed_statue {
                            Some(3) // Skill04 坚韧灵魂
                        } else {
                            Some(0) // Skill01 虔诚
                        }
                    }
                    10 => {
                        state.ai_flag = 11;
                        Some(1) // Skill02 渐臻虔诚
                    }
                    11 => {
                        state.ai_flag = 12;
                        Some(0) // Skill01 虔诚
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(4) // Skill05 纯美的勇气赞歌
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        if ctx.living_teammates >= 4 {
                            Some(0) // Skill01 虔诚
                        } else {
                            Some(5) // Skill07 枪与盾 (Phase 2)
                        }
                    }
                    2 => {
                        state.ai_flag = 3;
                        if ctx.living_teammates < 1 {
                            Some(0) // Skill01 虔诚
                        } else if ctx.has_unsoulfreed_statue {
                            Some(3) // Skill04 坚韧灵魂
                        } else {
                            Some(0) // Skill01 虔诚
                        }
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(1) // Skill02 渐臻虔诚
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(4) // Skill05 纯美的勇气赞歌
                    }
                    5 => {
                        state.ai_flag = 6;
                        if ctx.living_teammates < 1 {
                            Some(0) // Skill01 虔诚
                        } else if ctx.has_unsoulfreed_statue {
                            Some(3) // Skill04 坚韧灵魂
                        } else {
                            Some(0) // Skill01 虔诚
                        }
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(4) // Skill05 纯美的勇气赞歌
                    }
                }
            }
        }
        // 8034010 「石心十人」诡弈砂金: 2 actions/turn, 2 phases (Monster_W3_Aventurine_00_AI).
        // Skills: 0=Skill01 押以重注, 1=Skill02 分散投资, 2=Skill03 点数喷泉,
        //         3=Skill04 对赌时刻(P1), 4=Skill05 豪赌盛宴(P2), 5=Skill07 胜者通杀(P2).
        EliteAiKind::AventurineBoss => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill01 押以重注
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(2) // Skill03 点数喷泉
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(1) // Skill02 分散投资
                    }
                    _ => {
                        if ctx.has_more_actions {
                            state.ai_flag = 4;
                            Some(0) // Skill01 押以重注
                        } else {
                            state.ai_flag = 1;
                            Some(3) // Skill04 对赌时刻
                        }
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(1) // Skill02 分散投资
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(0) // Skill01 押以重注
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(2) // Skill03 点数喷泉
                    }
                    4 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 4;
                            Some(1) // Skill02 分散投资
                        } else {
                            state.ai_flag = 5;
                            Some(4) // Skill05 豪赌盛宴
                        }
                    }
                    5 => {
                        state.ai_flag = 6;
                        if ctx.aventurine_has_gamble_losers {
                            Some(5) // Skill07 胜者通杀
                        } else {
                            Some(0) // Skill01 押以重注
                        }
                    }
                    6 => {
                        state.ai_flag = 3;
                        Some(1) // Skill02 分散投资
                    }
                    _ => {
                        state.ai_flag = 2;
                        Some(1) // Skill02 分散投资
                    }
                }
            }
        }
        // 3014020 忆域迷因「何物朝向死亡」: 2-phase Boss, 2 actions/turn (Monster_W3_Death_00_AI).
        // Skills: [0]=Skill01 葬仪之吻, [1]=Skill02 沦没黑雨, [2]=Skill03 锋锐悼词,
        //         [3]=Skill04 光明消歇, [4]=Skill06 步入良夜, [5]=Skill07 如水逝于水中.
        EliteAiKind::DeathMemeBoss => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.death_used_eulogy_in_cycle = false;
                        state.ai_flag = 2;
                        Some(1) // Skill02 沦没黑雨
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(0) // Skill01 葬仪之吻
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(0) // Skill01 葬仪之吻
                    }
                    4 => {
                        state.ai_flag = 5;
                        if state.death_sunset_active {
                            Some(0) // Skill01 葬仪之吻
                        } else {
                            Some(3) // Skill04 光明消歇
                        }
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(1) // Skill02 沦没黑雨
                    }
                    _ => {
                        state.ai_flag = 1;
                        if ctx.living_teammates < 1 && !state.death_used_eulogy_in_cycle {
                            state.death_used_eulogy_in_cycle = true;
                            Some(2) // Skill03 锋锐悼词
                        } else {
                            Some(0) // Skill01 葬仪之吻
                        }
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(4) // Skill06 步入良夜 (ends turn)
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(5) // Skill07 如水逝于水中
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(0) // Skill01 葬仪之吻
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(0) // Skill01 葬仪之吻
                    }
                    5 => {
                        state.ai_flag = 6;
                        if ctx.living_teammates < 1 {
                            Some(2) // Skill03 锋锐悼词
                        } else {
                            Some(1) // Skill02 沦没黑雨
                        }
                    }
                    6 => {
                        state.ai_flag = 7;
                        Some(1) // Skill02 沦没黑雨
                    }
                    _ => {
                        state.ai_flag = 1;
                        state.death_end_turn_after_action = true;
                        Some(0) // Skill01 葬仪之吻 (removes OneMorePerTurn)
                    }
                }
            }
        }
        // 3012030 永眠墓碣: never acts (301203002 一切逝去的时间).
        EliteAiKind::DeathTomb => Some(0),
        // 3024020 「星核猎手」萨姆: 1-phase Boss, Monster_W3_Sam_00_AI.
        // Skills: [0]=Skill01 轰炎推进, [1]=Skill02 天火, [2]=Skill03 焦土作战,
        //         [3]=Skill04 次级燃烧, [4]=Skill05 超新星过载.
        EliteAiKind::SamBoss => {
            if !state.enhanced_state {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(1) // Skill02 BHF-天火
                    }
                    _ => {
                        state.ai_flag = 0;
                        Some(3) // Skill04 DHGDR-次级燃烧
                    }
                }
            } else {
                match state.ai_flag {
                    0 => {
                        state.ai_flag = 3;
                        Some(1) // Skill02 BHF-天火 (强化)
                    }
                    1 => {
                        state.ai_flag = 2;
                        Some(2) // Skill03 BBHF-焦土作战
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(1) // Skill02 BHF-天火 (强化)
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(0) // Skill01 BHF-轰炎推进
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(4) // Skill05 DHGDR-超新星过载
                    }
                }
            }
        }
        // 4015011 至高，至阳，天空的化身 (Aquila): 3-phase BigBoss, Monster_W4_DawnsEye_00_AI.
        // Skills:
        //   P1: [0]=Skill01P1 击三千里之火, [1]=Skill02P1 抟九万里之炎, [2]=Skill03P1 止长昼月之息,
        //       [3]=Skill04P1 烜，若垂天之云, [4]=Skill05P1 怒，焚晨昏日星
        //   P2: [5]=Skill01P2 鸣三千里之雷, [6]=Skill02P2 策九万里之电, [7]=Skill03P2 落机缘月之光,
        //       [8]=Skill04P2 霆，如山摇海倾, [9]=Skill05P2 愤，破昼夜长空
        //   P3: [10]=Skill01P3 自灰烬彼岸, [11]=Skill02P3 落灭死残星, [12]=Skill03P3 张怖寂魔眼,
        //       [13]=Skill04P3 烬灰死寂•诸神屠灭
        EliteAiKind::AquilaBoss => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill01P1
                    }
                    2 => {
                        state.ai_flag = if ctx.has_more_actions { 7 } else { 3 };
                        Some(1) // Skill02P1
                    }
                    7 => {
                        state.ai_flag = 3;
                        Some(0) // Skill01P1
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(2) // Skill03P1
                    }
                    4 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 8;
                            Some(2) // Skill03P1
                        } else {
                            state.ai_flag = 5;
                            Some(3) // Skill04P1
                        }
                    }
                    8 => {
                        state.ai_flag = 5;
                        Some(3) // Skill04P1
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(4) // Skill05P1
                    }
                }
            } else if state.boss_phase == 2 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(5) // Skill01P2
                    }
                    2 => {
                        state.ai_flag = if ctx.has_more_actions { 7 } else { 3 };
                        Some(6) // Skill02P2
                    }
                    7 => {
                        state.ai_flag = 3;
                        Some(5) // Skill01P2
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(7) // Skill03P2
                    }
                    4 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 8;
                            Some(7) // Skill03P2
                        } else {
                            state.ai_flag = 5;
                            Some(8) // Skill04P2
                        }
                    }
                    8 => {
                        state.ai_flag = 5;
                        Some(8) // Skill04P2
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(9) // Skill05P2
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 2;
                            Some(11) // Skill02P3
                        } else {
                            state.ai_flag = 1;
                            Some(10) // Skill01P3
                        }
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(10) // Skill01P3
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(11) // Skill02P3
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(12) // Skill03P3
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(13) // Skill04P3
                    }
                }
            }
        }
        EliteAiKind::AquilaPart => Some(0),
        EliteAiKind::AquilaCrow => Some(0),
        // 4034010 至黑之剑，盗火行者 (Flame Reaver): 2-phase LittleBoss, Monster_W4_FireProwler_00_AI.
        // Skills: [0]=Skill01 亡死的黑云, [1]=Skill02 将尽的命数, [2]=Skill03 相混的道途,
        //         [3]=Skill06 幽冥的悼念, [4]=Skill05 却是必要的苦难, [5]=Skill04 沉默的悲叹,
        //         [6]=Skill07 莫因舍弃而哭泣.
        EliteAiKind::FlameReaverBoss => {
            let pick_alt = |st: &mut EnemyRuntimeState| -> usize {
                if st.flame_reaver_skill_flag == 1 {
                    st.flame_reaver_skill_flag = 2;
                    0 // Skill01 亡死的黑云
                } else {
                    st.flame_reaver_skill_flag = 1;
                    1 // Skill02 将尽的命数
                }
            };
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(pick_alt(state))
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(pick_alt(state))
                    }
                    3 => {
                        if ctx.living_own_summons > 0 {
                            state.ai_flag = 4;
                            Some(2) // Skill03 相混的道途
                        } else {
                            state.ai_flag = 2;
                            Some(pick_alt(state))
                        }
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(3) // Skill06 幽冥的悼念
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(3) // Skill06 幽冥的悼念
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(4) // Skill05 却是必要的苦难
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(pick_alt(state))
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(2) // Skill03 相混的道途
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(3) // Skill06 幽冥的悼念
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(5) // Skill04 沉默的悲叹
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(6) // Skill07 莫因舍弃而哭泣
                    }
                }
            }
        }
        EliteAiKind::FlameReaverVessel => Some(0),
        // 4035010 反造物主，流溢之恨: 3-phase Boss, 1 action/turn (Monster_W4_IronTombCore_00_AI).
        // Skills: 0=Skill01 掷下血与伤, 1=Skill02 编织受难与死亡, 2=Skill03 莫要臣服暴政,
        //         3=Skill04 莫要困毙洞中, 4=Skill05 神的冠冕将要粉碎, 5=Skill06 灵的囚笼必遭焚毁,
        //         6=Skill07 去反抗，去毁灭, 7=Skill08 烧尽神国，弃绝世界.
        EliteAiKind::AntiCreatorCore => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill01
                    }
                    2 => {
                        state.ai_flag = 3;
                        if state.anti_creator_part01_charge {
                            Some(2) // Skill03 莫要臣服暴政
                        } else {
                            Some(0) // Skill01
                        }
                    }
                    3 => {
                        state.ai_flag = 4;
                        if state.anti_creator_part00_charge {
                            Some(3) // Skill04 莫要困毙洞中
                        } else {
                            Some(0) // Skill01
                        }
                    }
                    _ => {
                        state.ai_flag = 2;
                        Some(1) // Skill02
                    }
                }
            } else if state.boss_phase == 2 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(1) // Skill02
                    }
                    2 => {
                        state.ai_flag = 3;
                        if state.anti_creator_part01_charge {
                            Some(4) // Skill05 神的冠冕将要粉碎
                        } else {
                            Some(0) // Skill01
                        }
                    }
                    3 => {
                        state.ai_flag = 4;
                        if state.anti_creator_part00_charge {
                            Some(5) // Skill06 灵的囚笼必遭焚毁
                        } else {
                            Some(0) // Skill01
                        }
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(0) // Skill01
                    }
                }
            } else {
                match state.ai_flag {
                    0 => {
                        state.ai_flag = 1;
                        if state.anti_creator_skill07_charging {
                            Some(7) // Skill08 烧尽神国，弃绝世界
                        } else {
                            Some(1) // Skill02
                        }
                    }
                    1 => {
                        state.ai_flag = 2;
                        Some(1) // Skill02
                    }
                    2 => {
                        state.ai_flag = 3;
                        if state.anti_creator_part01_charge {
                            Some(4) // Skill05
                        } else {
                            Some(0) // Skill01
                        }
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(6) // Skill07 去反抗，去毁灭
                    }
                    4 => {
                        state.ai_flag = 5;
                        if state.anti_creator_skill07_charging {
                            Some(7) // Skill08
                        } else {
                            Some(1) // Skill02
                        }
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(1) // Skill02
                    }
                    6 => {
                        state.ai_flag = 7;
                        if state.anti_creator_part00_charge {
                            Some(5) // Skill06
                        } else {
                            Some(0) // Skill01
                        }
                    }
                    _ => {
                        state.ai_flag = 0;
                        Some(6) // Skill07
                    }
                }
            }
        }
        // 4032060 被囚禁的秘所思: Skills: 0=Skill01(P1), 1=Skill02(P1 charge), 2=Skill03(P2/3),
        // 3=Skill022(P2/3 charge), 4=PassiveSkill01 永劫回归(P2/3 recover from 重创).
        EliteAiKind::AntiCreatorPartMythos => {
            if state.anti_creator_part_broken {
                if state.boss_phase >= 2 {
                    return Some(4);
                }
                return None;
            }
            let use_charge = state.ai_flag.is_multiple_of(2);
            state.ai_flag = if use_charge { 1 } else { 2 };
            if state.boss_phase <= 1 {
                Some(if use_charge { 1 } else { 0 })
            } else {
                Some(if use_charge { 3 } else { 2 })
            }
        }
        // 4032070 被操弄的逻各斯: Skills: 0=Skill01(P1), 1=Skill02(P1 charge), 2=Skill03(P2/3),
        // 3=Skill04(P2/3 AoE -1 SP), 4=Skill022(P2/3 charge), 5=PassiveSkill01 永劫回归.
        EliteAiKind::AntiCreatorPartLogos => {
            if state.anti_creator_part_broken {
                if state.boss_phase >= 2 {
                    return Some(5);
                }
                return None;
            }
            if state.boss_phase <= 1 {
                let use_charge = state.ai_flag.is_multiple_of(2);
                state.ai_flag = if use_charge { 1 } else { 2 };
                Some(if use_charge { 1 } else { 0 })
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(2) // Skill03 抹除谬误虚妄
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(4) // Skill022 一场愚者的忤逆
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(3) // Skill04 大破大立
                    }
                }
            }
        }
        // 4035020 铁墓，反诺斯，灵知的葬仪: standalone mode escalates 「智识」的陨落.
        EliteAiKind::IrontombPhantom => {
            if state.irontomb_linked_to_core {
                None
            } else {
                Some(0)
            }
        }
        // 4014010 蛮神，疯王，纷争的化身 (Monster_W4_Nikadory_00_AI):
        // 2-phase Boss, 2 actions/turn. Initial AIFlag = 1.
        // Phase 1: 1->Skill01(0)->2->Skill03(4)->3->Skill04(6)->4->Skill05(8)->5->Skill02(2)->2
        // Phase 2: 1->Skill12(3)->2->Skill13(5)->3->Skill14(7)->4->(OneMore? Skill12(3) keep 4 : Skill05(8)->5)->5->Skill06(9)->6->Skill11(1)->1
        EliteAiKind::NikadorBoss => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill01 曾为苍穹的雷枪
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(4) // Skill03 那战火漫无边际
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(6) // Skill04 那矛尖刺入天帷
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(8) // Skill05 不磨不灭的灾厄
                    }
                    _ => {
                        state.ai_flag = 2;
                        Some(2) // Skill02 劈断冥河的湍流
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(3) // Skill12 将生者掀入死水
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(5) // Skill13 点燃高山的坟堆
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(7) // Skill14 令昼与夜都焚毁
                    }
                    4 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 4;
                            Some(3) // Skill12 (wait for 2nd action to cast Skill05)
                        } else {
                            state.ai_flag = 5;
                            Some(8) // Skill05 不磨不灭的灾厄
                        }
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(9) // Skill06 千邦荡平，万军成灰
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(1) // Skill11 撕裂大地的脊髓
                    }
                }
            }
        }
        // 4014030 冥魂渡者，死龙残躯，玻吕刻斯 (Monster_W4_Pollux_00_AI):
        // 2-phase Boss, 1 action/turn. Initial AIFlag = 0.
        // Phase 1: 100->Skill05(4)->255(-1); 0->Skill01(0)->1->Skill03(2)->2->Skill02(1)
        //          ->3->(no PartStrong && pool>10% && living arm ? Skill04(3) : Skill01(0))->4->Skill03(2)->5->Skill02(1)->0
        // Phase 2: 100->Skill05(4)->7; 7->(pool>0 ? Skill06(5)->255(-1) : Skill02(1)->0);
        //          0->(no PartStrong && pool>10% && living arm ? Skill04(3) : Skill01(0))->1->Skill03(2)->2->Skill02(1)
        //          ->3->(no PartStrong && pool>10% && living arm ? Skill04(3) : Skill01(0))->4->Skill03(2)->5->Skill02(1)->0
        EliteAiKind::PolluxBoss => {
            let can_empower_arms = state.pollux_part_strong_turns == 0
                && state.pollux_blood_pool_bp > 1_000
                && ctx.living_own_summons > 0;
            if state.ai_flag == 100 {
                if state.boss_phase <= 1 {
                    state.ai_flag = 255;
                } else {
                    state.ai_flag = 7;
                }
                return Some(4); // Skill05 于痛苦的芬芳中死去
            }
            if state.boss_phase >= 2 && state.ai_flag == 7 {
                if state.pollux_blood_pool_bp > 0 {
                    state.ai_flag = 255;
                    return Some(5); // Skill06 死亡想要更多的死亡
                } else {
                    state.ai_flag = 0;
                    return Some(1); // Skill02 长眠者厚土安葬
                }
            }
            if state.ai_flag == 255 {
                state.ai_flag = 0;
                return Some(1); // Skill02 (fallback after Fragrance cycle)
            }
            match state.ai_flag {
                0 => {
                    state.ai_flag = 1;
                    if state.boss_phase >= 2 && can_empower_arms {
                        Some(3) // Skill04 苦涩送来迟到的死讯
                    } else {
                        Some(0) // Skill01 沦殁者攫手挽留
                    }
                }
                1 => {
                    state.ai_flag = 2;
                    Some(2) // Skill03 辞世者临别哀悼
                }
                2 => {
                    state.ai_flag = 3;
                    Some(1) // Skill02 长眠者厚土安葬
                }
                3 => {
                    state.ai_flag = 4;
                    if can_empower_arms {
                        Some(3) // Skill04 苦涩送来迟到的死讯
                    } else {
                        Some(0) // Skill01 沦殁者攫手挽留
                    }
                }
                4 => {
                    state.ai_flag = 5;
                    Some(2) // Skill03 辞世者临别哀悼
                }
                _ => {
                    state.ai_flag = 0;
                    Some(1) // Skill02 长眠者厚土安葬
                }
            }
        }
        // 4012070 / 4012071 哀悯长臂 (Pollux summons):
        // Uses empowered Skill02 死者不应躲避 while 【迟到的死讯】 is active, else Skill01 生者不应逃离.
        EliteAiKind::PolluxArm => {
            if state.pollux_arm_empowered_turns > 0 {
                state.pollux_arm_empowered_turns =
                    state.pollux_arm_empowered_turns.saturating_sub(1);
                Some(1) // Skill02 死者不应躲避
            } else {
                Some(0) // Skill01 生者不应逃离
            }
        }
        // 4044010 第一位天才，隐德来希，赞达尔 (Monster_W4_Theoroi_00_AI):
        // Single HP bar MultiForm Boss, 2 actions/turn (OneMorePerTurn).
        // Form 1 (演化形态): 1:Skill01->2; 2:(teammates<1? Skill04 : Skill02)->3;
        // 3:Skill04->4; 4:(OneMore? Skill01->4 : Skill03->1).
        // Form 2 (论证形态): 1:Skill12->2; 2:(OneMore? Skill14->2 : Skill13->3);
        // 3:Skill11->4; 4:Skill14->5; 5:Skill11->6; 6:Skill13->3.
        EliteAiKind::ZandarBoss => {
            if !state.zandar_phase2 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill01 天球偏移论
                    }
                    2 => {
                        state.ai_flag = 3;
                        if ctx.living_teammates < 1 {
                            Some(3) // Skill04 虚数几何演绎法
                        } else {
                            Some(1) // Skill02 潜能实现猜想
                        }
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(3) // Skill04 虚数几何演绎法
                    }
                    _ => {
                        if ctx.has_more_actions {
                            state.ai_flag = 4;
                            Some(0) // Skill01 天球偏移论
                        } else {
                            state.ai_flag = 1;
                            Some(2) // Skill03 智识的二律背反
                        }
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(6) // Skill12 DEFRAG 生命优化
                    }
                    2 if ctx.has_more_actions => {
                        state.ai_flag = 2;
                        Some(8) // Skill14 FORMAT 故障空间
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(5) // Skill11 DEL 入侵变量
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(8) // Skill14 FORMAT 故障空间
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(5) // Skill11 DEL 入侵变量
                    }
                    _ => {
                        state.ai_flag = 3;
                        Some(7) // Skill13 创生&&毁灭
                    }
                }
            }
        }
        // 4064010 金血忆灵•裁定忘却之形 (Monster_W4_Serpent_01_AI):
        // 2-phase Boss, 2 actions/turn (OneMorePerTurn), 4 toughness layers (StanceCount=4).
        // Priority: P2 AIFlag=4 (score 1.5) -> Skill07->5;
        // Charge01 + AttackFlag=1 (score 1.0) -> Skill01;
        // Charge01 + AttackFlag=2 (score 1.0) -> Skill04;
        // P1: 1:Skill03->2; 2:(all_enemies<5? Skill02 : Skill05)->3; 3:(all_enemies<5? Skill02 : Skill05)->4; 4:Skill05->1.
        // P2: 1:Skill05->2; 2:Skill02->3; 3:(OneMore? Skill06->4 : Skill05->3);
        // 4:Skill07->5; 5:Skill03->6; 6:(all_enemies<5? Skill02 : Skill05)->7;
        // 7:(all_enemies<5? Skill02 : Skill05)->8; 8:(OneMore? Skill06->4 : Skill05->3).
        EliteAiKind::JudgeOfOblivionBoss => {
            if state.boss_phase >= 2 && state.ai_flag == 4 {
                state.ai_flag = 5;
                return Some(6); // Skill07 罪血枭首
            }
            if state.judge_of_oblivion_charge01_turns > 0 {
                if state.judge_of_oblivion_attack_flag == 1 {
                    state.judge_of_oblivion_attack_flag = 0;
                    return Some(0); // Skill01 罪血嚼齿
                }
                if state.judge_of_oblivion_attack_flag == 2 {
                    state.judge_of_oblivion_attack_flag = 0;
                    return Some(3); // Skill04 罪血锯刑
                }
            }
            let can_summon = ctx.living_teammates.saturating_add(1) < 5;
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(2) // Skill03 罪血眈视
                    }
                    2 => {
                        state.ai_flag = 3;
                        if can_summon {
                            Some(1) // Skill02 执刑就位
                        } else {
                            Some(4) // Skill05 罪血钳刑
                        }
                    }
                    3 => {
                        state.ai_flag = 4;
                        if can_summon {
                            Some(1) // Skill02 执刑就位
                        } else {
                            Some(4) // Skill05 罪血钳刑
                        }
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(4) // Skill05 罪血钳刑
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(4) // Skill05 罪血钳刑
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(1) // Skill02 执刑就位
                    }
                    3 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 4;
                            Some(5) // Skill06 指名祸首
                        } else {
                            state.ai_flag = 3;
                            Some(4) // Skill05 罪血钳刑
                        }
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(2) // Skill03 罪血眈视
                    }
                    6 => {
                        state.ai_flag = 7;
                        if can_summon {
                            Some(1) // Skill02 执刑就位
                        } else {
                            Some(4) // Skill05 罪血钳刑
                        }
                    }
                    7 => {
                        state.ai_flag = 8;
                        if can_summon {
                            Some(1) // Skill02 执刑就位
                        } else {
                            Some(4) // Skill05 罪血钳刑
                        }
                    }
                    _ => {
                        if ctx.has_more_actions {
                            state.ai_flag = 4;
                            Some(5) // Skill06 指名祸首
                        } else {
                            state.ai_flag = 3;
                            Some(4) // Skill05 罪血钳刑
                        }
                    }
                }
            }
        }
        // 5014010 火花大会@Official (Monster_W5_Vtuber_00_AI):
        // skills: 0=Skill01(网络对线！), 1=Skill02(节奏带起来！), 2=Skill03(抬你上麦！), 3=Skill04(推流)
        EliteAiKind::SparkleConBoss => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    0 => {
                        state.ai_flag = 1;
                        Some(1) // Skill02
                    }
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill01
                    }
                    2 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 2;
                            Some(1) // Skill02
                        } else {
                            state.ai_flag = 3;
                            Some(2) // Skill03 抬你上麦！
                        }
                    }
                    3 => {
                        state.ai_flag = 3;
                        Some(3) // Skill04 推流
                    }
                    _ => {
                        state.ai_flag = 0;
                        Some(0) // Skill01
                    }
                }
            } else {
                match state.ai_flag {
                    0 => {
                        state.ai_flag = 1;
                        Some(0) // Skill01
                    }
                    1 => {
                        state.ai_flag = 2;
                        Some(1) // Skill02
                    }
                    2 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 2;
                            Some(0) // Skill01
                        } else {
                            state.ai_flag = 3;
                            Some(2) // Skill03 抬你上麦！
                        }
                    }
                    3 => {
                        state.ai_flag = 3;
                        Some(3) // Skill04 推流
                    }
                    _ => {
                        state.ai_flag = 0;
                        Some(1) // Skill02
                    }
                }
            }
        }
        // 5012070 1号输出端 / 5012080 2号输出端: single action (涨粉 / 掉粉)
        EliteAiKind::SparkleConOutputNode => Some(0),
        // 5014011 直播小助手: alternates Skill01 (网络对线！) and Skill02 (节奏带起来！)
        EliteAiKind::SparkleConAssistant => {
            let idx = usize::from(state.ai_flag % 2);
            state.ai_flag = state.ai_flag.wrapping_add(1);
            Some(idx)
        }
        // 5014020 合金机铠•帕姆王 (Monster_W5_Pam_00_AI):
        // skills: 0=Skill01(灵魂修正剪), 1=Skill02(无死角洗涤), 2=Skill03(高温消毒模式),
        //         3=Skill04(强效肥皂泡), 4=Skill05(值日准备中…), 5=Skill06(饱和式大扫除！)
        EliteAiKind::PomPomKingBoss => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill01
                    }
                    2 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 2;
                            Some(0) // Skill01
                        } else {
                            state.ai_flag = 3;
                            Some(2) // Skill03 高温消毒模式
                        }
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(0) // Skill01
                    }
                    4 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 4;
                            Some(0) // Skill01
                        } else {
                            state.ai_flag = 3;
                            Some(1) // Skill02 无死角洗涤
                        }
                    }
                    _ => {
                        state.ai_flag = 2;
                        Some(0) // Skill01
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(3) // Skill04 强效肥皂泡
                    }
                    2 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 2;
                            Some(0) // Skill01
                        } else {
                            state.ai_flag = 3;
                            Some(1) // Skill02 无死角洗涤
                        }
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(1) // Skill02 无死角洗涤
                    }
                    4 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 4;
                            Some(1) // Skill02
                        } else {
                            state.ai_flag = 5;
                            Some(4) // Skill05 值日准备中…
                        }
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(5) // Skill06 饱和式大扫除！
                    }
                    6 => {
                        if ctx.has_more_actions {
                            state.ai_flag = 8;
                            Some(0) // Skill01
                        } else {
                            state.ai_flag = 7;
                            Some(0) // Skill01
                        }
                    }
                    7 => {
                        state.ai_flag = 8;
                        Some(3) // Skill04 强效肥皂泡
                    }
                    8 => {
                        state.ai_flag = 3;
                        Some(1) // Skill02 无死角洗涤
                    }
                    _ => {
                        state.ai_flag = 2;
                        Some(3) // Skill04
                    }
                }
            }
        }
        // 5012120 「合金保姆」: alternates Skill01 (扫除) and Skill02 (泼脏水)
        EliteAiKind::PomPomKingEnemyNanny => {
            let idx = usize::from(state.ai_flag % 2);
            state.ai_flag = state.ai_flag.wrapping_add(1);
            Some(idx)
        }
        EliteAiKind::MurataPainterBoss => {
            // 5014030 始作画者，无量塔绘世 (Monster_W5_Painter_00_AI):
            // 2-phase Boss, 2 actions/turn (OneMore).
            // Skills: 0=Skill01 余烬赤绘, 1=Skill02 炼狱无惨绘, 2=Skill03 炼狱无惨绘•艳墨,
            // 3=Skill05 空想异魔画, 4=Skill06 绝景•吞天无量塔.
            if state.boss_phase <= 1 {
                match (state.ai_flag, ctx.has_more_actions) {
                    (1, true) => Some(0), // Skill01
                    (1, false) => {
                        state.ai_flag = 2;
                        Some(1) // Skill02
                    }
                    (2, true) => Some(3), // Skill05
                    _ => {
                        state.ai_flag = 1;
                        Some(0) // Skill01
                    }
                }
            } else {
                match (state.ai_flag, ctx.has_more_actions) {
                    (1 | 3, true) => Some(3), // Skill05
                    (1 | 3, false) => {
                        state.ai_flag = state.ai_flag.saturating_add(1).min(4);
                        Some(0) // Skill01
                    }
                    (2, true) => Some(0), // Skill01
                    (2, false) => {
                        state.ai_flag = 3;
                        Some(2) // Skill03
                    }
                    (4, _) => {
                        state.ai_flag = 1;
                        Some(4) // Skill06
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(0) // Skill01
                    }
                }
            }
        }
        EliteAiKind::EvilLotusBoss => {
            // 5024010 极乐颠倒•邪愿莲华主 (Monster_W5_Ripper_00_AI):
            // 2-phase Boss, 2 actions/turn (OneMore).
            // Skills: 0=Skill01 空裂刺蕊, 1=Skill03 凶梦汲取, 2=Skill04 邪愿散华,
            // 3=Skill05 待放, 4=Skill06 极乐之拥.
            let drain_or_spike = if ctx.evil_lotus_any_ally_happy_or_puppet {
                1 // Skill03 凶梦汲取
            } else {
                0 // Skill01 空裂刺蕊
            };
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(drain_or_spike)
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(2) // Skill04 邪愿散华
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(drain_or_spike)
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(0) // Skill01 空裂刺蕊
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(drain_or_spike)
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(2) // Skill04 邪愿散华
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(drain_or_spike)
                    }
                    4 => {
                        if ctx.has_more_actions {
                            Some(0) // Skill01 空裂刺蕊
                        } else {
                            state.ai_flag = 5;
                            Some(3) // Skill05 待放 (Charge + Weakness Lock)
                        }
                    }
                    5 => {
                        state.ai_flag = 1;
                        Some(4) // Skill06 极乐之拥
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(drain_or_spike)
                    }
                }
            }
        }
        EliteAiKind::EvilLotusBud => Some(0), // 502201001 初绽
        // 5034010 堕神之血•亚婆离 (Monster_W5_Fallen_00_AI):
        // Phase 1: AIFlag=1 -> Skill05 (Ritual);
        // Phase 2+:
        //   AIFlag=1 -> AIFlag=2, (has non-phantom ally ? Skill01 : Skill02)
        //   AIFlag=2 -> AIFlag=3, Skill02
        //   AIFlag=3 -> AIFlag=1, (has living sprout ? Skill03 : (has_more_actions ? Skill02 : (has non-phantom ally ? Skill01 : Skill02)))
        //   AIFlag=4 -> AIFlag=1, (has non-phantom ally ? Skill01 : Skill02)
        //   AIFlag=5 -> AIFlag=1, Skill04
        EliteAiKind::ApoliBoss => {
            if state.boss_phase <= 1 {
                return Some(4); // Skill05 (Phase 1 Ritual)
            }
            let has_target = ctx.living_allies > 0;
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    if has_target { Some(0) } else { Some(1) }
                }
                2 => {
                    state.ai_flag = 3;
                    Some(1) // Skill02 饥饿的鸣响
                }
                3 => {
                    state.ai_flag = 1;
                    if ctx.living_own_summons > 0 {
                        Some(2) // Skill03 宏观生态系统
                    } else if ctx.has_more_actions {
                        Some(1) // Skill02 饥饿的鸣响
                    } else if has_target {
                        Some(0) // Skill01 猎食标记
                    } else {
                        Some(1)
                    }
                }
                4 => {
                    state.ai_flag = 1;
                    if has_target { Some(0) } else { Some(1) }
                }
                _ => {
                    state.ai_flag = 1;
                    Some(3) // Skill04 万物于我之中
                }
            }
        }
        // 8015030 万色返空主，归寂 (Monster_W5_AsatPramad_00_AI):
        // Phase 1: 1->2 Skill01; 2->3 Skill03; 3->4 Skill04; 4->1 Skill02.
        // Phase 2: 1->2 Skill02; 2->3 Skill03; 3->4 Skill02; 4->5 Skill05;
        //          5->6 Skill04; 6->7 Skill01; 7->8 Skill01; 8->1 Skill05.
        // Phase 3: 1->2 Skill01P3; 2->3 Skill06; 3->4 Skill02P3; 4->1 Skill06.
        EliteAiKind::GuijiBoss => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill01 存在的闹剧
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(4) // Skill03 埋梗时刻
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(5) // Skill04 爆梗狂欢
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(1) // Skill02 讥讽的目光
                    }
                }
            } else if state.boss_phase == 2 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(1) // Skill02 讥讽的目光
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(4) // Skill03 埋梗时刻
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(1) // Skill02 讥讽的目光
                    }
                    4 => {
                        state.ai_flag = 5;
                        Some(6) // Skill05 收束命运的博弈
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(5) // Skill04 爆梗狂欢
                    }
                    6 => {
                        state.ai_flag = 7;
                        Some(0) // Skill01 存在的闹剧
                    }
                    7 => {
                        state.ai_flag = 8;
                        Some(0) // Skill01 存在的闹剧
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(6) // Skill05 收束命运的博弈
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(2) // Skill01P3 虚无的愉悦
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(7) // Skill06 清除存在的球戏
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(3) // Skill02P3 三重的蔑视
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(7) // Skill06 清除存在的球戏
                    }
                }
            }
        }
        // 2035012 业火焚心的影将军 (Monster_W2_Feixiao_00_AI_IF):
        // skills: 0=Skill01(枪刃•剑牙), 1=Skill02(巨钺•铁爪), 2=Skill03(束身天除),
        //         3=Skill07(风胄雷鞮), 4=Skill08(席卷乾圜，气吞坤矩), 5=Skill09(蚀心厉咒).
        // Phase 1: 1->2 Skill09/Skill01; 2->3 Skill03; 3->4 Skill09/Skill01; 4->1 Skill02.
        // Phase 2: 1->2 Skill09/Skill02; 2->3 Skill03; 3->4 Skill09/Skill01;
        //          4: if extra action -> stay 4 & Skill01, else -> 5 & Skill07;
        //          5->1 Skill08.
        EliteAiKind::AsFeixiaoBoss => {
            if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        if state.as_feixiao_skill09_prepare {
                            Some(5) // Skill09 蚀心厉咒
                        } else {
                            Some(0) // Skill01 枪刃•剑牙
                        }
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(2) // Skill03 束身天除
                    }
                    3 => {
                        state.ai_flag = 4;
                        if state.as_feixiao_skill09_prepare {
                            Some(5) // Skill09 蚀心厉咒
                        } else {
                            Some(0) // Skill01 枪刃•剑牙
                        }
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(1) // Skill02 巨钺•铁爪
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        if state.as_feixiao_skill09_prepare {
                            Some(5) // Skill09 蚀心厉咒
                        } else {
                            Some(1) // Skill02 巨钺•铁爪
                        }
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(2) // Skill03 束身天除
                    }
                    3 => {
                        state.ai_flag = 4;
                        if state.as_feixiao_skill09_prepare {
                            Some(5) // Skill09 蚀心厉咒
                        } else {
                            Some(0) // Skill01 枪刃•剑牙
                        }
                    }
                    4 => {
                        if ctx.has_more_actions || state.extra_action_enabled {
                            state.ai_flag = 4;
                            Some(0) // Skill01 枪刃•剑牙
                        } else {
                            state.ai_flag = 5;
                            Some(3) // Skill07 风胄雷鞮
                        }
                    }
                    5 => {
                        state.ai_flag = 1;
                        Some(4) // Skill08 席卷乾圜，气吞坤矩
                    }
                    _ => {
                        state.ai_flag = 1;
                        if state.as_feixiao_skill09_prepare {
                            Some(5)
                        } else {
                            Some(0)
                        }
                    }
                }
            }
        }
        // 8015022 乘间抵隙的煽动者 (Monster_W2_Huanlong_00_AI_IF):
        // skills: 0=Skill01(弹指•成风), 1=Skill02(扫尽尘云), 2=Skill03(虬根•丰饶之势),
        //         3=Skill04(虬根•破灭之势), 4=Skill05(弹指•鸣雷), 5=Skill06(悬星碎月•丰饶之势),
        //         6=Skill07(悬星碎月•毁灭之势), 7=Skill08(双生P1), 8=Skill09(盛怒),
        //         9=Skill10(玄根化生), 10=Skill11(双生P2), 11=Skill12(虬根•万曲),
        //         12=Skill13(空劫), 13=Skill14(万劫不复).
        EliteAiKind::AsInstigatorBoss => {
            if state.boss_phase <= 1 {
                if state.ai_flag == 0 {
                    state.ai_flag = 1;
                    Some(7) // Skill08 双生
                } else if state.as_instigator_form <= 1 {
                    match state.ai_flag {
                        1 => {
                            state.ai_flag = 2;
                            Some(0) // Skill01 弹指•成风
                        }
                        2 => {
                            state.ai_flag = 3;
                            Some(1) // Skill02 扫尽尘云
                        }
                        3 => {
                            state.ai_flag = 4;
                            Some(0) // Skill01 弹指•成风
                        }
                        4 => {
                            state.ai_flag = 5;
                            Some(2) // Skill03 虬根•丰饶之势
                        }
                        _ => {
                            state.ai_flag = 0;
                            Some(6) // Skill07 悬星碎月•毁灭之势
                        }
                    }
                } else {
                    match state.ai_flag {
                        1 => {
                            state.ai_flag = 2;
                            Some(4) // Skill05 弹指•鸣雷
                        }
                        2 => {
                            state.ai_flag = 3;
                            Some(3) // Skill04 虬根•破灭之势
                        }
                        3 => {
                            state.ai_flag = 4;
                            Some(4) // Skill05 弹指•鸣雷
                        }
                        4 => {
                            state.ai_flag = 5;
                            Some(3) // Skill04 虬根•破灭之势
                        }
                        _ => {
                            state.ai_flag = 0;
                            Some(5) // Skill06 悬星碎月•丰饶之势
                        }
                    }
                }
            } else {
                match state.ai_flag {
                    0 => {
                        state.ai_flag = if state.as_instigator_summon_times == 0 {
                            1
                        } else {
                            5
                        };
                        Some(10) // Skill11 双生
                    }
                    1 => {
                        state.ai_flag = 2;
                        Some(12) // Skill13 空劫
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(8) // Skill09 盛怒
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(9) // Skill10 玄根化生
                    }
                    4 => {
                        if ctx.living_own_summons == 0 {
                            state.ai_flag = if state.as_instigator_summon_times == 0 {
                                1
                            } else {
                                5
                            };
                            Some(10) // Skill11 双生
                        } else {
                            state.ai_flag = 3;
                            Some(8) // Skill09 盛怒
                        }
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(11) // Skill12 虬根•万曲
                    }
                }
            }
        }
        // 8015012 诛尽杀绝的灭星兽: when exposed (all 3 parts down), recovers & revives parts on turn.
        EliteAiKind::AsDoomsdayCore => Some(0),
        // 8012146 灾虐的右手: uses Skill01 (Lv0) / Skill02 (Lv1) / Skill03 (Lv2).
        EliteAiKind::AsDoomsdayRightHand => match state.as_doomsday_enhance_level {
            0 => Some(0),
            1 => Some(1),
            _ => Some(2),
        },
        // 8012147 黎明的左手: uses Skill04 (Lv0) / Skill05 (Lv1) / Skill06 (Lv2).
        EliteAiKind::AsDoomsdayLeftHand => match state.as_doomsday_enhance_level {
            0 => Some(0),
            1 => Some(1),
            _ => Some(2),
        },
        // 8013145 反物质引擎:
        // Phase 1: Skill07(0) -> Skill08(1) -> Skill13(6) -> Skill10(3)
        // Phase 2: Skill09(2) -> Skill11(4) -> Skill12(5) -> Skill14(7)
        EliteAiKind::AsDoomsdayEngine => {
            if state.as_doomsday_charged {
                state.as_doomsday_charged = false;
                return Some(5); // Skill12 末日临空
            }
            let flag = state.ai_flag;
            if state.boss_phase >= 2 {
                match flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(2) // Skill09 引擎升变
                    }
                    2 => {
                        state.ai_flag = 3;
                        state.as_doomsday_charged = true;
                        Some(4) // Skill11 灾虐前兆
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(7) // Skill14 群集感染
                    }
                }
            } else {
                match flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill07 虚明裂变
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(1) // Skill08 灾厄侵袭
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(6) // Skill13 末日诅咒
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(3) // Skill10 顺逆湮灭
                    }
                }
            }
        }
        // 8025011 遮天蔽日的噬星蠹 (Monster_SW_Boss_01_AI_IF.json):
        // skills: 0=Skill01 王虫炮, 1=Skill02 辐裂蛰毒, 2=Skill03 热解死光,
        //         3=Skill07 同类相食, 4=Skill05 筑巢育卵, 5=Skill06 坍星之卵
        EliteAiKind::AsStarcrusherBoss => {
            let has_eggs = state.as_starcrusher_eggs > 0;
            if state.boss_phase >= 2 {
                match state.ai_flag {
                    1 => {
                        if has_eggs {
                            state.ai_flag = 2;
                            Some(3)
                        } else {
                            state.ai_flag = 3;
                            Some(0)
                        }
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(0)
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(1)
                    }
                    4 => {
                        if has_eggs {
                            state.ai_flag = 5;
                            Some(3)
                        } else {
                            state.ai_flag = 6;
                            Some(2)
                        }
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(2)
                    }
                    6 => {
                        if ctx.has_more_actions {
                            if has_eggs {
                                state.ai_flag = 5;
                                Some(3)
                            } else {
                                state.ai_flag = 6;
                                Some(2)
                            }
                        } else {
                            state.ai_flag = 7;
                            Some(4) // Skill05 筑巢育卵
                        }
                    }
                    7 if has_eggs => {
                        state.ai_flag = 8;
                        Some(3)
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(5) // Skill06 坍星之卵
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        if has_eggs {
                            state.ai_flag = 2;
                            Some(3)
                        } else {
                            state.ai_flag = 3;
                            Some(0)
                        }
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(0)
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(1)
                    }
                    4 => {
                        if has_eggs {
                            state.ai_flag = 5;
                            Some(3)
                        } else {
                            state.ai_flag = 6;
                            Some(2)
                        }
                    }
                    5 => {
                        state.ai_flag = 6;
                        Some(2)
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(1)
                    }
                }
            }
        }
        // 8022031 蚀蛰虫 (IF): Skill01 角击
        EliteAiKind::AsStarcrusherGnawSting => Some(0),
        // 8022021 次蛰虫 (IF): Skill01 预备兵器 -> Skill02 引爆扩散
        EliteAiKind::AsStarcrusherLesserSting => {
            if state.aux_flag {
                state.aux_flag = false;
                Some(1)
            } else {
                state.aux_flag = true;
                Some(0)
            }
        }
        // 1004014 无望冽风的幻灭者 (Monster_W1_CocoliaP1_00_IF_02_AI.json):
        // skills: 0=Skill01 刺骨凝血的寒芒, 1=Skill02 漫长冰期的预兆, 2=Skill03 无尽长冬的绝罚,
        //         3=Skill04 永囚于此的白霜, 4=Skill05 雪国圣徒的烈怒, 5=Skill07 碎冰震荡,
        //         6=P2 创世和弦(Img Single+Imprison), 7=P2 创世绝响(Img AoE)
        EliteAiKind::AsCocoliaBoss => {
            let flag = state.ai_flag;
            let p2 = state.boss_phase >= 2;
            match flag {
                1 => {
                    state.ai_flag = 2;
                    if ctx.as_cocolia_living_ice_edges < 2 {
                        Some(1) // Skill02 漫长冰期的预兆
                    } else if p2 {
                        Some(6) // 创世和弦
                    } else {
                        Some(3) // Skill04 永囚于此的白霜
                    }
                }
                2 => {
                    state.ai_flag = 3;
                    Some(0) // Skill01 刺骨凝血的寒芒
                }
                3 => {
                    state.ai_flag = 4;
                    if p2 { Some(6) } else { Some(3) }
                }
                4 => {
                    state.ai_flag = 5;
                    Some(0) // Skill01
                }
                5 => {
                    state.ai_flag = 6;
                    if !p2 && ctx.as_cocolia_any_ally_frozen {
                        Some(5) // Skill07 碎冰震荡
                    } else if p2 {
                        Some(6)
                    } else {
                        Some(3)
                    }
                }
                6 => {
                    if ctx.has_more_actions {
                        Some(if p2 { 6 } else { 3 })
                    } else {
                        state.ai_flag = 7;
                        Some(4) // Skill05 蓄力
                    }
                }
                7 => {
                    state.ai_flag = 8;
                    Some(if p2 { 7 } else { 2 }) // Skill03 / P2 创世绝响
                }
                _ => {
                    state.ai_flag = 1;
                    Some(0)
                }
            }
        }
        // 1004026 杰帕德 (AS): Skill01(0) -> Skill03 戍卫气场(2) -> Skill08 以牙还牙(3) -> Skill02 霜之惩击(1)
        EliteAiKind::AsCocoliaGepard => {
            let flag = state.ai_flag;
            match flag {
                1 => {
                    state.ai_flag = 2;
                    Some(0)
                }
                2 => {
                    state.ai_flag = 3;
                    Some(2)
                }
                3 => {
                    state.ai_flag = 4;
                    Some(3)
                }
                _ => {
                    state.ai_flag = 1;
                    Some(1)
                }
            }
        }
        // 1002015 / 1002016 冰锋 (AS): Skill04 冰风
        EliteAiKind::AsCocoliaIceEdge => Some(0),
        // 2004014 勾魂摄魄的支配者 (Monster_W2_Kafka_00_IF03_AI.json):
        // Solo fallback (no other living enemies): alternates Skill03 (2) and Skill02 (1) via as_kafka_ai_flag_wait.
        // With summons:
        //   Phase 1: 1->2 Skill01 (0); 2->3 Skill02 (1); 3->1 Skill05 (3).
        //   Phase 2: 1->2 Skill04 (4); 2->3 Skill02 (1); 3->4 Skill07 (5); 4->1 Skill02 (1).
        EliteAiKind::AsKafkaBoss => {
            if ctx.living_teammates == 0 {
                if state.as_kafka_ai_flag_wait <= 1 {
                    state.as_kafka_ai_flag_wait = 2;
                    Some(2) // Skill03 缄默厉声嘲笑
                } else {
                    state.as_kafka_ai_flag_wait = 1;
                    Some(1) // Skill02 月光摩挲连绵
                }
            } else if state.boss_phase <= 1 {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(0) // Skill01 夜间喧嚣不止
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(1) // Skill02 月光摩挲连绵
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(3) // Skill05 言灵
                    }
                }
            } else {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        Some(4) // Skill04 亡者切齿呢喃
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(1) // Skill02 月光摩挲连绵
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(5) // Skill07 心理暗示
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(1) // Skill02 月光摩挲连绵
                    }
                }
            }
        }
        // 2024016 弗有垂暮的不老仙 (Monster_W2_Xuanlu_00_AI_IF.json):
        // Phase 2 Ultra override: as_immortal_can_use_ultra -> Skill08 (3).
        // Standard rotation (Phase 1 & Phase 2): 1->Skill05(0), 2->Skill06(1), 3->Skill05(0),
        // 4->Skill07(2), 5->Skill06(1), 6->Skill09(4) -> 1.
        EliteAiKind::AsImmortalBoss => {
            if state.boss_phase >= 2 && state.as_immortal_can_use_ultra {
                state.as_immortal_can_use_ultra = false;
                state.as_immortal_ultra_charge = 0;
                return Some(3); // Skill08 斑龙触
            }
            match state.ai_flag {
                1 => {
                    state.ai_flag = 2;
                    Some(0) // Skill05 呦鸣
                }
                2 => {
                    state.ai_flag = 3;
                    Some(1) // Skill06 绾风
                }
                3 => {
                    state.ai_flag = 4;
                    Some(0) // Skill05 呦鸣
                }
                4 => {
                    state.ai_flag = 5;
                    Some(2) // Skill07 蕉覆
                }
                5 => {
                    state.ai_flag = 6;
                    Some(1) // Skill06 绾风
                }
                _ => {
                    state.ai_flag = 1;
                    Some(4) // Skill09 回生
                }
            }
        }
        // 2034014 雷奔云谲的恶狼主 (Monster_W2_LycanKing_00_AI_IF.json):
        // ai_flag == 0 -> Skill08 孤战 (5), ai_flag = 2.
        // !moon_rage:
        //   1->2: P1 Skill02(1), P2 Skill04(3)
        //   2->3: Skill03(2)
        //   3->4: P1 Skill01(0), P2 Skill04(3)
        //   4->1: Skill03(2)
        // moon_rage:
        //   2->3: Skill01(0)
        //   3->4: Skill02(1)
        //   4->1: P1 Skill05(4), P2 Skill03(2)
        //   1: P1->2 Skill03(2), P2->5 Skill01(0)
        //   5->1: Skill05(4)
        EliteAiKind::AsHoolayBoss => {
            if state.ai_flag == 0 {
                state.ai_flag = 2;
                return Some(5); // Skill08 孤战
            }
            if !state.moon_rage {
                match state.ai_flag {
                    1 => {
                        state.ai_flag = 2;
                        if state.boss_phase <= 1 {
                            Some(1) // Skill02 斩铁成爪
                        } else {
                            Some(3) // Skill04 裂地三舍，寸草不留
                        }
                    }
                    2 => {
                        state.ai_flag = 3;
                        Some(2) // Skill03 雷动风咆，摧枯灭朽
                    }
                    3 => {
                        state.ai_flag = 4;
                        if state.boss_phase <= 1 {
                            Some(0) // Skill01 碎剑为牙
                        } else {
                            Some(3) // Skill04 裂地三舍，寸草不留
                        }
                    }
                    _ => {
                        state.ai_flag = 1;
                        Some(2) // Skill03 雷动风咆，摧枯灭朽
                    }
                }
            } else {
                match state.ai_flag {
                    2 => {
                        state.ai_flag = 3;
                        Some(0) // Skill01 碎剑为牙
                    }
                    3 => {
                        state.ai_flag = 4;
                        Some(1) // Skill02 斩铁成爪
                    }
                    4 => {
                        state.ai_flag = 1;
                        if state.boss_phase <= 1 {
                            Some(4) // Skill05 贪狼逐驰，血色临照
                        } else {
                            Some(2) // Skill03 雷动风咆，摧枯灭朽
                        }
                    }
                    5 => {
                        state.ai_flag = 1;
                        Some(4) // Skill05 贪狼逐驰，血色临照
                    }
                    _ => {
                        if state.boss_phase <= 1 {
                            state.ai_flag = 2;
                            Some(2) // Skill03 雷动风咆，摧枯灭朽
                        } else {
                            state.ai_flag = 5;
                            Some(0) // Skill01 碎剑为牙
                        }
                    }
                }
            }
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCatalog {
    level_curves: BTreeMap<String, Vec<RawLevelCurve>>,
    enemies: Vec<RawEnemy>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLevelCurve {
    level: u16,
    hp_ratio: f64,
    attack_ratio: f64,
    defense_ratio: f64,
    speed_ratio: f64,
    stance_ratio: f64,
    status_resistance: f64,
    status_probability: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDebuffResist {
    key: String,
    value: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCombatStats {
    hard_level_group: u32,
    hp_base: Option<f64>,
    hp_modify_ratio: f64,
    hp_elite_ratio: f64,
    attack_base: Option<f64>,
    attack_modify_ratio: f64,
    attack_elite_ratio: f64,
    defense_base: Option<f64>,
    defense_modify_ratio: f64,
    defense_elite_ratio: f64,
    speed_base: Option<f64>,
    speed_modify_ratio: f64,
    speed_elite_ratio: f64,
    speed_modify_value: Option<f64>,
    stance_base: f64,
    stance_modify_ratio: f64,
    initial_delay_ratio: f64,
    status_resistance_base: f64,
    damage_type_resistance: BTreeMap<String, f64>,
    debuff_resist: Vec<RawDebuffResist>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSkill {
    id: String,
    sp_hit_base: Option<f64>,
    #[serde(default)]
    delay_ratio: Option<f64>,
    params: Vec<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEnemy {
    id: String,
    rank: String,
    weaknesses: Vec<String>,
    combat_stats: RawCombatStats,
    skill_sequence: Vec<String>,
    skills: Vec<RawSkill>,
}

struct EnemyCatalog {
    level_curves: BTreeMap<u32, Vec<RawLevelCurve>>,
    enemies: BTreeMap<String, RawEnemy>,
}

fn catalog() -> Result<&'static EnemyCatalog, BattleError> {
    static CATALOG: OnceLock<Result<EnemyCatalog, String>> = OnceLock::new();
    CATALOG
        .get_or_init(|| {
            let raw: RawCatalog =
                serde_json::from_str(ENEMY_COMBAT_JSON).map_err(|error| error.to_string())?;
            let mut level_curves = BTreeMap::new();
            for (group_key, rows) in raw.level_curves {
                let group_id = group_key
                    .parse::<u32>()
                    .map_err(|error| format!("invalid hardLevelGroup {group_key}: {error}"))?;
                level_curves.insert(group_id, rows);
            }
            let mut enemies = BTreeMap::new();
            for enemy in raw.enemies {
                enemies.insert(enemy.id.clone(), enemy);
            }
            Ok(EnemyCatalog {
                level_curves,
                enemies,
            })
        })
        .as_ref()
        .map_err(|error| BattleError::InvalidInput(format!("enemy catalog: {error}")))
}

/// Verified 4.7.0 enemies (16 pure zero-passive `sequence_only` units + Batches 1–3, 5 & 8 of 21
/// representative Space Station / Jarilo-VI / Xianzhou Luofu / Penacony Elites + Batch 4 of 7
/// Xianzhou / Penacony passive-hook regular units + Batch 6 of 7 Space Station「黑塔」regular
/// units + Batch 7 of 7 Jarilo-VI & Xianzhou Luofu regular units + Batch 9 of 5 Penacony &
/// Xianzhou regular units + Batch 10 of 5 Jarilo-VI / Xianzhou Elites & IPC Performance Point team)
/// whose AI state machines, skill multipliers, hit splits, passive hooks, and secondary effects
/// have been verified against `ConfigAI`, `ConfigCharacter`, and `ConfigAbility`.
const VERIFIED_OFFICIAL_ENEMIES: [&str; 149] = [
    "8001010", // 炎华造物
    "8001020", // 霜晶造物
    "1002040", // 银鬃近卫
    "1002050", // 银鬃射手
    "1012010", // 自动机兵•战犬
    "1012030", // 自动机兵•甲虫
    "1022010", // 永冬灾影
    "1022020", // 火焚灾影
    "2002030", // 幽府武弁
    "2011010", // 入魔机巧•率从狻猊
    "2011020", // 入魔机巧•浓云金蟾
    "2022060", // 「药王秘传」器元士
    "8001040", // 鸣雷造物
    "8001050", // 巽风造物
    "3001010", // 惊梦剧团的弹簧荷官
    "3011010", // 忆域迷因「视线无处不在」
    "8003010", // 外宇宙之冰
    "8003020", // 外宇宙之炎
    "8013010", // 虚卒•践踏者
    "1003010", // 银鬃尉官
    "1013010", // 自动机兵•灰熊
    "1013020", // 自动机兵•齿狼
    "1023010", // 炽燃徘徊者
    "8003050", // 兴风者
    "2013020", // 金人勾魂使
    "2023010", // 「药王秘传」炼形者
    "2023020", // 丰饶灵兽•长右
    "2012010", // 入魔机巧•灯昼龙鱼
    "2022040", // 丰饶灵兽•娄金
    "2032010", // 玄爪狼卒
    "2032020", // 蚀月狼卒
    "3002030", // 惊梦剧团的气泡锂犬
    "3012020", // 忆域迷因「我心支离破碎」
    "2002010", // 云骑巡防士卒
    "8003040", // 蚕食者之影
    "8003030", // 守护者之影
    "2023030", // 承露天人
    "2033010", // 咆哮灵柩
    "3003010", // 惊梦剧团的十七分熟
    "3003030", // 「身陷樊笼的往昔」
    "3003050", // 「醉于盛会的此刻」
    "3013010", // 忆域迷因「狂怒褪去之壳」
    "1002020", // 流浪者
    "1002030", // 银鬃炮手
    "1012020", // 自动机兵•蜘蛛
    "8001030", // 无想面具
    "2022010", // 魔阴身士卒
    "2022020", // 「药王秘传」内丹士
    "2022110", // 魔阴武弁
    "8002010", // 虚数织叶者
    "8011010", // 重子
    "8011020", // 反重子
    "8012010", // 虚卒•掠夺者
    "8012020", // 虚卒•篡改者
    "8012030", // 虚卒•抹消者
    "8022030", // 蚀蛰虫
    "1023020", // 深寒徘徊者
    "2013010", // 金人司阍
    "3003020", // 惊梦剧团的甜猿泰山
    "3003040", // 「同音共律的来日」
    "3002010", // 惊梦剧团的圆幕先生
    "3002020", // 惊梦剧团的幸运贩售
    "3002040", // 惊梦剧团的发条暴徒
    "3012040", // 忆域迷因「虚荣永无餍足」
    "2022050", // 丰饶灵兽•奎木
    "8032010", // 基层员工•外勤
    "8032020", // 基层员工•安保
    "8033010", // 资深员工•组长
    "5012010", // 全自动魔仙棒
    "5012020", // 治安忠犬
    "5012030", // 攻击性阅读物
    "5012040", // 助手涂鸦•拖稿
    "5012050", // 助手涂鸦•赶稿
    // Batch 14: Amphoreus Golden-Blood Memosprites + 二相乐园 Regulars Part 2
    "4062010", // 金血忆灵•雉形
    "4062020", // 金血忆灵•犬形
    "5012090", // SD民用机铠
    "5012100", // 魔法少女急袭剧团
    "5012110", // 狸猫记者
    // Batch 12: Amphoreus Black Tide & Sea Regulars
    "4032010", // 黑潮蚀刃
    "4032030", // 黑潮蚀斧
    "4032040", // 黑潮参议
    "4032050", // 黑潮朽弓
    "4052010", // 浪花侍女
    "4052020", // 泡影稚子
    // Batch 11: Space Station Stings + Amphoreus Strife/Sky Regulars
    "8022010", // 幼蛰虫
    "8022020", // 次蛰虫
    "4012010", // 天谴斗士
    "4012020", // 天谴哲人
    "4012030", // 天谴猎手
    "4012040", // 天谴歌队
    "4022010", // 流星铁鹰
    // Batch 16: Amphoreus Black Tide & Sea Elites
    "4033010", // 黑潮蚀魔
    "4033020", // 黑潮斗将
    "4033030", // 黑日狮鹫
    "4053020", // 飓风大母
    // Batch 17: Planarcadia Elites (Rock Rebel / Palette Peacock / Dawn Rangers)
    "5013010", // 摇滚狂徒
    "5013030", // 画板孔雀
    "5013040", // 破晓战队•苍翼
    "5013050", // 破晓战队•赤焰
    "5013060", // 破晓战队•曙光
    "5013070", // 破晓战队•灰烬
    // Batch 18: 二相乐园 & IPC Elites
    "5023010", // 乐变化天人
    "5023020", // 吞神子嗣
    "5033010", // 渊兽原体
    "8033020", // 「灯塔」
    // Batch 15: Amphoreus Strife / Sky / Sea / Golden-Blood Elites
    "4013010", // 天谴先锋
    "4023010", // 正阳狮鹫
    "4023020", // 月夜天马
    "4053010", // 波涛夫人
    "4063010", // 金血忆灵•翼蛇形
    // Batch 19: Final Regular Enemy (Mirror Meme) & Jarilo-VI Standard Bosses
    "3012010", // 忆域迷因「何物藏于镜中」
    "1004010", // 可可利亚
    "1004020", // 杰帕德
    "1004030", // 布洛妮娅
    "1014010", // 史瓦罗
    // Batch 20: Xianzhou Luofu Standard Bosses
    "2004010", // 「星核猎手」卡芙卡
    "2004020", // 云骑骁卫•彦卿
    "2024010", // 丰饶玄鹿
    "2034010", // 步离战首•呼雷
    // Batch 21: Herta Space Station Swarm Bosses
    "8024011", // 虫群•真蛰虫
    "8025010", // 碎星王虫•斯喀拉卡巴兹（拟造）
    // Batch 24: Penacony Bosses
    "3024030", // 示死祸源：深魇蝗灾
    "3025010", // 「齐响诗班」神主日
    // Batch 23: Penacony Standard Bosses
    "3024010", // 银枝
    "8034010", // 「石心十人」诡弈砂金
    // Batch 22: Penacony Dual Bosses (Something Unto Death & Sam)
    "3014020", // 忆域迷因「何物朝向死亡」
    "3024020", // 「星核猎手」萨姆
    // Batch 26: Amphoreus Dual Bosses (Aquila & Flame Reaver)
    "4015011", // 至高，至阳，天空的化身
    "4034010", // 至黑之剑，盗火行者
    // Batch 27: Amphoreus Dual Bosses (Anti-Creator & Irontomb)
    "4035010", // 反造物主，流溢之恨
    "4035020", // 铁墓，反诺斯，灵知的葬仪
    // Batch 25: Amphoreus Dual Bosses (Nikador & Pollux)
    "4014010", // 蛮神，疯王，纷争的化身
    "4014030", // 冥魂渡者，死龙残躯，玻吕刻斯
    // Batch 28: Amphoreus Dual Bosses (Zandar & Judge of Oblivion)
    "4044010", // 第一位天才，隐德来希，赞达尔
    "4064010", // 金血忆灵•裁定忘却之形
    // Batch 29: Planarcadia Dual Bosses (SparkleCon & Pom-Pom King)
    "5014010", // 火花大会@Official
    "5014020", // 合金机铠•帕姆王
    // Batch 30: Planarcadia Standard Bosses (Murata Painter & Evil Lotus)
    "5014030", // 始作画者，无量塔绘世
    "5024010", // 极乐颠倒•邪愿莲华主
    // Batch 31: Planarcadia Bosses (Apoli & Guiji)
    "5034010", // 堕神之血•亚婆离
    "8015030", // 万色返空主，归寂
    // Batch 32: Apocalyptic Shadow Bosses (Space Station & Jarilo-VI)
    "8015012", // 诛尽杀绝的灭星兽
    "8025011", // 遮天蔽日的噬星蠹
    "1004014", // 无望冽风的幻灭者
    // Batch 33: Apocalyptic Shadow Xianzhou Luofu First-Half Bosses
    "2004014", // 勾魂摄魄的支配者
    "2024016", // 弗有垂暮的不老仙
    "2034014", // 雷奔云谲的恶狼主
    // Batch 34: Xianzhou Luofu Apocalyptic Shadow Bosses (Part 2)
    "2035012", // 业火焚心的影将军
    "8015022", // 乘间抵隙的煽动者
];

pub fn supports_official_enemy(enemy_id: &str) -> bool {
    VERIFIED_OFFICIAL_ENEMIES.contains(&enemy_id)
}

pub fn official_enemy_stats(enemy_id: &str, level: u16) -> Result<OfficialEnemyStats, BattleError> {
    let catalog = catalog()?;
    let raw = catalog
        .enemies
        .get(enemy_id)
        .ok_or_else(|| BattleError::UnsupportedData(format!("enemy {enemy_id}")))?;
    resolve_enemy_stats(catalog, raw, level)
}

#[expect(clippy::too_many_lines)]
pub(super) fn build_official_enemy_summon(
    enemy: &OfficialEnemy,
) -> Result<(OfficialEnemyKit, Stats), BattleError> {
    if enemy.enemy_id == "2022051" {
        // 2022051 狈影 (Shadow Jackhyena): summon-only template of 2022050 丰饶灵兽•奎木.
        // Verified against MonsterTemplateConfig (2022051), MonsterConfig (M:781), and MonsterSkillConfig (202205101):
        // identical HP/ATK/DEF/SPD/Resist/Weaknesses to 2022050, StanceBase=60 (20 toughness),
        // Sequence([Skill01 狼餐: 200% Thunder Single, SP 10, 100% Shock 150% ATK 3t]), cannot re-summon.
        let catalog = catalog()?;
        let raw = catalog
            .enemies
            .get("2022050")
            .ok_or_else(|| BattleError::UnsupportedData("enemy 2022050".into()))?;
        let mut resolved = resolve_enemy_stats(catalog, raw, enemy.level)?;
        let curves = catalog
            .level_curves
            .get(&raw.combat_stats.hard_level_group)
            .ok_or_else(|| {
                BattleError::UnsupportedData("enemy 2022051 missing hardLevelGroup".into())
            })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 2022051 missing level curve {}",
                    enemy.level
                ))
            })?;
        let toughness_raw = 60.0 * raw.combat_stats.stance_modify_ratio * curve.stance_ratio / 3.0;
        resolved.max_toughness = u16::try_from(scaled_u32(toughness_raw, "toughness", "2022051")?)
            .map_err(|_| BattleError::InvalidInput("enemy 2022051 toughness overflow".into()))?;
        let s1 = raw
            .skills
            .iter()
            .find(|skill| skill.id == "202205001")
            .ok_or_else(|| {
                BattleError::InvalidInput("enemy 2022050 missing skill 202205001".into())
            })?;
        let mult_bp = ratio_to_bp(*s1.params.first().unwrap_or(&2.0), "skillParam", "2022051")?;
        let shock_bp = u16::try_from(ratio_to_bp(
            *s1.params.get(1).unwrap_or(&1.5),
            "skillParam",
            "2022051",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 2022051 shock overflow".into()))?;
        let shock_turns = scaled_u32(*s1.params.get(2).unwrap_or(&3.0), "turns", "2022051")?;
        let sp_milli = scaled_u32(
            s1.sp_hit_base.unwrap_or(10.0) * 1_000.0,
            "spHitBase",
            "2022051",
        )?;
        let kit = OfficialEnemyKit {
            enemy_id: "2022051".into(),
            rank_tier: rank_tier_for(&raw.rank),
            max_toughness: resolved.max_toughness,
            weakness: resolved.weaknesses,
            initial_delay_ratio_bp: resolved.initial_delay_ratio_bp,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::None,
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Sequence(vec![0]),
            skills: vec![EnemySkillPlan {
                id: "202205101".into(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Thunder,
                    multiplier_bp: mult_bp,
                    sp_hit_milli: sp_milli,
                    on_hit: Some(EnemyOnHit::Dot {
                        element: Element::Thunder,
                        scale: EnemyDotScale::Attack(shock_bp),
                        base_chance_bp: 10_000,
                        turns: shock_turns,
                    }),
                },
            }],
        };
        let stats = Stats {
            level: resolved.level,
            hp: resolved.hp,
            base_hp: resolved.hp,
            attack: resolved.attack,
            base_attack: resolved.attack,
            defense: resolved.defense,
            base_defense: resolved.defense,
            base_aggro: 100,
            base_speed_micros: resolved.speed_micros,
            flat_speed_micros: 0,
            resist_bp: resolved.resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: resolved.effect_hit_rate_bp,
            effect_resistance_bp: resolved.effect_resistance_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "5023011" || enemy.enemy_id == "5023012" {
        // 5023011 乐变化天人•始 (LV2 Middle, HPBase=488.25) & 5023012 乐变化天人•终 (LV3 Small, HPBase=418.5).
        // Verified against MonsterTemplateConfig (5023011/5023012) & Monster_XP_Elite02_03_Ability.json:
        // identical ATK/DEF/SPD/Stance/Resist/Weaknesses & skills to 5023010, with stage=2 (splits into 2x 5023012 + 5 Punchline)
        // or stage=3 (no further split).
        let is_middle = enemy.enemy_id == "5023011";
        let hp_base = if is_middle { 488.25 } else { 418.5 };
        let base_input = OfficialEnemy {
            unit_id: enemy.unit_id.clone(),
            enemy_id: "5023010".into(),
            level: enemy.level,
        };
        let (mut kit, mut stats) = build_official_enemy(&base_input)?;
        let catalog = catalog()?;
        let raw = catalog
            .enemies
            .get("5023010")
            .ok_or_else(|| BattleError::UnsupportedData("enemy 5023010".into()))?;
        let curves = catalog
            .level_curves
            .get(&raw.combat_stats.hard_level_group)
            .ok_or_else(|| {
                BattleError::UnsupportedData("enemy 5023011 missing hardLevelGroup".into())
            })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let hp = scaled_u32(
            hp_base
                * raw.combat_stats.hp_modify_ratio
                * raw.combat_stats.hp_elite_ratio
                * curve.hp_ratio,
            "hp",
            &enemy.enemy_id,
        )?;
        stats.hp = hp;
        stats.base_hp = hp;
        kit.enemy_id = enemy.enemy_id.clone();
        kit.starts_dormant = true;
        kit.summon_specs.clear();
        if let EnemyPassiveKind::XpEliteSplit { stage, .. } = &mut kit.passive {
            *stage = if is_middle { 2 } else { 3 };
        }
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "8032040" {
        // 8032040 千星戍卫 (Monster_W5_Guardian_00), summoned by 8033020 「灯塔」.
        // Verified against MonsterTemplateConfig (8032040), MonsterConfig (8032040), and MonsterSkillConfig (803204001..803204003):
        // Rank=MinionLv2 (普通), HPBase=139.5, AttackBase=18, DefenceBase=210, SpeedBase=110, StanceBase=90 (30 toughness),
        // StatusResistanceBase=0.1, Weaknesses=[Wind, Quantum], 20% RES to other 5 elements.
        // Skill01 何物从天而降？: 150% Physical Single, SP 5.
        // Skill02 正义！正义！正义！: 200% Physical Single, SP 10.
        // SkillP01 不屈的，无情的: After Skill01, enters 正义执行; if already in 正义执行, immediately casts Skill02 on same target.
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData("enemy 8032040 missing hardLevelGroup 1".into())
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 8032040 missing level curve {}",
                    enemy.level
                ))
            })?;
        let hp = scaled_u32(139.5 * curve.hp_ratio, "hp", "8032040")?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", "8032040")?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", "8032040")?;
        let speed_micros = scaled_u64(110.0 * curve.speed_ratio * 1_000_000.0, "speed", "8032040")?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            "8032040",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 8032040 toughness overflow".into()))?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "statusProbability", "8032040")?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "statusResistance", "8032040")?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Wind.index()] = true;
        weaknesses[Element::Quantum.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Wind.index()] = 0;
        resist_bp[Element::Quantum.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: "8032040".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::W5GuardianJustice {
                followup_multiplier_bp: 20_000, // 803204002 params=[2.0]
                followup_sp_hit_milli: 10_000,  // 803204002 spHitBase=10
            },
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Elite(EliteAiKind::W5Guardian),
            skills: vec![EnemySkillPlan {
                id: "803204001".into(),
                action: EnemySkillAction::W5GuardianStrike {
                    element: Element::Physical,
                    multiplier_bp: 15_000, // 803204001 params=[1.5]
                    sp_hit_milli: 5_000,   // 803204001 spHitBase=5
                },
            }],
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "1002011" || enemy.enemy_id == "1002012" {
        // 1002011 / 1002012 冰锋 (Ice Edge), summoned by 1004010 可可利亚.
        // Verified against MonsterTemplateConfig (1002011/1002012), MonsterConfig, and MonsterSkillConfig (100201101/100201201):
        // Rank=MinionLv2 (普通), HPBase=69.75, AttackBase=18, DefenceBase=210, SpeedBase=100, StanceBase=60 (20 toughness),
        // StatusResistanceBase=0.2, DebuffResist=[STAT_CTRL_Frozen=100%].
        // 1002011 Weaknesses=[Fire, Thunder]; 1002012 Weaknesses=[Fire, Quantum]; 20% RES to other 5 elements.
        // Skill04 冰风: 200% Ice AoE, SP 10.
        let is_first = enemy.enemy_id == "1002011";
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} missing hardLevelGroup 1",
                enemy.enemy_id
            ))
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let hp = scaled_u32(69.75 * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            100.0 * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness = u16::try_from(scaled_u32(
            60.0 * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(
            curve.status_probability,
            "statusProbability",
            &enemy.enemy_id,
        )?;
        let eres_bp = ratio_to_bp(
            0.2 + curve.status_resistance,
            "statusResistance",
            &enemy.enemy_id,
        )?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Fire.index()] = true;
        let second_weak = if is_first {
            Element::Thunder
        } else {
            Element::Quantum
        };
        weaknesses[second_weak.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Fire.index()] = 0;
        resist_bp[second_weak.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::None,
            debuff_resist_bp: vec![("STAT_CTRL_Frozen".into(), 10_000)],
            selector: EnemyActionSelector::Sequence(vec![0]),
            skills: vec![EnemySkillPlan {
                id: if is_first { "100201101" } else { "100201201" }.into(),
                action: EnemySkillAction::AllAttack {
                    element: Element::Ice,
                    multiplier_bp: 20_000, // params=[2.0]
                    sp_hit_milli: 10_000,  // spHitBase=10
                    on_hit: None,
                },
            }],
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "1012040" {
        // 1012040 辅助机械臂单元 (Monster_W1_SvarogPart_00), summoned by 1014010 史瓦罗.
        // Verified against MonsterTemplateConfig (1012040), MonsterConfig, MonsterSkillConfig (101204003..101204007),
        // Monster_W1_SvarogPart_00_AI.json, and Monster_W1_SvarogPart_00_Ability.json:
        // Rank=MinionLv2 (普通), HPBase=325.5, AttackBase=18, DefenceBase=210, SpeedBase=100, StanceBase=90 (30 toughness),
        // StatusResistanceBase=0.1, DebuffResist=[STAT_CTRL=50%], Weaknesses=[Thunder, Wind, Quantum], 20% RES to others.
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData("enemy 1012040 missing hardLevelGroup 1".into())
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 1012040 missing level curve {}",
                    enemy.level
                ))
            })?;
        let hp = scaled_u32(325.5 * curve.hp_ratio, "hp", "1012040")?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", "1012040")?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", "1012040")?;
        let speed_micros = scaled_u64(100.0 * curve.speed_ratio * 1_000_000.0, "speed", "1012040")?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            "1012040",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 1012040 toughness overflow".into()))?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "statusProbability", "1012040")?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "statusResistance", "1012040")?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Thunder.index()] = true;
        weaknesses[Element::Wind.index()] = true;
        weaknesses[Element::Quantum.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Thunder.index()] = 0;
        resist_bp[Element::Wind.index()] = 0;
        resist_bp[Element::Quantum.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: "1012040".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::SvarogRobotArm,
            debuff_resist_bp: vec![("STAT_CTRL".into(), 5_000)],
            selector: EnemyActionSelector::Elite(EliteAiKind::SvarogArm),
            skills: vec![
                EnemySkillPlan {
                    id: "101204003".into(),
                    action: EnemySkillAction::SvarogArmWait,
                },
                EnemySkillPlan {
                    id: "101204004".into(),
                    action: EnemySkillAction::SvarogArmCapture {
                        max_hp_ratio_bp: 5_000, // params=[0.5]
                        sp_hit_milli: 10_000,   // spHitBase=10
                    },
                },
                EnemySkillPlan {
                    id: "101204005".into(),
                    action: EnemySkillAction::SvarogArmSqueeze {
                        max_hp_ratio_bp: 5_000, // uses Skill03 param[0]=0.5
                        sp_hit_milli: 10_000,   // spHitBase=10
                    },
                },
                EnemySkillPlan {
                    id: "101204006".into(),
                    action: EnemySkillAction::SvarogArmSelfDestruct {
                        element: Element::Physical,
                        multiplier_bp: 150_000, // params=[15.0]
                        sp_hit_milli: 25_000,   // spHitBase=25
                    },
                },
                EnemySkillPlan {
                    id: "101204007".into(),
                    action: EnemySkillAction::SvarogArmOverload,
                },
            ],
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "5023011" || enemy.enemy_id == "5023012" {
        // 5023011 乐变化天人•始 (LV2 Middle, HPBase=488.25) & 5023012 乐变化天人•终 (LV3 Small, HPBase=418.5).
        // Verified against MonsterTemplateConfig (5023011/5023012) & Monster_XP_Elite02_03_Ability.json:
        // identical ATK/DEF/SPD/Stance/Resist/Weaknesses & skills to 5023010, with stage=2 (splits into 2x 5023012 + 5 Punchline)
        // or stage=3 (no further split).
        let is_middle = enemy.enemy_id == "5023011";
        let hp_base = if is_middle { 488.25 } else { 418.5 };
        let base_input = OfficialEnemy {
            unit_id: enemy.unit_id.clone(),
            enemy_id: "5023010".into(),
            level: enemy.level,
        };
        let (mut kit, mut stats) = build_official_enemy(&base_input)?;
        let catalog = catalog()?;
        let raw = catalog
            .enemies
            .get("5023010")
            .ok_or_else(|| BattleError::UnsupportedData("enemy 5023010".into()))?;
        let curves = catalog
            .level_curves
            .get(&raw.combat_stats.hard_level_group)
            .ok_or_else(|| {
                BattleError::UnsupportedData("enemy 5023011 missing hardLevelGroup".into())
            })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let hp = scaled_u32(
            hp_base
                * raw.combat_stats.hp_modify_ratio
                * raw.combat_stats.hp_elite_ratio
                * curve.hp_ratio,
            "hp",
            &enemy.enemy_id,
        )?;
        stats.hp = hp;
        stats.base_hp = hp;
        kit.enemy_id = enemy.enemy_id.clone();
        kit.starts_dormant = true;
        kit.summon_specs.clear();
        if let EnemyPassiveKind::XpEliteSplit { stage, .. } = &mut kit.passive {
            *stage = if is_middle { 2 } else { 3 };
        }
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "8032040" {
        // 8032040 千星戍卫 (Monster_W5_Guardian_00), summoned by 8033020 「灯塔」.
        // Verified against MonsterTemplateConfig (8032040), MonsterConfig (8032040), and MonsterSkillConfig (803204001..803204003):
        // Rank=MinionLv2 (普通), HPBase=139.5, AttackBase=18, DefenceBase=210, SpeedBase=110, StanceBase=90 (30 toughness),
        // StatusResistanceBase=0.1, Weaknesses=[Wind, Quantum], 20% RES to other 5 elements.
        // Skill01 何物从天而降？: 150% Physical Single, SP 5.
        // Skill02 正义！正义！正义！: 200% Physical Single, SP 10.
        // SkillP01 不屈的，无情的: After Skill01, enters 正义执行; if already in 正义执行, immediately casts Skill02 on same target.
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData("enemy 8032040 missing hardLevelGroup 1".into())
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 8032040 missing level curve {}",
                    enemy.level
                ))
            })?;
        let hp = scaled_u32(139.5 * curve.hp_ratio, "hp", "8032040")?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", "8032040")?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", "8032040")?;
        let speed_micros = scaled_u64(110.0 * curve.speed_ratio * 1_000_000.0, "speed", "8032040")?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            "8032040",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 8032040 toughness overflow".into()))?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "statusProbability", "8032040")?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "statusResistance", "8032040")?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Wind.index()] = true;
        weaknesses[Element::Quantum.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Wind.index()] = 0;
        resist_bp[Element::Quantum.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: "8032040".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::W5GuardianJustice {
                followup_multiplier_bp: 20_000, // 803204002 params=[2.0]
                followup_sp_hit_milli: 10_000,  // 803204002 spHitBase=10
            },
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Elite(EliteAiKind::W5Guardian),
            skills: vec![EnemySkillPlan {
                id: "803204001".into(),
                action: EnemySkillAction::W5GuardianStrike {
                    element: Element::Physical,
                    multiplier_bp: 15_000, // 803204001 params=[1.5]
                    sp_hit_milli: 5_000,   // 803204001 spHitBase=5
                },
            }],
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if matches!(
        enemy.enemy_id.as_str(),
        "2002020"
            | "2002021"
            | "2022070"
            | "2022080"
            | "2022090"
            | "2022100"
            | "3021020"
            | "3021030"
            | "3021040"
            | "8032030"
    ) {
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} missing hardLevelGroup 1",
                enemy.enemy_id
            ))
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let (hp_base, speed_base, stance_base): (f64, f64, f64) = match enemy.enemy_id.as_str() {
            "2002020" | "2002021" => (139.5, 100.0, 30.0), // 飞剑 (Flying Sword)
            "2022070" => (148.8, 100.0, 90.0),             // 肃风之梢
            "2022080" => (186.0, 120.0, 90.0),             // 缃叶之梢
            "2022090" => (186.0, 100.0, 90.0),             // 繁花之梢
            "2022100" => (223.2, 66.0, 120.0),             // 嘉实之梢
            "3021020" => (255.75, 100.0, 90.0),            // 「授勋」
            "3021030" => (148.8, 100.0, 90.0),             // 「枪尖」
            "3021040" => (176.7, 100.0, 90.0),             // 「盾」
            "8032030" => (46.5, 100.0, 0.0),               // 「所有或一无所有」
            _ => unreachable!(),
        };
        let hp = scaled_u32(hp_base * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            speed_base * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness = u16::try_from(scaled_u32(
            stance_base * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(
            curve.status_probability,
            "statusProbability",
            &enemy.enemy_id,
        )?;
        let eres_bp = ratio_to_bp(curve.status_resistance, "statusResistance", &enemy.enemy_id)?;
        let mut weaknesses = [false; Element::COUNT];
        let mut resist_bp = [2_000_i16; Element::COUNT];
        let (passive, selector, skills) = match enemy.enemy_id.as_str() {
            "2002020" | "2002021" => {
                // Hidden single weakness (Wind/Thunder/Imaginary) is assigned dynamically on summon.
                // 40% Ice RES, 20% Physical/Fire/Quantum RES, 0% Thunder/Wind/Imaginary RES.
                resist_bp[Element::Ice.index()] = 4_000;
                resist_bp[Element::Thunder.index()] = 0;
                resist_bp[Element::Wind.index()] = 0;
                resist_bp[Element::Imaginary.index()] = 0;
                (
                    EnemyPassiveKind::YanqingFlyingSword,
                    EnemyActionSelector::Sequence(vec![0]),
                    vec![EnemySkillPlan {
                        id: if enemy.enemy_id == "2002020" {
                            "200202001".into()
                        } else {
                            "200202101".into()
                        },
                        action: EnemySkillAction::SingleAttack {
                            element: Element::Ice,
                            multiplier_bp: 24_000, // params=[2.4, 1, 1, 1.2]
                            sp_hit_milli: 10_000,  // spHitBase=10
                            on_hit: None,
                        },
                    }],
                )
            }
            "2022070" => {
                // 肃风之梢: Weak=[Ice, Quantum, Imaginary], Skill01 200% Wind Single + 100% Outrage 2t, spHit=15.
                for elem in [Element::Ice, Element::Quantum, Element::Imaginary] {
                    weaknesses[elem.index()] = true;
                    resist_bp[elem.index()] = 0;
                }
                (
                    EnemyPassiveKind::None,
                    EnemyActionSelector::Sequence(vec![0]),
                    vec![EnemySkillPlan {
                        id: "202207001".into(),
                        action: EnemySkillAction::SingleAttack {
                            element: Element::Wind,
                            multiplier_bp: 20_000, // params=[2.0, 2]
                            sp_hit_milli: 15_000,  // spHitBase=15
                            on_hit: Some(EnemyOnHit::Outrage {
                                base_chance_bp: 10_000,
                                turns: 2,
                            }),
                        },
                    }],
                )
            }
            "2022080" => {
                // 缃叶之梢: Weak=[Fire, Quantum], Skill01 +20% ATK 2t, Skill02 Counter stance, Skill03 250% Thunder Single (spHit=10).
                for elem in [Element::Fire, Element::Quantum] {
                    weaknesses[elem.index()] = true;
                    resist_bp[elem.index()] = 0;
                }
                (
                    EnemyPassiveKind::XuanluYellowTwigCounter {
                        counter_multiplier_bp: 25_000,
                        counter_sp_hit_milli: 10_000,
                    },
                    EnemyActionSelector::Elite(EliteAiKind::XuanluYellowTwig),
                    vec![
                        EnemySkillPlan {
                            id: "202208001".into(),
                            action: EnemySkillAction::XuanluYellowTwigBuff {
                                attack_bp: 2_000, // params=[0.2, 2]
                                turns: 2,
                            },
                        },
                        EnemySkillPlan {
                            id: "202208002".into(),
                            action: EnemySkillAction::XuanluYellowTwigCounter,
                        },
                        EnemySkillPlan {
                            id: "202208003".into(),
                            action: EnemySkillAction::SingleAttack {
                                element: Element::Thunder,
                                multiplier_bp: 25_000, // params=[2.5]
                                sp_hit_milli: 10_000,  // spHitBase=10
                                on_hit: None,
                            },
                        },
                    ],
                )
            }
            "2022090" => {
                // 繁花之梢: Weak=[Ice, Imaginary], Skill01 Heal all enemies by 25% Max HP.
                for elem in [Element::Ice, Element::Imaginary] {
                    weaknesses[elem.index()] = true;
                    resist_bp[elem.index()] = 0;
                }
                (
                    EnemyPassiveKind::None,
                    EnemyActionSelector::Sequence(vec![0]),
                    vec![EnemySkillPlan {
                        id: "202209001".into(),
                        action: EnemySkillAction::HealAllEnemies {
                            max_hp_ratio_bp: 2_500, // params=[0.25]
                        },
                    }],
                )
            }
            "2022100" => {
                // 嘉实之梢: Weak=[Fire, Quantum, Imaginary], Skill01 1st fruit, Skill02 2nd fruit -> Ebon Deer Ultra + 100% AA.
                for elem in [Element::Fire, Element::Quantum, Element::Imaginary] {
                    weaknesses[elem.index()] = true;
                    resist_bp[elem.index()] = 0;
                }
                (
                    EnemyPassiveKind::None,
                    EnemyActionSelector::Elite(EliteAiKind::XuanluFruitTwig),
                    vec![
                        EnemySkillPlan {
                            id: "202210001".into(),
                            action: EnemySkillAction::XuanluFruitTwigGrow { is_final: false },
                        },
                        EnemySkillPlan {
                            id: "202210002".into(),
                            action: EnemySkillAction::XuanluFruitTwigGrow { is_final: true },
                        },
                    ],
                )
            }
            "3021020" => {
                // 「授勋」: Weak=[Physical, Ice], Skill01 血色女皇授勋 (+12% DMG to Argenti, 1/2 stacks),
                // Passive 颠仆的星花阶石 (+20% DMG to killer, 1/2 stacks).
                for elem in [Element::Physical, Element::Ice] {
                    weaknesses[elem.index()] = true;
                    resist_bp[elem.index()] = 0;
                }
                (
                    EnemyPassiveKind::ArgentiHonoredStatue {
                        deathrattle_dmg_bp: 2_000, // 302102002 params=[0.2, 1, 2, 3]
                        normal_stacks: 1,
                        soulfreed_stacks: 2,
                    },
                    EnemyActionSelector::Sequence(vec![0]),
                    vec![EnemySkillPlan {
                        id: "302102001".into(),
                        action: EnemySkillAction::ArgentiHonoredBuff {
                            dmg_per_stack_bp: 1_200, // 302102001 params=[0.12, 1, 2, 3]
                            normal_stacks: 1,
                            soulfreed_stacks: 2,
                        },
                    }],
                )
            }
            "3021030" => {
                // 「枪尖」: Weak=[Physical, Fire], Skill01 纯美骑士之踵 (240%/400% Physical AoE, SP 10),
                // Passive 已死命运风情 (60%/80% own Max HP Physical + 10/20 Toughness to all enemies).
                for elem in [Element::Physical, Element::Fire] {
                    weaknesses[elem.index()] = true;
                    resist_bp[elem.index()] = 0;
                }
                (
                    EnemyPassiveKind::ArgentiSpeartipStatue {
                        normal_max_hp_ratio_bp: 6_000, // 302103002 params=[0.6, 30, 0.8, 60]
                        normal_toughness: 10,
                        soulfreed_max_hp_ratio_bp: 8_000,
                        soulfreed_toughness: 20,
                    },
                    EnemyActionSelector::Sequence(vec![0]),
                    vec![EnemySkillPlan {
                        id: "302103001".into(),
                        action: EnemySkillAction::ArgentiSpeartipAttack {
                            normal_multiplier_bp: 24_000,    // 302103001 params=[2.4, 4]
                            soulfreed_multiplier_bp: 40_000, // Soulfreed
                            sp_hit_milli: 10_000,            // spHitBase=10
                        },
                    }],
                )
            }
            "3021040" => {
                // 「盾」: Weak=[Physical, Thunder], Skill01 捍卫的冕旒 (Barrier to Argenti / all enemies),
                // Passive 飞速欲念摹本 (Barrier to killer / all allies).
                for elem in [Element::Physical, Element::Thunder] {
                    weaknesses[elem.index()] = true;
                    resist_bp[elem.index()] = 0;
                }
                (
                    EnemyPassiveKind::ArgentiShieldStatue,
                    EnemyActionSelector::Sequence(vec![0]),
                    vec![EnemySkillPlan {
                        id: "302104001".into(),
                        action: EnemySkillAction::ArgentiShieldBarrier,
                    }],
                )
            }
            "8032030" => {
                // 「所有或一无所有」: 0 toughness, 0% RES, takes 0 damage, suspended turn, rolls 1..=6 when attacked.
                resist_bp = [0; Element::COUNT];
                (
                    EnemyPassiveKind::AventurineDice,
                    EnemyActionSelector::Sequence(Vec::new()),
                    Vec::new(),
                )
            }
            _ => unreachable!(),
        };
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive,
            debuff_resist_bp: Vec::new(),
            selector,
            skills,
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if matches!(enemy.enemy_id.as_str(), "8022012" | "3022010") {
        // Summon-only templates verified against 4.7.0 MonsterTemplateConfig, MonsterConfig, and MonsterSkillConfig:
        // - 8022012 幼蛰虫 (SamMinion): HPBase 651, AttackBase 18, DefenceBase 210, SpeedBase 132,
        //   StanceBase 180 (60 toughness), StatusResistanceBase 0.2, Weaknesses Quantum/Imaginary.
        // - 3022010 旧梦的回声 (SundayPart): HPBase 279, AttackBase 18, DefenceBase 210, SpeedBase 144,
        //   StanceBase 90 (30 toughness), StatusResistanceBase 0.1, Weaknesses Fire/Thunder/Imaginary.
        let catalog = catalog()?;
        let curves = catalog
            .level_curves
            .get(&1)
            .ok_or_else(|| BattleError::UnsupportedData("missing hardLevelGroup 1".into()))?;
        let curve = curves
            .get(usize::from(enemy.level.saturating_sub(1)))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let (
            hp_base,
            atk_base,
            def_base,
            spd_base,
            stance_base,
            sres_base,
            weaknesses,
            passive,
            skills,
        ) = if enemy.enemy_id == "8022012" {
            let mut w = [false; Element::COUNT];
            w[Element::Quantum.index()] = true;
            w[Element::Imaginary.index()] = true;
            (
                651.0_f64,
                18.0_f64,
                210.0_f64,
                132.0_f64,
                180.0_f64,
                0.2_f64,
                w,
                EnemyPassiveKind::SamJuvenileSting {
                    element: Element::Wind,
                    caster_max_hp_ratio_bp: 1_500, // 802201204 param[0]=0.15
                    toughness: 10,                 // 802201204 param[5]=30 / 3
                    vuln_stacks_added: 1,          // 802201204 param[1]=1
                    vuln_per_stack_bp: 1_000,      // 802201204 param[2]=0.1
                    vuln_max_stacks: 10,           // 802201204 param[4]=10
                    vuln_turns: 3,                 // 802201204 param[3]=3
                    split_delay_ratio_bp: 5_000,
                },
                vec![EnemySkillPlan {
                    id: "802201201".into(),
                    action: EnemySkillAction::SamStingAttack {
                        element: Element::Wind,
                        multiplier_bp: 20_000, // 802201201 param[0]=2.0
                        sp_hit_milli: 10_000,  // spHitBase=10
                        wind_shear_bp: 5_000,  // param[2]=0.5
                        wind_shear_turns: 3,   // param[3]=3
                    },
                }],
            )
        } else {
            let mut w = [false; Element::COUNT];
            w[Element::Fire.index()] = true;
            w[Element::Thunder.index()] = true;
            w[Element::Imaginary.index()] = true;
            (
                279.0_f64,
                18.0_f64,
                210.0_f64,
                144.0_f64,
                90.0_f64,
                0.1_f64,
                w,
                EnemyPassiveKind::SundayEchoSharedHp {
                    break_delay_bp: 5_000,
                },
                vec![EnemySkillPlan {
                    id: "302201001".into(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Imaginary,
                        multiplier_bp: 30_000, // 302201001 param[0]=3.0
                        sp_hit_milli: 10_000,  // spHitBase=10
                        on_hit: Some(EnemyOnHit::ActionDelay {
                            delay_bp: 500,
                            base_chance_bp: 10_000,
                        }), // param[1]=0.05
                    },
                }],
            )
        };
        let hp = scaled_u32(hp_base * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(atk_base * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(def_base * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = u64::from(scaled_u32(
            spd_base * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?);
        let toughness = u16::try_from(scaled_u32(
            stance_base * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "ehr", &enemy.enemy_id)?;
        let eres_bp = ratio_to_bp(sres_base + curve.status_resistance, "eres", &enemy.enemy_id)?;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        for (idx, is_weak) in weaknesses.iter().enumerate() {
            if *is_weak {
                resist_bp[idx] = 0;
            }
        }
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive,
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Sequence(vec![0]),
            skills,
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if matches!(enemy.enemy_id.as_str(), "4032060" | "4032070") {
        // Summon-only parts of 4035010 反造物主，流溢之恨 verified against 4.7.0 MonsterTemplateConfig,
        // MonsterConfig, and MonsterSkillConfig:
        // - 4032060 被囚禁的秘所思 (IronTombCorePart_00): HPBase 1488, AttackBase 18, DefenceBase 210,
        //   SpeedBase 132, no toughness bar, no elemental res/weakness, STAT_CTRL=100%.
        // - 4032070 被操弄的逻各斯 (IronTombCorePart_01): HPBase 1488, AttackBase 18, DefenceBase 210,
        //   SpeedBase 132, no toughness bar, no elemental res/weakness, STAT_CTRL=100%.
        let catalog = catalog()?;
        let curves = catalog
            .level_curves
            .get(&1)
            .ok_or_else(|| BattleError::UnsupportedData("missing hardLevelGroup 1".into()))?;
        let curve = curves
            .get(usize::from(enemy.level.saturating_sub(1)))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let hp = scaled_u32(1488.0 * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = u64::from(scaled_u32(
            132.0 * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?);
        let ehr_bp = ratio_to_bp(curve.status_probability, "ehr", &enemy.enemy_id)?;
        let eres_bp = ratio_to_bp(curve.status_resistance, "eres", &enemy.enemy_id)?;
        let (selector, passive, skills) = if enemy.enemy_id == "4032060" {
            (
                EnemyActionSelector::Elite(EliteAiKind::AntiCreatorPartMythos),
                EnemyPassiveKind::AntiCreatorPartMythos {
                    ally_advance_bp: 2_000, // 403206006 param[0]=0.2
                },
                vec![
                    EnemySkillPlan {
                        id: "403206001".into(), // 致狂乱: params=[3, 0.25, 0.05], spHit=10
                        action: EnemySkillAction::AntiCreatorPartAttack {
                            element: Element::Imaginary,
                            mode: 0,
                            main_multiplier_bp: 30_000,
                            adjacent_multiplier_bp: 0,
                            sp_hit_milli: 10_000,
                            hate_gain_bp: 500,
                            delay_bp: 2_500,
                            sp_drain: 0,
                        },
                    },
                    EnemySkillPlan {
                        id: "403206002".into(), // 亵渎的咒诅 (P1 charge, lock 1)
                        action: EnemySkillAction::AntiCreatorPartCharge {
                            is_logos: false,
                            lock_count: 1,
                        },
                    },
                    EnemySkillPlan {
                        id: "403206003".into(), // 徒留悲剧残响: params=[3, 0.25, 0.05], spHit=10
                        action: EnemySkillAction::AntiCreatorPartAttack {
                            element: Element::Imaginary,
                            mode: 0,
                            main_multiplier_bp: 30_000,
                            adjacent_multiplier_bp: 0,
                            sp_hit_milli: 10_000,
                            hate_gain_bp: 500,
                            delay_bp: 2_500,
                            sp_drain: 0,
                        },
                    },
                    EnemySkillPlan {
                        id: "403206004".into(), // 亿年苦厄燃放 (P2/3 charge, lock 2)
                        action: EnemySkillAction::AntiCreatorPartCharge {
                            is_logos: false,
                            lock_count: 2,
                        },
                    },
                    EnemySkillPlan {
                        id: "403206005".into(), // 永劫回归 (P2/3 recover from 重创)
                        action: EnemySkillAction::AntiCreatorPartRecover,
                    },
                ],
            )
        } else {
            (
                EnemyActionSelector::Elite(EliteAiKind::AntiCreatorPartLogos),
                EnemyPassiveKind::AntiCreatorPartLogos {
                    ally_energy_ratio_bp: 1_500, // 403207007 param[0]=0.15
                },
                vec![
                    EnemySkillPlan {
                        id: "403207001".into(), // 敬混沌: params=[2.5, 2, 0.05], spHit=10
                        action: EnemySkillAction::AntiCreatorPartAttack {
                            element: Element::Quantum,
                            mode: 1,
                            main_multiplier_bp: 25_000,
                            adjacent_multiplier_bp: 20_000,
                            sp_hit_milli: 10_000,
                            hate_gain_bp: 500,
                            delay_bp: 0,
                            sp_drain: 0,
                        },
                    },
                    EnemySkillPlan {
                        id: "403207002".into(), // 痴愚的求索 (P1 charge, lock 1)
                        action: EnemySkillAction::AntiCreatorPartCharge {
                            is_logos: true,
                            lock_count: 1,
                        },
                    },
                    EnemySkillPlan {
                        id: "403207003".into(), // 抹除谬误虚妄: params=[2.5, 2, 0.05], spHit=10
                        action: EnemySkillAction::AntiCreatorPartAttack {
                            element: Element::Quantum,
                            mode: 1,
                            main_multiplier_bp: 25_000,
                            adjacent_multiplier_bp: 20_000,
                            sp_hit_milli: 10_000,
                            hate_gain_bp: 500,
                            delay_bp: 0,
                            sp_drain: 0,
                        },
                    },
                    EnemySkillPlan {
                        id: "403207004".into(), // 大破大立: params=[1, 4, 0.08], spHit=10
                        action: EnemySkillAction::AntiCreatorPartAttack {
                            element: Element::Quantum,
                            mode: 2,
                            main_multiplier_bp: 40_000,
                            adjacent_multiplier_bp: 40_000,
                            sp_hit_milli: 10_000,
                            hate_gain_bp: 800,
                            delay_bp: 0,
                            sp_drain: 1,
                        },
                    },
                    EnemySkillPlan {
                        id: "403207005".into(), // 一场愚者的忤逆 (P2/3 charge)
                        action: EnemySkillAction::AntiCreatorPartCharge {
                            is_logos: true,
                            lock_count: 0,
                        },
                    },
                    EnemySkillPlan {
                        id: "403207006".into(), // 永劫回归 (P2/3 recover from 重创)
                        action: EnemySkillAction::AntiCreatorPartRecover,
                    },
                ],
            )
        };
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 1,
            max_toughness: 0,
            weakness: [false; Element::COUNT],
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive,
            debuff_resist_bp: vec![("STAT_CTRL".into(), 10_000)],
            selector,
            skills,
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp: [0; Element::COUNT],
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "3012030" {
        // 3012030 永眠墓碣 (Monster_W3_DeathPart_00), summoned by 3014020 忆域迷因「何物朝向死亡」.
        // Verified against MonsterTemplateConfig (3012030), MonsterConfig, MonsterSkillConfig (301203001..301203003):
        // Rank=MinionLv2 (普通), HPBase=186, AttackBase=18, DefenceBase=210, SpeedBase=200, StanceBase=90 (30 toughness),
        // StatusResistanceBase=0.1, Weaknesses=[Fire, Wind, Imaginary], 20% RES to others,
        // DebuffResist=[STAT_CTRL_Frozen=100%, STAT_Entangle=100%], fixed 5 HP pips (301203003 param[0]=5),
        // releases captive with +50% Max HP & 300 Energy (301402005 params=[0.5, 300]).
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData("enemy 3012030 missing hardLevelGroup 1".into())
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 3012030 missing level curve {}",
                    enemy.level
                ))
            })?;
        let hp = scaled_u32(186.0 * curve.hp_ratio, "hp", "3012030")?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", "3012030")?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", "3012030")?;
        let speed_micros = scaled_u64(200.0 * curve.speed_ratio * 1_000_000.0, "speed", "3012030")?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            "3012030",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 3012030 toughness overflow".into()))?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "statusProbability", "3012030")?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "statusResistance", "3012030")?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Fire.index()] = true;
        weaknesses[Element::Wind.index()] = true;
        weaknesses[Element::Imaginary.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Fire.index()] = 0;
        resist_bp[Element::Wind.index()] = 0;
        resist_bp[Element::Imaginary.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: "3012030".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::DeathTomb {
                max_pips: 5,
                rescue_hp_ratio_bp: 5_000,
                rescue_energy_milli: 300_000,
            },
            debuff_resist_bp: vec![
                ("STAT_CTRL_Frozen".into(), 10_000),
                ("STAT_Entangle".into(), 10_000),
            ],
            selector: EnemyActionSelector::Elite(EliteAiKind::DeathTomb),
            skills: vec![EnemySkillPlan {
                id: "301203002".into(),
                action: EnemySkillAction::DeathTombIdle,
            }],
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if matches!(
        enemy.enemy_id.as_str(),
        "4012090" | "4012091" | "4012080" | "4032020"
    ) {
        // Batch 26 synthetic summons verified against 4.7.0 MonsterTemplateConfig / MonsterConfig / MonsterSkillConfig:
        // - 4012090 百眼之梢 (Right Part): HPBase=1116, ATK=18, DEF=210, SPD=144, Stance=300 (100), Weak=[Physical, Ice, Quantum]
        // - 4012091 百眼之末 (Left Part):  HPBase=1116, ATK=18, DEF=210, SPD=144, Stance=300 (100), Weak=[Physical, Ice, Quantum]
        // - 4012080 阳雷之鸦 (Crow):       HPBase=697.5, ATK=18, DEF=210, SPD=120, Stance=180 (60), Weak=[Physical, Wind, Quantum]
        // - 4032020 残破容器 (Vessel):     HPBase=465, ATK=18, DEF=210, SPD=100, Stance=180 (60), Weak=[Ice, Thunder, Quantum]
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} missing hardLevelGroup 1",
                enemy.enemy_id
            ))
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let (hp_base, spd_base, stance_base, weaknesses, passive, selector, skills) =
            match enemy.enemy_id.as_str() {
                "4012090" | "4012091" => {
                    let mut w = [false; Element::COUNT];
                    w[Element::Physical.index()] = true;
                    w[Element::Ice.index()] = true;
                    w[Element::Quantum.index()] = true;
                    (
                        1116.0_f64,
                        144.0_f64,
                        300.0_f64,
                        w,
                        EnemyPassiveKind::AquilaPart {
                            is_right: enemy.enemy_id == "4012090",
                        },
                        EnemyActionSelector::Elite(EliteAiKind::AquilaPart),
                        vec![EnemySkillPlan {
                            id: format!("{}01", enemy.enemy_id),
                            action: EnemySkillAction::AquilaPartIdle,
                        }],
                    )
                }
                "4012080" => {
                    let mut w = [false; Element::COUNT];
                    w[Element::Physical.index()] = true;
                    w[Element::Wind.index()] = true;
                    w[Element::Quantum.index()] = true;
                    (
                        697.5_f64,
                        120.0_f64,
                        180.0_f64,
                        w,
                        EnemyPassiveKind::AquilaSunThunderCrow {
                            temp_shift: 10,    // 401208002 param[0]=10
                            thunder_shift: 10, // 401208003
                        },
                        EnemyActionSelector::Elite(EliteAiKind::AquilaCrow),
                        vec![EnemySkillPlan {
                            id: "401208001".into(),
                            action: EnemySkillAction::AquilaCrowAction {
                                single_bp: 25_000,    // 401208001 param[0]=2.5
                                sp_hit_milli: 10_000, // spHitBase=10
                                temp_add: 10,         // 401208002 param[0]=10
                                thunder_add: 10,      // 401208003
                            },
                        }],
                    )
                }
                _ => {
                    // 4032020 残破容器
                    let mut w = [false; Element::COUNT];
                    w[Element::Ice.index()] = true;
                    w[Element::Thunder.index()] = true;
                    w[Element::Quantum.index()] = true;
                    (
                        465.0_f64,
                        100.0_f64,
                        180.0_f64,
                        w,
                        EnemyPassiveKind::FlameReaverVessel {
                            p1_death_dmg_bp: 600, // 403202003 param[1]=0.06
                            p2_death_dmg_bp: 200, // 403202004 param[1]=0.02
                        },
                        EnemyActionSelector::Elite(EliteAiKind::FlameReaverVessel),
                        vec![EnemySkillPlan {
                            id: "403202001".into(),
                            action: EnemySkillAction::FlameReaverVesselIdle,
                        }],
                    )
                }
            };
        let hp = scaled_u32(hp_base * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = u64::from(scaled_u32(
            spd_base * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?);
        let toughness = u16::try_from(scaled_u32(
            stance_base * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "ehr", &enemy.enemy_id)?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "eres", &enemy.enemy_id)?;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        for (idx, is_weak) in weaknesses.iter().enumerate() {
            if *is_weak {
                resist_bp[idx] = 0;
            }
        }
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive,
            debuff_resist_bp: if enemy.enemy_id == "4032020" {
                vec![("STAT_CTRL".into(), 10_000)]
            } else {
                Vec::new()
            },
            selector,
            skills,
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "4012070" || enemy.enemy_id == "4012071" {
        // 4012070 / 4012071 哀悯长臂 (Monster_W4_PolluxPart_00 / 01), summoned by 4014030 玻吕刻斯.
        // Verified against MonsterTemplateConfig (4012070/4012071), MonsterConfig, MonsterSkillConfig:
        // Rank=MinionLv2, HPBase=4.65 (shared HP with Pollux), AttackBase=18, DefenceBase=210,
        // SpeedBase=144, StanceBase=90 (30 toughness), StatusResistanceBase=0.3, DebuffResist=[STAT_CTRL=50%].
        // 4012070 Weaknesses=[Thunder, Quantum, Imaginary]; 4012071 Weaknesses=[Thunder, Wind, Quantum].
        // Skill01 生者不应逃离 params=[1.5], spHit=5; Skill02 死者不应躲避 params=[1, 0.05, 0.5, 0.5], spHit=5.
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} missing hardLevelGroup 1",
                enemy.enemy_id
            ))
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let hp = scaled_u32(4.65 * curve.hp_ratio, "hp", &enemy.enemy_id)?.max(1);
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            144.0 * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(
            curve.status_probability,
            "statusProbability",
            &enemy.enemy_id,
        )?;
        let eres_bp = ratio_to_bp(
            0.3 + curve.status_resistance,
            "statusResistance",
            &enemy.enemy_id,
        )?;
        let mut weaknesses = [false; Element::COUNT];
        let mut resist_bp = [2_000_i16; Element::COUNT];
        weaknesses[Element::Thunder.index()] = true;
        weaknesses[Element::Quantum.index()] = true;
        resist_bp[Element::Thunder.index()] = 0;
        resist_bp[Element::Quantum.index()] = 0;
        if enemy.enemy_id == "4012070" {
            weaknesses[Element::Imaginary.index()] = true;
            resist_bp[Element::Imaginary.index()] = 0;
        } else {
            weaknesses[Element::Wind.index()] = true;
            resist_bp[Element::Wind.index()] = 0;
        }
        let s1_id = if enemy.enemy_id == "4012070" {
            "401207001"
        } else {
            "401207101"
        };
        let s2_id = if enemy.enemy_id == "4012070" {
            "401207002"
        } else {
            "401207102"
        };
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::PolluxArmSharedHp { init_dr_bp: 9_000 },
            debuff_resist_bp: vec![("STAT_CTRL".into(), 5_000)],
            selector: EnemyActionSelector::Elite(EliteAiKind::PolluxArm),
            skills: vec![
                EnemySkillPlan {
                    id: s1_id.into(),
                    action: EnemySkillAction::PolluxArmBasic {
                        multiplier_bp: 15_000,
                        sp_hit_milli: 5_000,
                    },
                },
                EnemySkillPlan {
                    id: s2_id.into(),
                    action: EnemySkillAction::PolluxArmEmpoweredBlast {
                        main_multiplier_bp: 10_000,
                        adjacent_multiplier_bp: 5_000,
                        decay_max_hp_bp: 500,
                        hp_threshold_bp: 5_000,
                        sp_hit_milli: 5_000,
                    },
                },
            ],
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "5032010" {
        // 5032010 狂兽的胚芽 (Monster_W5_Witch_00), summoned by 5034010 堕神之血•亚婆离.
        // Verified against MonsterTemplateConfig (5032010), MonsterConfig (503201002), MonsterSkillConfig (503201001..503201002):
        // Rank=MinionLv2, HPBase=279, AttackBase=18, DefenceBase=210, SpeedBase=132, StanceBase=90 (30 toughness),
        // StatusResistanceBase=0.1, Weaknesses=[Fire, Wind, Imaginary], 20% RES to [Physical, Ice, Thunder, Quantum].
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData("enemy 5032010 missing hardLevelGroup 1".into())
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 5032010 missing level curve {}",
                    enemy.level
                ))
            })?;
        let hp = scaled_u32(279.0 * curve.hp_ratio, "hp", "5032010")?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", "5032010")?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", "5032010")?;
        let speed_micros = scaled_u64(132.0 * curve.speed_ratio * 1_000_000.0, "speed", "5032010")?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            "5032010",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 5032010 toughness overflow".into()))?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "statusProbability", "5032010")?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "statusResistance", "5032010")?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Fire.index()] = true;
        weaknesses[Element::Wind.index()] = true;
        weaknesses[Element::Imaginary.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Fire.index()] = 0;
        resist_bp[Element::Wind.index()] = 0;
        resist_bp[Element::Imaginary.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: "5032010".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::ApoliSprout {
                decay_threshold: 3,
                phantom_turns: 2,
                hp_drain_bp: 1_000, // 10% max HP reduction (params[4]=0.1)
            },
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Sequence(vec![0, 1]),
            skills: vec![
                EnemySkillPlan {
                    id: "503201001".into(),
                    action: EnemySkillAction::ApoliSproutStrike {
                        element: Element::Quantum,
                        multiplier_bp: 22_000, // params[0]=2.2
                        sp_hit_milli: 10_000,  // spHitBase=10
                        decay_threshold: 3,
                        phantom_turns: 2,
                        hp_drain_bp: 1_000,
                    },
                },
                EnemySkillPlan {
                    id: "503201002".into(),
                    action: EnemySkillAction::ApoliSproutFeedforward {
                        heal_ratio_bp: 200,  // params[0]=0.02
                        dmg_bonus_bp: 1_000, // params[1]=0.1
                        dmg_turns: 2,        // params[2]=2
                        max_stacks: 5,       // params[3]=5
                    },
                },
            ],
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "8012040" {
        // 8012040 喜剧学家 (Monster_W5_Shell_00), summoned by 8015030 万色返空主，归寂.
        // Verified against MonsterTemplateConfig (8012040), MonsterConfig (801204001), MonsterSkillConfig (801204001..801204003):
        // Rank=MinionLv2, HPBase=279, AttackBase=18, DefenceBase=210, SpeedBase=167, StanceBase=90 (30 toughness),
        // StatusResistanceBase=0.1, Weaknesses=[Physical, Fire, Imaginary], 20% RES to [Ice, Thunder, Wind, Quantum].
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData("enemy 8012040 missing hardLevelGroup 1".into())
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 8012040 missing level curve {}",
                    enemy.level
                ))
            })?;
        let hp = scaled_u32(279.0 * curve.hp_ratio, "hp", "8012040")?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", "8012040")?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", "8012040")?;
        let speed_micros = scaled_u64(167.0 * curve.speed_ratio * 1_000_000.0, "speed", "8012040")?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            "8012040",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 8012040 toughness overflow".into()))?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "statusProbability", "8012040")?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "statusResistance", "8012040")?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Physical.index()] = true;
        weaknesses[Element::Fire.index()] = true;
        weaknesses[Element::Imaginary.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Physical.index()] = 0;
        resist_bp[Element::Fire.index()] = 0;
        resist_bp[Element::Imaginary.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: "8012040".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::GuijiComedian {
                tragedy_vuln_bp: 1_500, // 15% incoming vulnerability (悲剧内核)
                tragedy_turns: 2,
            },
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Sequence(vec![0]),
            skills: vec![EnemySkillPlan {
                id: "801204001".into(),
                action: EnemySkillAction::GuijiComedianStrike {
                    element: Element::Quantum,
                    multiplier_bp: 20_000, // params[0]=2.0
                    sp_hit_milli: 5_000,   // spHitBase=5
                },
            }],
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if matches!(
        enemy.enemy_id.as_str(),
        "5012070" | "5012080" | "5014011" | "5012120"
    ) {
        // Batch 29 synthetic summons verified against 4.7.0 MonsterTemplateConfig / MonsterConfig / MonsterSkillConfig:
        // - 5012070 1号输出端: HPBase=46.5, ATK=18, DEF=210, SPD=120, Stance=300 (100), Weak=[Wind, Quantum, Imaginary]
        // - 5012080 2号输出端: HPBase=46.5, ATK=18, DEF=210, SPD=120, Stance=300 (100), Weak=[Wind, Quantum, Imaginary]
        // - 5014011 直播小助手: HPBase=837, ATK=18, DEF=210, SPD=144, Stance=450 (150), Weak=[Fire, Quantum, Imaginary]
        // - 5012120 「合金保姆」: HPBase=279, ATK=18, DEF=210, SPD=160, Stance=180 (60), Weak=[Fire, Thunder, Imaginary]
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} missing hardLevelGroup 1",
                enemy.enemy_id
            ))
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let (hp_base, spd_base, stance_base, weaknesses, passive, selector, skills) =
            match enemy.enemy_id.as_str() {
                "5012070" | "5012080" => {
                    let is_ally_node = enemy.enemy_id == "5012070";
                    let mut w = [false; Element::COUNT];
                    w[Element::Wind.index()] = true;
                    w[Element::Quantum.index()] = true;
                    w[Element::Imaginary.index()] = true;
                    (
                        46.5_f64,
                        120.0_f64,
                        300.0_f64,
                        w,
                        EnemyPassiveKind::SparkleConOutputNode { is_ally_node },
                        EnemyActionSelector::Elite(EliteAiKind::SparkleConOutputNode),
                        vec![EnemySkillPlan {
                            id: format!("{}01", enemy.enemy_id),
                            action: EnemySkillAction::SparkleConOutputNodeAct { is_ally_node },
                        }],
                    )
                }
                "5014011" => {
                    let mut w = [false; Element::COUNT];
                    w[Element::Fire.index()] = true;
                    w[Element::Quantum.index()] = true;
                    w[Element::Imaginary.index()] = true;
                    (
                        837.0_f64,
                        144.0_f64,
                        450.0_f64,
                        w,
                        EnemyPassiveKind::SparkleConAssistant,
                        EnemyActionSelector::Elite(EliteAiKind::SparkleConAssistant),
                        vec![
                            EnemySkillPlan {
                                id: "501401101".into(),
                                action: EnemySkillAction::SingleAttack {
                                    element: Element::Quantum,
                                    multiplier_bp: 25_000, // param[0]=2.5
                                    sp_hit_milli: 10_000,  // spHitBase=10
                                    on_hit: None,
                                },
                            },
                            EnemySkillPlan {
                                id: "501401102".into(),
                                action: EnemySkillAction::AllAttack {
                                    element: Element::Quantum,
                                    multiplier_bp: 35_000, // param[0]=3.5
                                    sp_hit_milli: 10_000,  // spHitBase=10
                                    on_hit: None,
                                },
                            },
                        ],
                    )
                }
                _ => {
                    // 5012120 「合金保姆」
                    let mut w = [false; Element::COUNT];
                    w[Element::Fire.index()] = true;
                    w[Element::Thunder.index()] = true;
                    w[Element::Imaginary.index()] = true;
                    (
                        279.0_f64,
                        160.0_f64,
                        180.0_f64,
                        w,
                        EnemyPassiveKind::PomPomKingEnemyNanny {
                            death_punchline: 5, // 501212003 param[0]=5
                        },
                        EnemyActionSelector::Elite(EliteAiKind::PomPomKingEnemyNanny),
                        vec![
                            EnemySkillPlan {
                                id: "501212001".into(),
                                action: EnemySkillAction::SingleAttack {
                                    element: Element::Quantum,
                                    multiplier_bp: 30_000, // param[0]=3
                                    sp_hit_milli: 10_000,  // spHitBase=10
                                    on_hit: None,
                                },
                            },
                            EnemySkillPlan {
                                id: "501212002".into(),
                                action: EnemySkillAction::SingleAttack {
                                    element: Element::Quantum,
                                    multiplier_bp: 20_000, // param[0]=2
                                    sp_hit_milli: 10_000,  // spHitBase=10
                                    on_hit: Some(EnemyOnHit::Debuff {
                                        kind: EnemyDebuffKind::DefenseDown,
                                        base_chance_bp: 10_000,
                                        magnitude_bp: 5_000, // param[1]=0.5
                                        turns: 2,            // param[2]=2
                                    }),
                                },
                            },
                        ],
                    )
                }
            };
        let hp = scaled_u32(hp_base * curve.hp_ratio, "hp", &enemy.enemy_id)?.max(1);
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            spd_base * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness =
            (scaled_u32(stance_base / 3.0, "toughness", &enemy.enemy_id)? as u16).max(1);
        let ehr_bp = ratio_to_bp(curve.status_probability, "effectHitRate", &enemy.enemy_id)?;
        let eres_bp = ratio_to_bp(
            0.1 + curve.status_resistance,
            "effectResistance",
            &enemy.enemy_id,
        )?;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        for (idx, is_weak) in weaknesses.iter().enumerate() {
            if *is_weak {
                resist_bp[idx] = 0;
            }
        }
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive,
            debuff_resist_bp: Vec::new(),
            selector,
            skills,
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "502302001" {
        // 502302001 吞神子嗣 (summoned by 5014030): MonsterTemplateID 5023020 with HPModifyRatio 0.4375,
        // StanceModifyValue -120 (540 -> 420 -> toughness 140), 1 action/turn.
        let base_input = OfficialEnemy {
            unit_id: enemy.unit_id.clone(),
            enemy_id: "5023020".into(),
            level: enemy.level,
        };
        let (mut kit, mut stats) = build_official_enemy(&base_input)?;
        kit.enemy_id = "502302001".into();
        kit.actions_per_turn = 1;
        kit.starts_dormant = true;
        kit.max_toughness = kit.max_toughness.saturating_sub(40).max(1);
        let scaled_hp = ((u64::from(stats.hp) * 4_375) / 10_000).max(1);
        stats.hp = u32::try_from(scaled_hp).unwrap_or(stats.hp);
        stats.base_hp = stats.hp;
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "5022010" {
        // 5022010 邪愿莲华 (summoned by 5024010): MinionLv2.
        // MonsterTemplateConfig: HPBase 334.8, AttackBase 18, DefenceBase 210, SpeedBase 150,
        // StanceBase 90 (/3 = 30), StatusResistanceBase 0.1.
        // MonsterConfig: StanceWeakList [Fire, Ice, Imaginary], DamageTypeResistance 0.2 on others.
        let catalog = catalog()?;
        let curve = catalog
            .level_curves
            .get(&1)
            .and_then(|rows| rows.iter().find(|row| row.level == enemy.level))
            .ok_or_else(|| {
                BattleError::UnsupportedData(format!(
                    "enemy {} level {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let hp = scaled_u32(334.8 * curve.hp_ratio, "hp", &enemy.enemy_id)?.max(1);
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            150.0 * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(
            curve.status_probability,
            "statusProbability",
            &enemy.enemy_id,
        )?;
        let eres_bp = ratio_to_bp(
            0.1 + curve.status_resistance,
            "statusResistance",
            &enemy.enemy_id,
        )?;
        let mut weaknesses = [false; Element::COUNT];
        let mut resist_bp = [2_000_i16; Element::COUNT];
        for elem in [Element::Fire, Element::Ice, Element::Imaginary] {
            weaknesses[elem.index()] = true;
            resist_bp[elem.index()] = 0;
        }
        let kit = OfficialEnemyKit {
            enemy_id: "5022010".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::EvilLotusBudMockery { death_punchline: 5 },
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Elite(EliteAiKind::EvilLotusBud),
            skills: vec![EnemySkillPlan {
                id: "502201001".into(),
                action: EnemySkillAction::EvilLotusBudBloom,
            }],
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if matches!(enemy.enemy_id.as_str(), "8012146" | "8013145" | "8012147") {
        // 8012146 灾虐的右手 / 8013145 反物质引擎 / 8012147 黎明的左手 (parts of 8015012 诛尽杀绝的灭星兽).
        // Verified against 4.7.0 MonsterTemplateConfig, MonsterConfig, and MonsterSkillConfig.
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} missing hardLevelGroup 1",
                enemy.enemy_id
            ))
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let is_engine = enemy.enemy_id == "8013145";
        let is_right = enemy.enemy_id == "8012146";
        let hp_base = if is_engine { 1674.0 } else { 1395.0 };
        let stance_base = if is_engine { 420.0 } else { 300.0 };
        let hp = scaled_u32(hp_base * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            90.0 * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness = u16::try_from(scaled_u32(
            stance_base * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(
            curve.status_probability,
            "statusProbability",
            &enemy.enemy_id,
        )?;
        let eres_bp = ratio_to_bp(
            0.2 + curve.status_resistance,
            "statusResistance",
            &enemy.enemy_id,
        )?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Physical.index()] = true;
        weaknesses[Element::Fire.index()] = true;
        if is_right || is_engine {
            weaknesses[Element::Ice.index()] = true;
        }
        if !is_right {
            weaknesses[Element::Wind.index()] = true;
        }
        let mut resist_bp = [0_i16; Element::COUNT];
        resist_bp[Element::Thunder.index()] = 4_000;
        if is_right {
            resist_bp[Element::Wind.index()] = 2_000;
            resist_bp[Element::Quantum.index()] = 4_000;
            resist_bp[Element::Imaginary.index()] = 6_000;
        } else if is_engine {
            resist_bp[Element::Quantum.index()] = 6_000;
            resist_bp[Element::Imaginary.index()] = 6_000;
        } else {
            resist_bp[Element::Ice.index()] = 2_000;
            resist_bp[Element::Quantum.index()] = 6_000;
            resist_bp[Element::Imaginary.index()] = 4_000;
        }
        let (selector, skills) = if is_right {
            (
                EnemyActionSelector::Elite(EliteAiKind::AsDoomsdayRightHand),
                vec![
                    EnemySkillPlan {
                        id: "801214601".into(),
                        action: EnemySkillAction::AsDoomsdayRightHandAttack {
                            multiplier_bp: 26_000,
                            sp_hit_milli: 5_000,
                            enchant_count: 0,
                        },
                    },
                    EnemySkillPlan {
                        id: "801214602".into(),
                        action: EnemySkillAction::AsDoomsdayRightHandAttack {
                            multiplier_bp: 26_000,
                            sp_hit_milli: 10_000,
                            enchant_count: 2,
                        },
                    },
                    EnemySkillPlan {
                        id: "801214603".into(),
                        action: EnemySkillAction::AsDoomsdayRightHandAttack {
                            multiplier_bp: 30_000,
                            sp_hit_milli: 15_000,
                            enchant_count: 3,
                        },
                    },
                ],
            )
        } else if is_engine {
            (
                EnemyActionSelector::Elite(EliteAiKind::AsDoomsdayEngine),
                vec![
                    EnemySkillPlan {
                        id: "801314501".into(),
                        action: EnemySkillAction::AsDoomsdayEngineBuff {
                            target_right: true,
                            target_left: false,
                        },
                    },
                    EnemySkillPlan {
                        id: "801314502".into(),
                        action: EnemySkillAction::AsDoomsdayEngineBuff {
                            target_right: false,
                            target_left: true,
                        },
                    },
                    EnemySkillPlan {
                        id: "801314503".into(),
                        action: EnemySkillAction::AsDoomsdayEngineBuff {
                            target_right: true,
                            target_left: true,
                        },
                    },
                    EnemySkillPlan {
                        id: "801314504".into(),
                        action: EnemySkillAction::AsDoomsdayEngineSingle {
                            multiplier_bp: 44_000,
                            sp_hit_milli: 20_000,
                        },
                    },
                    EnemySkillPlan {
                        id: "801314505".into(),
                        action: EnemySkillAction::AsDoomsdayEngineCharge,
                    },
                    EnemySkillPlan {
                        id: "801314506".into(),
                        action: EnemySkillAction::AsDoomsdayEngineAoe {
                            multiplier_bp: 56_000,
                            sp_hit_milli: 15_000,
                            inflict_curse: true,
                        },
                    },
                    EnemySkillPlan {
                        id: "801314507".into(),
                        action: EnemySkillAction::AsDoomsdayEngineCurse,
                    },
                    EnemySkillPlan {
                        id: "801314508".into(),
                        action: EnemySkillAction::AsDoomsdayEngineAoe {
                            multiplier_bp: 36_000,
                            sp_hit_milli: 15_000,
                            inflict_curse: false,
                        },
                    },
                ],
            )
        } else {
            (
                EnemyActionSelector::Elite(EliteAiKind::AsDoomsdayLeftHand),
                vec![
                    EnemySkillPlan {
                        id: "801214701".into(),
                        action: EnemySkillAction::AsDoomsdayLeftHandAttack {
                            multiplier_bp: 44_000,
                            sp_hit_milli: 15_000,
                            inflict_enchant: false,
                        },
                    },
                    EnemySkillPlan {
                        id: "801214702".into(),
                        action: EnemySkillAction::AsDoomsdayLeftHandAttack {
                            multiplier_bp: 48_000,
                            sp_hit_milli: 20_000,
                            inflict_enchant: true,
                        },
                    },
                    EnemySkillPlan {
                        id: "801214703".into(),
                        action: EnemySkillAction::AsDoomsdayLeftHandAttack {
                            multiplier_bp: 48_000,
                            sp_hit_milli: 20_000,
                            inflict_enchant: true,
                        },
                    },
                ],
            )
        };
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: if is_engine { 2 } else { 1 },
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::AsDoomsdayPart {
                is_quantum_mark: is_right,
                is_imaginary_mark: !is_right && !is_engine,
                has_safeguard: !is_engine,
                unbroken_dr_bp: 5_000,
                broken_vuln_bp: 10_000,
                broken_delay_bp: 10_000,
                tenacity_base_dr_bp: 2_000,
                tenacity_per_weak_bp: 500,
                collision_mult_bp: 12_000,
                collision_delay_bp: 5_000,
                collision_dot_bp: 6_000,
            },
            debuff_resist_bp: vec![("STAT_CTRL".into(), 10_000)],
            selector,
            skills,
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "8022031" || enemy.enemy_id == "8022021" {
        // 8022031 蚀蛰虫 (IF) & 8022021 次蛰虫 (IF), summoned by 8025011 遮天蔽日的噬星蠹.
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} missing hardLevelGroup 1",
                enemy.enemy_id
            ))
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let is_gnaw = enemy.enemy_id == "8022031";
        let hp = scaled_u32(
            (if is_gnaw { 1255.5 } else { 1116.0 }) * curve.hp_ratio,
            "hp",
            &enemy.enemy_id,
        )?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            (if is_gnaw { 110.0 } else { 100.0 }) * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness = u16::try_from(scaled_u32(
            180.0 * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(
            curve.status_probability,
            "statusProbability",
            &enemy.enemy_id,
        )?;
        let eres_bp = ratio_to_bp(
            (if is_gnaw { 0.1 } else { 0.2 }) + curve.status_resistance,
            "statusResistance",
            &enemy.enemy_id,
        )?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Physical.index()] = true;
        weaknesses[Element::Imaginary.index()] = true;
        let third_weak = if is_gnaw { Element::Ice } else { Element::Fire };
        weaknesses[third_weak.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Physical.index()] = 0;
        resist_bp[Element::Imaginary.index()] = 0;
        resist_bp[third_weak.index()] = 0;
        let (passive, debuff_resist_bp, selector, skills) = if is_gnaw {
            (
                EnemyPassiveKind::AsStarcrusherGnawSting {
                    death_hp_ratio_bp: 800,
                    death_vuln_per_stack_bp: 1_000,
                    death_vuln_turns: 3,
                    death_vuln_max_stacks: 10,
                    death_party_heal_bp: 1_000,
                },
                Vec::new(),
                EnemyActionSelector::Elite(EliteAiKind::AsStarcrusherGnawSting),
                vec![EnemySkillPlan {
                    id: "802203101".into(),
                    action: EnemySkillAction::AsStarcrusherGnawAttack {
                        multiplier_bp: 16_000,
                        sp_hit_milli: 10_000,
                        entangle_delay_bp: 5_000,
                        entangle_dot_bp: 3_000,
                    },
                }],
            )
        } else {
            (
                EnemyPassiveKind::AsStarcrusherLesserSting {
                    death_hp_ratio_bp: 800,
                    death_vuln_per_stack_bp: 1_000,
                    death_vuln_turns: 3,
                    death_vuln_max_stacks: 10,
                    death_party_sp: 1,
                },
                vec![("STAT_CTRL_Frozen".into(), 7_500)],
                EnemyActionSelector::Elite(EliteAiKind::AsStarcrusherLesserSting),
                vec![
                    EnemySkillPlan {
                        id: "802202101".into(),
                        action: EnemySkillAction::AsStarcrusherLesserCharge,
                    },
                    EnemySkillPlan {
                        id: "802202102".into(),
                        action: EnemySkillAction::AsStarcrusherLesserDetonate {
                            main_multiplier_bp: 22_000,
                            adjacent_multiplier_bp: 22_000,
                            sp_hit_milli: 10_000,
                            outrage_turns: 2,
                        },
                    },
                ],
            )
        };
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive,
            debuff_resist_bp,
            selector,
            skills,
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if matches!(
        enemy.enemy_id.as_str(),
        "2032042" | "2032052" | "2032062" | "8012204" | "8012214" | "8012205"
    ) {
        // Batch 34 synthetic summons verified against 4.7.0 MonsterTemplateConfig / MonsterConfig / MonsterSkillConfig:
        // AS Feixiao (2035012) shared-HP parts:
        // - 2032042 喰云之首 (Head): HP=4650, ATK=15, DEF=210, SPD=86, Stance=660 (220), Weak=[Phys, Fire, Wind, Quantum], Res=30%
        // - 2032052 裂维之爪 (Claw): HP=4650, ATK=18, DEF=210, SPD=118, Stance=660 (220), Weak=[Phys, Fire, Thunder, Wind], Res=30%
        // - 2032062 辟尘之尾 (Tail): HP=4650, ATK=18, DEF=210, SPD=104, Stance=660 (220), Weak=[Phys, Thunder, Wind, Quantum], Res=30%
        // AS Instigator (8015022) lotuses:
        // - 8012204 丰饶玄莲 (P1): HP=465, ATK=18, DEF=210, SPD=120, Stance=300 (100), Weak=[Fire, Thunder, Wind, Imag], Res=20%
        // - 8012214 破灭玄莲: HP=697.5, ATK=18, DEF=210, SPD=120, Stance=240 (80), Weak=[Fire, Thunder, Wind, Imag], Res=30%
        // - 8012205 丰饶玄莲 (P2): HP=465, ATK=18, DEF=210, SPD=120, Stance=300 (100), Weak=[Fire, Thunder, Wind, Imag], Res=20%
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} missing hardLevelGroup 1",
                enemy.enemy_id
            ))
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let (hp_base, atk_base, spd_base, stance_base, status_res_base, weak_elems) =
            match enemy.enemy_id.as_str() {
                "2032042" => (
                    4650.0,
                    15.0,
                    86.0,
                    660.0,
                    0.3,
                    [
                        Element::Physical,
                        Element::Fire,
                        Element::Wind,
                        Element::Quantum,
                    ],
                ),
                "2032052" => (
                    4650.0,
                    18.0,
                    118.0,
                    660.0,
                    0.3,
                    [
                        Element::Physical,
                        Element::Fire,
                        Element::Thunder,
                        Element::Wind,
                    ],
                ),
                "2032062" => (
                    4650.0,
                    18.0,
                    104.0,
                    660.0,
                    0.3,
                    [
                        Element::Physical,
                        Element::Thunder,
                        Element::Wind,
                        Element::Quantum,
                    ],
                ),
                "8012204" | "8012205" => (
                    465.0,
                    18.0,
                    120.0,
                    300.0,
                    0.2,
                    [
                        Element::Fire,
                        Element::Thunder,
                        Element::Wind,
                        Element::Imaginary,
                    ],
                ),
                _ => (
                    697.5,
                    18.0,
                    120.0,
                    240.0,
                    0.3,
                    [
                        Element::Fire,
                        Element::Thunder,
                        Element::Wind,
                        Element::Imaginary,
                    ],
                ),
            };
        let hp = scaled_u32(hp_base * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(atk_base * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            spd_base * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness = u16::try_from(scaled_u32(
            stance_base * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(
            curve.status_probability,
            "statusProbability",
            &enemy.enemy_id,
        )?;
        let eres_bp = ratio_to_bp(
            status_res_base + curve.status_resistance,
            "statusResistance",
            &enemy.enemy_id,
        )?;
        let mut weaknesses = [false; Element::COUNT];
        let mut resist_bp = [2_000_i16; Element::COUNT];
        for elem in weak_elems {
            weaknesses[elem.index()] = true;
            resist_bp[elem.index()] = 0;
        }
        let (passive, skills) = match enemy.enemy_id.as_str() {
            "2032042" => (
                EnemyPassiveKind::AsFeixiaoPart { part_kind: 0 },
                vec![EnemySkillPlan {
                    id: "203204201".into(),
                    action: EnemySkillAction::AsFeixiaoPartAttack {
                        part_kind: 0,
                        element: Element::Wind,
                        normal_mult_bp: 24_000,   // 2.4
                        resonant_mult_bp: 36_000, // 3.6
                        blast: false,
                        sp_hit_milli: 10_000,
                    },
                }],
            ),
            "2032052" => (
                EnemyPassiveKind::AsFeixiaoPart { part_kind: 1 },
                vec![EnemySkillPlan {
                    id: "203205201".into(),
                    action: EnemySkillAction::AsFeixiaoPartAttack {
                        part_kind: 1,
                        element: Element::Wind,
                        normal_mult_bp: 30_000,   // 3.0
                        resonant_mult_bp: 48_000, // 4.8
                        blast: true,
                        sp_hit_milli: 10_000,
                    },
                }],
            ),
            "2032062" => (
                EnemyPassiveKind::AsFeixiaoPart { part_kind: 2 },
                vec![EnemySkillPlan {
                    id: "203206201".into(),
                    action: EnemySkillAction::AsFeixiaoPartAttack {
                        part_kind: 2,
                        element: Element::Wind,
                        normal_mult_bp: 24_000,   // 2.4
                        resonant_mult_bp: 36_000, // 3.6
                        blast: false,
                        sp_hit_milli: 10_000,
                    },
                }],
            ),
            "8012204" => (
                EnemyPassiveKind::AsInstigatorAbundanceLotus {
                    phase2: false,
                    unbroken_dr_bp: 5_000,    // PassiveSkill03 params[0]=0.5
                    death_boss_hp_bp: 400,    // PassiveSkill01 params[0]=0.04
                    death_boss_toughness: 55, // PassiveSkill01 params[1]=165 -> 55
                    death_team_energy_milli: 10_000, // PassiveSkill01 params[2]=10
                },
                vec![EnemySkillPlan {
                    id: "801220401".into(),
                    action: EnemySkillAction::AsInstigatorAbundanceDrain {
                        energy_drain_milli: 5_000, // Skill01 params[0]=5
                        phase2: false,
                    },
                }],
            ),
            "8012205" => (
                EnemyPassiveKind::AsInstigatorAbundanceLotus {
                    phase2: true,
                    unbroken_dr_bp: 5_000,    // PassiveSkill03 params[0]=0.5
                    death_boss_hp_bp: 330,    // PassiveSkill01 params[0]=0.033
                    death_boss_toughness: 45, // PassiveSkill01 params[1]=135 -> 45
                    death_team_energy_milli: 10_000, // PassiveSkill01 params[2]=10
                },
                vec![EnemySkillPlan {
                    id: "801220501".into(),
                    action: EnemySkillAction::AsInstigatorAbundanceDrain {
                        energy_drain_milli: 5_000, // Skill01 params[0]=5
                        phase2: true,
                    },
                }],
            ),
            _ => (
                EnemyPassiveKind::AsInstigatorDestructionLotus {
                    unbroken_dr_bp: 5_000,     // PassiveSkill03 params[0]=0.5
                    break_delay_bp: 5_000,     // PassiveSkill03 params[1]=0.5
                    broken_vuln_bp: 2_000,     // PassiveSkill03 params[2]=0.2
                    death_boss_hp_bp: 400,     // PassiveSkill01 params[0]=0.04
                    death_boss_toughness: 55,  // PassiveSkill01 params[1]=165 -> 55
                    death_team_heal_bp: 2_500, // PassiveSkill01 params[2]=0.25
                },
                vec![EnemySkillPlan {
                    id: "801221401".into(),
                    action: EnemySkillAction::AsInstigatorDestructionPrana {
                        prana_bp: 2_500,        // Skill03 params[0]=0.25
                        prana_turns: 2,         // Skill03 params[1]=2
                        base_chance_bp: 15_000, // Skill03 params[2]=1.5
                        sp_hit_milli: 10_000,   // spHitBase=10
                    },
                }],
            ),
        };
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive,
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Sequence(vec![0]),
            skills,
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "1004026" {
        // 1004026 杰帕德 (AS), summoned on battle start by 1004014 无望冽风的幻灭者.
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} missing hardLevelGroup 1",
                enemy.enemy_id
            ))
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let hp = scaled_u32(2790.0 * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            125.0 * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness = u16::try_from(scaled_u32(
            600.0 * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(
            curve.status_probability,
            "statusProbability",
            &enemy.enemy_id,
        )?;
        let eres_bp = ratio_to_bp(
            0.2 + curve.status_resistance,
            "statusResistance",
            &enemy.enemy_id,
        )?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Thunder.index()] = true;
        weaknesses[Element::Quantum.index()] = true;
        weaknesses[Element::Imaginary.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Thunder.index()] = 0;
        resist_bp[Element::Quantum.index()] = 0;
        resist_bp[Element::Imaginary.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 2,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::AsCocoliaGepard {
                tenacity_base_dr_bp: 2_000,
                tenacity_per_weak_bp: 500,
            },
            debuff_resist_bp: vec![("STAT_CTRL".into(), 10_000)],
            selector: EnemyActionSelector::Elite(EliteAiKind::AsCocoliaGepard),
            skills: vec![
                EnemySkillPlan {
                    id: "100402601".into(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Ice,
                        multiplier_bp: 30_000,
                        sp_hit_milli: 10_000,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: "100402602".into(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Ice,
                        multiplier_bp: 36_000,
                        sp_hit_milli: 15_000,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: "100402603".into(),
                    action: EnemySkillAction::AsCocoliaGepardGuard {
                        shield_ratio_bp: 3_000,
                    },
                },
                EnemySkillPlan {
                    id: "100402608".into(),
                    action: EnemySkillAction::AsCocoliaGepardCounter {
                        multiplier_bp: 36_000,
                        sp_hit_milli: 15_000,
                    },
                },
            ],
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    if enemy.enemy_id == "1002015" || enemy.enemy_id == "1002016" {
        // 1002015 / 1002016 冰锋 (AS), summoned by 1004014 无望冽风的幻灭者.
        let is_first = enemy.enemy_id == "1002015";
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} missing hardLevelGroup 1",
                enemy.enemy_id
            ))
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let hp = scaled_u32(69.75 * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            144.0 * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(
            curve.status_probability,
            "statusProbability",
            &enemy.enemy_id,
        )?;
        let eres_bp = ratio_to_bp(
            0.2 + curve.status_resistance,
            "statusResistance",
            &enemy.enemy_id,
        )?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Fire.index()] = true;
        let second_weak = if is_first {
            Element::Thunder
        } else {
            Element::Quantum
        };
        weaknesses[second_weak.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Fire.index()] = 0;
        resist_bp[second_weak.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::AsCocoliaIceEdge {
                is_first,
                tenacity_base_dr_bp: 2_000,
                tenacity_per_weak_bp: 500,
            },
            debuff_resist_bp: vec![("STAT_CTRL_Frozen".into(), 10_000)],
            selector: EnemyActionSelector::Elite(EliteAiKind::AsCocoliaIceEdge),
            skills: vec![EnemySkillPlan {
                id: if is_first {
                    "100201501".into()
                } else {
                    "100201601".into()
                },
                action: EnemySkillAction::AsCocoliaIceEdgeAoe {
                    multiplier_bp: 15_000,
                    sp_hit_milli: 10_000,
                },
            }],
        };
        let stats = Stats {
            level: enemy.level,
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense,
            base_defense: defense,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            flat_speed_micros: 0,
            resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: ehr_bp,
            effect_resistance_bp: eres_bp,
            energy_regeneration_bp: 0,
        };
        return Ok((kit, stats));
    }
    build_official_enemy(enemy)
}

fn rank_tier_for(rank: &str) -> u8 {
    match rank {
        "首领" => 3,
        "精英" => 2,
        "普通" => 1,
        _ => 0,
    }
}

pub(super) fn build_official_enemy(
    enemy: &OfficialEnemy,
) -> Result<(OfficialEnemyKit, Stats), BattleError> {
    if !supports_official_enemy(&enemy.enemy_id) {
        return Err(BattleError::UnsupportedData(format!(
            "official enemy {}",
            enemy.enemy_id
        )));
    }
    let catalog = catalog()?;
    let raw = catalog
        .enemies
        .get(&enemy.enemy_id)
        .ok_or_else(|| BattleError::UnsupportedData(format!("enemy {}", enemy.enemy_id)))?;
    let resolved = resolve_enemy_stats(catalog, raw, enemy.level)?;
    let kit = build_verified_kit(raw, resolved)?;
    let stats = Stats {
        level: resolved.level,
        hp: resolved.hp,
        base_hp: resolved.hp,
        attack: resolved.attack,
        base_attack: resolved.attack,
        defense: resolved.defense,
        base_defense: resolved.defense,
        base_aggro: 100,
        base_speed_micros: resolved.speed_micros,
        flat_speed_micros: 0,
        resist_bp: resolved.resist_bp,
        crit_rate_bp: 0,
        crit_damage_bp: 0,
        element_damage_bp: [0; Element::COUNT],
        break_effect_bp: 0,
        effect_hit_rate_bp: resolved.effect_hit_rate_bp,
        effect_resistance_bp: resolved.effect_resistance_bp,
        energy_regeneration_bp: 0,
    };
    Ok((kit, stats))
}

fn resolve_enemy_stats(
    catalog: &EnemyCatalog,
    raw: &RawEnemy,
    level: u16,
) -> Result<OfficialEnemyStats, BattleError> {
    if !(1..=100).contains(&level) {
        return Err(BattleError::InvalidInput(format!(
            "enemy {} level {level} out of range 1..=100",
            raw.id
        )));
    }
    let curves = catalog
        .level_curves
        .get(&raw.combat_stats.hard_level_group)
        .ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} hardLevelGroup {}",
                raw.id, raw.combat_stats.hard_level_group
            ))
        })?;
    let curve = curves
        .get(usize::from(level - 1))
        .filter(|row| row.level == level)
        .ok_or_else(|| {
            BattleError::InvalidInput(format!("enemy {} missing level curve {level}", raw.id))
        })?;
    let cs = &raw.combat_stats;
    let hp_base = cs
        .hp_base
        .ok_or_else(|| BattleError::UnsupportedData(format!("enemy {} missing hpBase", raw.id)))?;
    let attack_base = cs.attack_base.ok_or_else(|| {
        BattleError::UnsupportedData(format!("enemy {} missing attackBase", raw.id))
    })?;
    let defense_base = cs.defense_base.ok_or_else(|| {
        BattleError::UnsupportedData(format!("enemy {} missing defenseBase", raw.id))
    })?;
    let speed_base = cs.speed_base.ok_or_else(|| {
        BattleError::UnsupportedData(format!("enemy {} missing speedBase", raw.id))
    })?;
    let speed_offset = cs.speed_modify_value.ok_or_else(|| {
        BattleError::UnsupportedData(format!("enemy {} ambiguous speedModifyValue", raw.id))
    })?;

    let hp = scaled_u32(
        hp_base * cs.hp_modify_ratio * cs.hp_elite_ratio * curve.hp_ratio,
        "hp",
        &raw.id,
    )?;
    let attack = scaled_u32(
        attack_base * cs.attack_modify_ratio * cs.attack_elite_ratio * curve.attack_ratio,
        "attack",
        &raw.id,
    )?;
    let defense = scaled_u32(
        defense_base * cs.defense_modify_ratio * cs.defense_elite_ratio * curve.defense_ratio,
        "defense",
        &raw.id,
    )?;
    let speed_value = speed_base * cs.speed_modify_ratio * cs.speed_elite_ratio * curve.speed_ratio
        + speed_offset;
    let speed_micros = scaled_u64(speed_value * 1_000_000.0, "speed", &raw.id)?;
    // TurnBasedGameData StanceBase uses 3x internal units (30 = 10 display toughness = 1 Basic).
    let toughness_raw = cs.stance_base * cs.stance_modify_ratio * curve.stance_ratio / 3.0;
    let max_toughness = u16::try_from(scaled_u32(toughness_raw, "toughness", &raw.id)?)
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id)))?;

    let mut weaknesses = [false; Element::COUNT];
    for name in &raw.weaknesses {
        let element = Element::from_id(name).ok_or_else(|| {
            BattleError::InvalidInput(format!("enemy {} unknown weakness {name}", raw.id))
        })?;
        weaknesses[element.index()] = true;
    }
    let mut resist_bp = [0_i16; Element::COUNT];
    for (name, ratio) in &cs.damage_type_resistance {
        let element = Element::from_id(name).ok_or_else(|| {
            BattleError::InvalidInput(format!("enemy {} unknown resistance {name}", raw.id))
        })?;
        resist_bp[element.index()] = signed_ratio_to_bp(*ratio, "resistance", &raw.id)?;
    }
    let effect_hit_rate_bp = ratio_to_bp(curve.status_probability, "effectHitRate", &raw.id)?;
    let effect_resistance_bp = ratio_to_bp(
        cs.status_resistance_base + curve.status_resistance,
        "effectResistance",
        &raw.id,
    )?;
    let initial_delay_ratio_bp = ratio_to_bp(cs.initial_delay_ratio, "initialDelayRatio", &raw.id)?;

    Ok(OfficialEnemyStats {
        level,
        hp,
        attack,
        defense,
        speed_micros,
        max_toughness,
        weaknesses,
        resist_bp,
        effect_hit_rate_bp,
        effect_resistance_bp,
        initial_delay_ratio_bp,
    })
}

fn build_verified_kit(
    raw: &RawEnemy,
    stats: OfficialEnemyStats,
) -> Result<OfficialEnemyKit, BattleError> {
    let mut debuff_resist_bp = Vec::with_capacity(raw.combat_stats.debuff_resist.len());
    for entry in &raw.combat_stats.debuff_resist {
        debuff_resist_bp.push((
            entry.key.clone(),
            ratio_to_bp(entry.value, "debuffResist", &raw.id)?,
        ));
    }
    let prefers_team_target_lock = matches!(
        raw.id.as_str(),
        "8011010" | "8011020" | "8012010" | "8012020" | "8012030"
    );
    let rank_tier = rank_tier_for(&raw.rank);
    let initial_delay_ratio_bp = if raw.id == "3012010" {
        0 // Monster_W3_TV_01_PassiveSkill: SetActionDelay(Caster, 0) at battle start
    } else {
        stats.initial_delay_ratio_bp
    };
    if let Some(elite) = build_verified_elite_kit(raw)? {
        return Ok(OfficialEnemyKit {
            enemy_id: raw.id.clone(),
            rank_tier,
            max_toughness: stats.max_toughness,
            weakness: stats.weaknesses,
            initial_delay_ratio_bp,
            actions_per_turn: elite.actions_per_turn,
            starts_dormant: false,
            prefers_team_target_lock,
            summon_specs: elite.summon_specs,
            passive: elite.passive,
            debuff_resist_bp,
            selector: elite.selector,
            skills: elite.skills,
        });
    }

    let mut skills = Vec::with_capacity(raw.skills.len());
    for skill in &raw.skills {
        let action = resolve_verified_skill(&raw.id, skill)?;
        skills.push(EnemySkillPlan {
            id: skill.id.clone(),
            action,
        });
    }
    let mut sequence = Vec::with_capacity(raw.skill_sequence.len());
    for skill_id in &raw.skill_sequence {
        let position = skills
            .iter()
            .position(|skill| &skill.id == skill_id)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} sequence references unknown skill {skill_id}",
                    raw.id
                ))
            })?;
        sequence.push(position);
    }
    if sequence.is_empty() {
        return Err(BattleError::UnsupportedData(format!(
            "enemy {} has empty skill sequence",
            raw.id
        )));
    }
    Ok(OfficialEnemyKit {
        enemy_id: raw.id.clone(),
        rank_tier,
        max_toughness: stats.max_toughness,
        weakness: stats.weaknesses,
        initial_delay_ratio_bp: stats.initial_delay_ratio_bp,
        actions_per_turn: 1,
        starts_dormant: false,
        prefers_team_target_lock,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        debuff_resist_bp,
        selector: EnemyActionSelector::Sequence(sequence),
        skills,
    })
}

struct EliteKitSpec {
    selector: EnemyActionSelector,
    actions_per_turn: u8,
    summon_specs: Vec<String>,
    passive: EnemyPassiveKind,
    skills: Vec<EnemySkillPlan>,
}

#[expect(clippy::too_many_lines)]
fn build_verified_elite_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    let find_skill = |skill_id: &str| -> Result<&RawSkill, BattleError> {
        raw.skills
            .iter()
            .find(|skill| skill.id == skill_id)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!("enemy {} missing skill {skill_id}", raw.id))
            })
    };
    let param_bp = |skill: &RawSkill, idx: usize| -> Result<u32, BattleError> {
        let value = skill.params.get(idx).copied().ok_or_else(|| {
            BattleError::InvalidInput(format!(
                "enemy {} skill {} missing param[{idx}]",
                raw.id, skill.id
            ))
        })?;
        ratio_to_bp(value, "skillParam", &raw.id)
    };
    let param_u32 = |skill: &RawSkill, idx: usize| -> Result<u32, BattleError> {
        let value = skill.params.get(idx).copied().ok_or_else(|| {
            BattleError::InvalidInput(format!(
                "enemy {} skill {} missing param[{idx}]",
                raw.id, skill.id
            ))
        })?;
        scaled_u32(value, "skillParam", &raw.id)
    };
    let param_u16_bp = |skill: &RawSkill, idx: usize| -> Result<u16, BattleError> {
        u16::try_from(param_bp(skill, idx)?).map_err(|_| {
            BattleError::InvalidInput(format!(
                "enemy {} skill {} param[{idx}] overflow",
                raw.id, skill.id
            ))
        })
    };
    let param_turns = |skill: &RawSkill, idx: usize| -> Result<u32, BattleError> {
        let value = skill.params.get(idx).copied().ok_or_else(|| {
            BattleError::InvalidInput(format!(
                "enemy {} skill {} missing param[{idx}]",
                raw.id, skill.id
            ))
        })?;
        scaled_u32(value, "turns", &raw.id)
    };
    let sp_milli = |skill: &RawSkill| -> Result<u32, BattleError> {
        let base = skill.sp_hit_base.ok_or_else(|| {
            BattleError::InvalidInput(format!(
                "enemy {} skill {} missing spHitBase",
                raw.id, skill.id
            ))
        })?;
        scaled_u32(base * 1_000.0, "spHitBase", &raw.id)
    };

    match raw.id.as_str() {
        // 8003010 外宇宙之冰: 2 actions/turn, Freezing Point stance, AoE Freeze, bonus DMG vs Frozen
        "8003010" => {
            let s1 = find_skill("800301001")?;
            let s2 = find_skill("800301002")?;
            let s3 = find_skill("800301003")?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttackPreferFrozen {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s1, 0)?,
                        frozen_bonus_bp: param_bp(s1, 4)?,
                        sp_hit_milli: sp_milli(s1)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::EnterEnhancedState {
                        target_phase: 2,
                        next_flag: 3,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        on_hit: Some(EnemyOnHit::Freeze {
                            base_chance_bp: param_bp(s3, 2)?,
                            damage_multiplier_bp: param_u16_bp(s3, 3)?,
                            turns: param_turns(s3, 4)?,
                        }),
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::IceOutOfSpace),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 8003020 外宇宙之炎: 2 actions/turn, Deep Burn stance, 5-hit Fire bounce + Burn, +30% ATK buff
        "8003020" => {
            let s1 = find_skill("800302001")?;
            let s3 = find_skill("800302002")?;
            let s5 = find_skill("800302003")?;
            let s7 = find_skill("800302004")?;
            let total_hits = scaled_u32(
                s5.params.get(4).copied().unwrap_or(5.0),
                "bounceHits",
                &raw.id,
            )?;
            let bounce_count = u8::try_from(total_hits.saturating_sub(1)).map_err(|_| {
                BattleError::InvalidInput(format!("enemy {} invalid bounce count", raw.id))
            })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: Some(EnemyOnHit::Dot {
                            element: Element::Fire,
                            scale: EnemyDotScale::Attack(param_u16_bp(s1, 3)?),
                            base_chance_bp: param_bp(s1, 1)?,
                            turns: param_turns(s1, 2)?,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::EnterEnhancedState {
                        target_phase: 2,
                        next_flag: 1,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::BounceAttack {
                        element: Element::Fire,
                        primary_multiplier_bp: param_bp(s5, 0)?,
                        primary_sp_hit_milli: sp_milli(s5)?,
                        bounce_count,
                        bounce_multiplier_bp: param_bp(s5, 0)?,
                        bounce_sp_hit_milli: sp_milli(s5)?,
                        on_hit: Some(EnemyOnHit::Dot {
                            element: Element::Fire,
                            scale: EnemyDotScale::Attack(param_u16_bp(s5, 3)?),
                            base_chance_bp: param_bp(s5, 1)?,
                            turns: param_turns(s5, 2)?,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::SelfAttackBuff {
                        attack_bonus_bp: param_bp(s7, 0)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::BlazeOutOfSpace),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 8013010 虚卒•践踏者: 2 actions/turn, Target Lock -> 600% Quantum + Entanglement, Blast
        "8013010" => {
            let s1 = find_skill("801301001")?;
            let s2 = find_skill("801301002")?;
            let s3 = find_skill("801301003")?;
            let s4 = find_skill("801301004")?;
            let s5 = find_skill("801301005")?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Quantum,
                        main_multiplier_bp: param_bp(s3, 0)?,
                        adjacent_multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        adjacent_sp_hit_milli: sp_milli(s3)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::LockSingleTarget {
                        disable_extra_action: false,
                        gusto_charges: 0,
                        end_turn: false,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::ClearLockAndSingleAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                        on_hit: Some(EnemyOnHit::Entanglement {
                            base_chance_bp: 10_000,
                            delay_bp: param_u16_bp(s5, 1)?,
                            damage_multiplier_bp: param_u16_bp(s5, 2)?,
                        }),
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::VoidrangerTrampler),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 1003010 银鬃尉官: 2 actions/turn, Summon 2 Silvermane Guards (+1 extra action), Counter Stance (650% Physical)
        "1003010" => {
            let s1 = find_skill("100301001")?;
            let s6 = find_skill("100301002")?;
            let s7 = find_skill("100301003")?;
            let s8 = find_skill("100301004")?;
            let counter = EnemyCounterSpec {
                element: Element::Physical,
                multiplier_bp: param_bp(s6, 0)?,
                sp_hit_milli: sp_milli(s6)?,
            };
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::ClearCounterAndSingleAttack {
                        element: counter.element,
                        multiplier_bp: counter.multiplier_bp,
                        sp_hit_milli: counter.sp_hit_milli,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::EnterCounterStance { counter },
                },
                EnemySkillPlan {
                    id: s8.id.clone(),
                    action: EnemySkillAction::SummonAllies {
                        count: 2,
                        grant_extra_action: true,
                        inherit_current_hp: false,
                        delay_ratios_bp: [0, 0],
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::SilvermaneLieutenant),
                actions_per_turn: 2,
                summon_specs: vec!["1002040".into(), "1002040".into()],
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 1013020 自动机兵•齿狼: 2 actions/turn (1 on lock turn), Bleed (5% target Max HP), Shield check on Chainsaw -> immediate Skill11 if unshielded
        "1013020" => {
            let s6 = find_skill("101302001")?; // 砍伐指令 params=[0.5, 0.05, 4, 10], spHit=20 (10 hits * 0.1)
            let s7 = find_skill("101302002")?; // 目标锁定
            let s9 = find_skill("101302003")?; // 解体指令 params=[2.5], spHit=10
            let s11 = find_skill("101302004")?; // 解体拆除 params=[2.5], spHit=10
            let bleed_hp_bp = param_u16_bp(s6, 1)?;
            let bleed_hit_chance_bp = param_bp(s6, 0)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::DirewolfChainsaw {
                        element: Element::Physical,
                        hit_count: 10,
                        per_hit_multiplier_bp: param_bp(s6, 2)? / 10,
                        per_hit_sp_milli: sp_milli(s6)? / 10,
                        on_hit: EnemyOnHit::Dot {
                            element: Element::Physical,
                            scale: EnemyDotScale::TargetMaxHp(bleed_hp_bp),
                            base_chance_bp: bleed_hit_chance_bp,
                            turns: 2,
                        },
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::LockSingleTarget {
                        disable_extra_action: true,
                        gusto_charges: 0,
                        end_turn: false,
                    },
                },
                EnemySkillPlan {
                    id: s9.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s9, 0)?,
                        sp_hit_milli: sp_milli(s9)?,
                        on_hit: Some(EnemyOnHit::Dot {
                            element: Element::Physical,
                            scale: EnemyDotScale::TargetMaxHp(bleed_hp_bp),
                            base_chance_bp: 10_000,
                            turns: 2,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s11.id.clone(),
                    action: EnemySkillAction::SingleAttackMaxHpRatio {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s11, 0)?,
                        sp_hit_milli: sp_milli(s11)?,
                        on_hit: Some(EnemyOnHit::Dot {
                            element: Element::Physical,
                            scale: EnemyDotScale::TargetMaxHp(bleed_hp_bp),
                            base_chance_bp: 10_000,
                            turns: 2,
                        }),
                        restore_extra_action: true,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AutomatonDirewolf),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 1023010 炽燃徘徊者: 1 action/turn, Overheat (+20% ATK, +100 SPD), Burn + Burn detonation AoE, Melt passive (+6% DMG/stack, max 5, 3 turns)
        "1023010" => {
            let s6 = find_skill("102301001")?; // 赤红刀锋 params=[3, 0.5, 3], spHit=10
            let s7 = find_skill("102301002")?; // 燃焰斩击 params=[4, 2.5], spHit=15
            let sp = find_skill("102301003")?; // 熔解 params=[0.06, 3]
            let s1 = find_skill("102301004")?; // 高温运转 params=[0.2, 100]
            let s2 = find_skill("102301005")?; // 飞舞烬火 params=[3, 2], spHit=10
            let speed_delta = s1.params.get(1).copied().ok_or_else(|| {
                BattleError::InvalidInput(format!("enemy {} skill {} missing speed", raw.id, s1.id))
            })?;
            let speed_bonus_micros = scaled_u64(speed_delta * 1_000_000.0, "speedDelta", &raw.id)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                        on_hit: Some(EnemyOnHit::Dot {
                            element: Element::Fire,
                            scale: EnemyDotScale::Attack(param_u16_bp(s6, 1)?),
                            base_chance_bp: 10_000,
                            turns: param_turns(s6, 2)?,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::BlastAttackPreferDot {
                        element: Element::Fire,
                        preferred_dot: Element::Fire,
                        main_multiplier_bp: param_bp(s7, 0)?,
                        adjacent_multiplier_bp: param_bp(s7, 1)?,
                        sp_hit_milli: sp_milli(s7)?,
                        on_hit: None,
                        clear_aux_flag: true,
                    },
                },
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SearingOverheat {
                        attack_bonus_bp: param_bp(s1, 0)?,
                        speed_bonus_micros,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::AllAttackDetonateDot {
                        element: Element::Fire,
                        dot_element: Element::Fire,
                        multiplier_bp: param_bp(s2, 0)?,
                        bonus_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: sp_milli(s2)?,
                        bonus_sp_hit_milli: sp_milli(s2)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::SearingProwler),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::SearingMelt {
                    damage_per_stack_bp: param_bp(sp, 0)?,
                    max_stacks: 5,
                    turns: param_turns(sp, 1)?,
                },
                skills,
            }))
        }
        // 8003050 兴风者: 2 actions/turn (1 on charged burst), Wind Shear (75% ATK, 2t), multi-lock Wind Sheared allies, +8% ATK/hit vs Wind Shear (max 5, 2t)
        "8003050" => {
            let s1 = find_skill("800305001")?; // 巡风光陨 params=[3], spHit=10
            let s3 = find_skill("800305002")?; // 踏风而行 params=[2.2], spHit=10
            let s4 = find_skill("800305003")?; // 拈风张弩
            let s5 = find_skill("800305004")?; // 风落暴矢 params=[4.5], spHit=15
            let sp = find_skill("800305005")?; // 风浪急旋 params=[0.08, 2, 5, 0.75, 2, 5]
            let wind_shear = EnemyOnHit::Dot {
                element: Element::Wind,
                scale: EnemyDotScale::Attack(param_u16_bp(sp, 3)?),
                base_chance_bp: 10_000,
                turns: param_turns(sp, 4)?,
            };
            let max_atk_stacks = u8::try_from(param_turns(sp, 2)?).unwrap_or(5);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: Some(wind_shear),
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Wind,
                        main_multiplier_bp: param_bp(s3, 0)?,
                        adjacent_multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        adjacent_sp_hit_milli: sp_milli(s3)?,
                        on_hit: Some(wind_shear),
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::LockAllWithDot {
                        dot_element: Element::Wind,
                        disable_extra_action: true,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::AttackMultiLocked {
                        element: Element::Wind,
                        dot_element: Element::Wind,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                        restore_extra_action: true,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Stormbringer),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::StormbringerWindBuff {
                    attack_per_stack_bp: param_bp(sp, 0)?,
                    max_stacks: max_atk_stacks,
                    turns: param_turns(sp, 1)?,
                },
                skills,
            }))
        }
        // 2013020 金人勾魂使: 2 actions/turn, Reverberation -> StrongReverberation (70% delay) arms Skyfall (600% vs StrongReverberation, 400% if cleansed)
        "2013020" => {
            let s1 = find_skill("201302001")?; // 剖判 params=[3], spHit=10
            let s2 = find_skill("201302002")?; // 镇魂 params=[3.6, 0.7, 2], spHit=10
            let s3 = find_skill("201302003")?; // 转阴阳 params=[3, 0.35, 2], spHit=10
            let s4 = find_skill("201302004")?; // 天坠 params=[4, 2], spHit=20
            let s6 = find_skill("201302006")?; // 天坠(无震荡) params=[4], spHit=10
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SingleAttackPreferNonStrongReverberation {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: Some(EnemyOnHit::Reverberation {
                            base_chance_bp: param_bp(s2, 1)?,
                            turns: param_turns(s2, 2)?,
                            shake_delay_bp: 7_000,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        on_hit: Some(EnemyOnHit::Reverberation {
                            base_chance_bp: param_bp(s3, 1)?,
                            turns: param_turns(s3, 2)?,
                            shake_delay_bp: 7_000,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::EnvoySkyfall {
                        element: Element::Physical,
                        base_multiplier_bp: param_bp(s4, 0)?,
                        bonus_multiplier_bp: param_bp(s4, 1)?,
                        base_sp_hit_milli: sp_milli(s6)?,
                        bonus_sp_hit_milli: sp_milli(s4)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AurumatonSpectralEnvoy),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::EnvoySoulLock,
                skills,
            }))
        }
        // 2023020 丰饶灵兽•长右: Gusto (3 charges), transfers Target Lock to last ally using Skill, +20% DMG (max 3, 2t) + 475% Quantum slam in same turn
        "2023020" => {
            let s1 = find_skill("202302001")?; // 猱击 params=[4.75], spHit=15
            let s2 = find_skill("202302002")?; // 猱击(终结) params=[4.75], spHit=15
            let s3 = find_skill("202302003")?; // 奋威 params=[0.2, 2, 3]
            let s4 = find_skill("202302004")?; // 怒啸
            let s5 = find_skill("202302005")?; // 恢复
            let max_dmg_stacks = u8::try_from(param_turns(s3, 2)?).unwrap_or(3);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::MaleficApeSlam {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        enter_weak_after: false,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::MaleficApeSlam {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        enter_weak_after: true,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SelfTempDamageBuff {
                        damage_bonus_bp: param_bp(s3, 0)?,
                        max_stacks: max_dmg_stacks,
                        turns: param_turns(s3, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::LockSingleTarget {
                        disable_extra_action: false,
                        gusto_charges: 3,
                        end_turn: true,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::ClearWeakState,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::MaleficApe),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::MaleficApeGustoMonitor,
                skills,
            }))
        }
        // 2012010 入魔机巧•灯昼龙鱼: AoE Fire 150% (SP 5) + random 2(>2 alive)/1(<=2) targets 80% DEF Down 30% 2t;
        // Deathrattle Candle Flame: Fire 40% Caster Max HP + 10 Toughness + 100% DEF Down 30% 2t to all enemy teammates.
        "2012010" => {
            let s1 = find_skill("201201001")?; // 宵明 params=[1.5, 0.8, 0.3, 2], spHit=5
            let sp = find_skill("201201002")?; // 烛花 params=[0.4, 1, 0.3, 2, 30]
            let stance_raw = sp.params.get(4).copied().ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} skill {} missing param[4]",
                    raw.id, sp.id
                ))
            })?;
            let toughness = u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
                .map_err(|_| {
                    BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id))
                })?;
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::AllAttackRandomDebuff {
                    element: Element::Fire,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    debuff: EnemyOnHit::Debuff {
                        kind: EnemyDebuffKind::DefenseDown,
                        base_chance_bp: param_bp(s1, 1)?,
                        magnitude_bp: param_bp(s1, 2)?,
                        turns: param_turns(s1, 3)?,
                    },
                    max_targets_gt2: 2,
                    max_targets_le2: 1,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DeathrattleExplodeAllTeammates {
                    element: Element::Fire,
                    caster_max_hp_ratio_bp: param_bp(sp, 0)?,
                    toughness,
                    def_down_chance_bp: param_bp(sp, 1)?,
                    def_down_bp: param_bp(sp, 2)?,
                    def_down_turns: param_turns(sp, 3)?,
                },
                skills,
            }))
        }
        // 2022040 丰饶灵兽•娄金: Wind Single 250% (SP 10); Deathrattle Howl advances adjacent enemy teammates by 100%.
        "2022040" => {
            let s1 = find_skill("202204001")?; // 角牴 params=[2.5], spHit=10
            let _sp = find_skill("202204002")?; // 嗥吠 params=[]
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Wind,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: None,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DeathrattleAdvanceAdjacent,
                skills,
            }))
        }
        // 2032010 玄爪狼卒: Physical Blast 180%/180% (SP 10); Moon Rage (+30% SPD after 6 enemy attacks, 70 SPD countdown)
        // empowers Blast with 100% Bleed (30% Target Max HP capped at 500% ATK, 2t). Break dispels Moon Rage.
        "2032010" => {
            let s1 = find_skill("203201001")?; // 厮杀 params=[1.8], spHit=10
            let s2 = find_skill("203201002")?; // 狼吞 params=[0.3, 1, 2, 6, 0.3, 3]
            let threshold = u8::try_from(param_turns(s2, 3)?).unwrap_or(6);
            let mult = param_bp(s1, 0)?;
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::BlastAttackMoonRageDot {
                    element: Element::Physical,
                    main_multiplier_bp: mult,
                    adjacent_multiplier_bp: mult,
                    sp_hit_milli: sp_milli(s1)?,
                    moon_rage_on_hit: EnemyOnHit::Dot {
                        element: Element::Physical,
                        scale: EnemyDotScale::TargetMaxHpCapped {
                            hp_bp: param_u16_bp(s2, 4)?,
                            attack_cap_bp: 50_000,
                        },
                        base_chance_bp: param_bp(s2, 1)?,
                        turns: param_turns(s2, 2)?,
                    },
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::MoonRage {
                    threshold,
                    speed_bonus_bp: param_bp(s2, 0)?,
                    after_attack_heal_max_hp_bp: 0,
                },
                skills,
            }))
        }
        // 2032020 蚀月狼卒: Physical Single 280% (SP 10); Moon Rage (+30% SPD after 6 enemy attacks, 70 SPD countdown)
        // heals self for 40% Max HP after attacking. Break dispels Moon Rage.
        "2032020" => {
            let s1 = find_skill("203202001")?; // 啃噬 params=[2.8], spHit=10
            let s2 = find_skill("203202002")?; // 狼吞 params=[0.3, 0.4, 6, 3]
            let threshold = u8::try_from(param_turns(s2, 2)?).unwrap_or(6);
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Physical,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: None,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::MoonRage {
                    threshold,
                    speed_bonus_bp: param_bp(s2, 0)?,
                    after_attack_heal_max_hp_bp: param_bp(s2, 1)?,
                },
                skills,
            }))
        }
        // 3002030 惊梦剧团的气泡锂犬: Physical Single (250% + 30% * SoulGlad stacks, SP 10);
        // Passive gains 1 stack (max 4) when attacked or taking DoT;
        // Deathrattle Splash of Sweetness hits adjacent enemy teammates for 1% Caster Max HP + 10 Toughness,
        // +30% SPD (2t), and `stacks` stacks of Bleed (2.5% Target Max HP/stack, capped at 100x Caster Max HP, 2t).
        "3002030" => {
            let s1 = find_skill("300203001")?; // 邀饮 params=[2.5, 0.3], spHit=10
            let s2 = find_skill("300203002")?; // 泼洒甜蜜 params=[2, 0.3, 2, 0.025, 100, 0.01]
            let sp = find_skill("300203003")?; // 酣畅 params=[4]
            let max_stacks = u8::try_from(param_turns(sp, 0)?).unwrap_or(4);
            let bleed_cap_mult = u16::try_from(param_turns(s2, 4)?).unwrap_or(100);
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttackScaledByAuxStacks {
                    element: Element::Physical,
                    base_multiplier_bp: param_bp(s1, 0)?,
                    per_stack_multiplier_bp: param_bp(s1, 1)?,
                    sp_hit_milli: sp_milli(s1)?,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::SoulGladRevelry {
                    max_stacks,
                    explode_caster_max_hp_ratio_bp: param_bp(s2, 5)?,
                    explode_toughness: 10, // StanceValue 30 / 3
                    speed_up_bp: param_bp(s2, 1)?,
                    speed_up_turns: param_turns(s2, 0)?,
                    bleed_target_max_hp_bp: param_u16_bp(s2, 3)?,
                    bleed_caster_hp_cap_multiplier: bleed_cap_mult,
                    bleed_turns: param_turns(s2, 2)?,
                },
                skills,
            }))
        }
        // 3012020 忆域迷因「我心支离破碎」: Physical Single 300% (SP 10);
        // Passive Safeguard: -60% DMG taken while unbroken; on Break: extra +75% action delay & +50% Vulnerability until recovery.
        "3012020" => {
            let s1 = find_skill("301202001")?; // 排异 params=[3], spHit=10
            let sp = find_skill("301202002")?; // 刚愎盾甲 params=[0.6, 0.75, 0.5]
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Physical,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: None,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::Safeguard {
                    damage_reduction_bp: param_bp(sp, 0)?,
                    extra_break_delay_bp: param_u16_bp(sp, 1)?,
                    broken_vulnerability_bp: param_bp(sp, 2)?,
                },
                skills,
            }))
        }
        // 2002010 云骑巡防士卒: Wind Single 250% (SP 15) + 100% Vulnerability 25% (2t);
        // PassiveSkill01 is standard Monster_Common_PassiveSkill_StanceBreak_Action.
        "2002010" => {
            let s1 = find_skill("200201001")?; // 云刃 params=[2.5, 1, 2, 0.25], spHit=15
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Wind,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: Some(EnemyOnHit::Debuff {
                        kind: EnemyDebuffKind::Vulnerability,
                        base_chance_bp: param_bp(s1, 1)?,
                        magnitude_bp: param_bp(s1, 3)?,
                        turns: param_turns(s1, 2)?,
                    }),
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 8003040 蚕食者之影: 1 action/turn, Veil (-10% direct/FUA dmg taken, 20% Imprisonment w/ 50% delay on hit),
        // 9-layer Gauge Recollection charge (loses 1 layer per hit taken) -> Liberation fires remaining layers as bounce hits
        "8003040" => {
            let s2 = find_skill("800304002")?; // 流年金刺 params=[3], spHit=10
            let s3 = find_skill("800304003")?; // 流年谴罚 params=[5], spHit=15 (2 hits * 0.5)
            let s5 = find_skill("800304004")?; // 黄金年代的绸缪 (charge 9 layers)
            let s4 = find_skill("800304005")?; // 黄金年代的解放 params=[2.25], spHit=5
            let sp = find_skill("800304006")?; // 流年盾纱 params=[0.1, 0.2, 0.5]
            let imprisonment = EnemyOnHit::Imprisonment {
                base_chance_bp: param_bp(sp, 1)?,
                delay_bp: param_u16_bp(sp, 2)?,
                slow_bp: 1_000,
            };
            let skills = vec![
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: Some(imprisonment),
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::RepeatedSingleAttack {
                        element: Element::Imaginary,
                        hit_count: 2,
                        per_hit_multiplier_bp: param_bp(s3, 0)? / 2,
                        per_hit_sp_milli: sp_milli(s3)? / 2,
                        on_hit: Some(imprisonment),
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::ChargeRecollection { layers: 9 },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::LiberationOfTheGoldenAge {
                        element: Element::Imaginary,
                        per_hit_multiplier_bp: param_bp(s4, 0)?,
                        per_hit_sp_milli: sp_milli(s4)?,
                        on_hit: Some(imprisonment),
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::DecayingShadow),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DecayingShadowVeil {
                    direct_damage_reduction_bp: param_bp(sp, 0)?,
                },
                skills,
            }))
        }
        // 8003030 守护者之影: 2 actions/turn, Tranquility/Disarm/Silence Edicts with immediate 350% Thunder punishment counter,
        // Single/Blast/8-hit Shock Bounce Thunder attacks, HP<=35% upgraded rotation
        "8003030" => {
            let s1 = find_skill("800303001")?; // 追忆闪电 params=[3], spHit=10
            let s2 = find_skill("800303002")?; // 谴罚闪电 params=[2, 1.5], spHit=15 (adj spRatio=0.5)
            let s3 = find_skill("800303003")?; // 宁静禁令 (BanAttackCaster)
            let s4 = find_skill("800303004")?; // 缴械禁令 (BanBasic)
            let s5 = find_skill("800303005")?; // 缄默禁令 (BanSkill)
            let s6 = find_skill("800303006")?; // 谴罚雷暴 params=[1, 8, 0.5, 0.5, 2], spHit=5
            let s7 = find_skill("800303007")?; // 不可违逆之责罚 params=[3.5], spHit=10
            let total_hits = param_turns(s6, 1)?;
            let bounce_count = u8::try_from(total_hits.saturating_sub(1)).map_err(|_| {
                BattleError::InvalidInput(format!("enemy {} invalid bounce count", raw.id))
            })?;
            let counter = EnemyCounterSpec {
                element: Element::Thunder,
                multiplier_bp: param_bp(s7, 0)?,
                sp_hit_milli: sp_milli(s7)?,
            };
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Thunder,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: sp_milli(s2)?,
                        adjacent_sp_hit_milli: sp_milli(s2)? / 2,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::ApplyEdict {
                        rule: EdictRule::AttackCaster,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::ApplyEdict {
                        rule: EdictRule::Basic,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::ApplyEdict {
                        rule: EdictRule::Skill,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::BounceAttack {
                        element: Element::Thunder,
                        primary_multiplier_bp: param_bp(s6, 0)?,
                        primary_sp_hit_milli: sp_milli(s6)?,
                        bounce_count,
                        bounce_multiplier_bp: param_bp(s6, 0)?,
                        bounce_sp_hit_milli: sp_milli(s6)?,
                        on_hit: Some(EnemyOnHit::Dot {
                            element: Element::Thunder,
                            scale: EnemyDotScale::Attack(param_u16_bp(s6, 3)?),
                            base_chance_bp: param_bp(s6, 2)?,
                            turns: param_turns(s6, 4)?,
                        }),
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::GuardianShadow),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::GuardianShadowEdicts {
                    counter,
                    hp_threshold_bp: 3_500,
                },
                skills,
            }))
        }
        // 2023030 承露天人: 2 actions/turn, Wind Bounce(5 hits)/Blast/Single + Wind Shear (70% ATK, 3t),
        // Charge -> AoE Prana Siphon (-30% Max HP cap, 2t, dispellable)
        "2023030" => {
            let s1 = find_skill("202303001")?; // 若木化生仪祷 params=[1, 1, 3, 0.7], spHit=5 (5 hits)
            let s2 = find_skill("202303002")?; // 导引巽风 params=[2, 1, 3, 0.7], spHit=10 (adj spRatio=0.5)
            let s3 = find_skill("202303003")?; // 若木棘 params=[3, 1, 3, 0.7], spHit=15
            let s4 = find_skill("202303004")?; // 玄气咒厌法 (charge)
            let s5 = find_skill("202303005")?; // 玄气噬身 params=[0.3, 2, 1]
            let wind_shear = |skill: &RawSkill| -> Result<EnemyOnHit, BattleError> {
                Ok(EnemyOnHit::Dot {
                    element: Element::Wind,
                    scale: EnemyDotScale::Attack(param_u16_bp(skill, 3)?),
                    base_chance_bp: param_bp(skill, 1)?,
                    turns: param_turns(skill, 2)?,
                })
            };
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::BounceAttack {
                        element: Element::Wind,
                        primary_multiplier_bp: param_bp(s1, 0)?,
                        primary_sp_hit_milli: sp_milli(s1)?,
                        bounce_count: 4,
                        bounce_multiplier_bp: param_bp(s1, 0)?,
                        bounce_sp_hit_milli: sp_milli(s1)?,
                        on_hit: Some(wind_shear(s1)?),
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Wind,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        adjacent_sp_hit_milli: sp_milli(s2)? / 2,
                        on_hit: Some(wind_shear(s2)?),
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        on_hit: Some(wind_shear(s3)?),
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::ChargeSkill,
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::InflictPranaSiphon {
                        base_chance_bp: param_bp(s5, 2)?,
                        max_hp_reduction_bp: param_bp(s5, 0)?,
                        turns: param_turns(s5, 1)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::TheAscended),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 2033010 咆哮灵柩: 2 actions/turn normal (Single 320% / Blast 260%+180%), Bloodlust (6-2=4 attacks) enters
        // Moon Rage (+30% SPD, 1 action/turn, 90-SPD countdown, AoE 120% + Terrified->Fear, Blast 320%/180% + 180% vs Fear/Terrified);
        // Break immediately exits Moon Rage
        "2033010" => {
            let s1 = find_skill("203301001")?; // 仿生利爪 params=[3.2], spHit=10
            let s2 = find_skill("203301002")?; // 电震咆哮 params=[2.6, 1.8], spHit=10
            let sr = find_skill("203301003")?; // 拟态月狂 params=[0.3, 4]
            let s4 = find_skill("203301004")?; // 合成狼毒 params=[1, 0, 0, 1.2], spHit=20
            let s5 = find_skill("203301005")?; // 杀戮算法 params=[3.2, 1.8, 1.8], spHit=15
            let sp = find_skill("203301006")?; // 步离本能 params=[6, 2]
            let base_threshold = param_turns(sp, 0)?;
            let reduction = param_turns(sp, 1)?;
            let threshold =
                u8::try_from(base_threshold.saturating_sub(reduction).max(1)).map_err(|_| {
                    BattleError::InvalidInput(format!("enemy {} invalid bloodlust", raw.id))
                })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Physical,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: sp_milli(s2)?,
                        adjacent_sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s4, 3)?,
                        sp_hit_milli: sp_milli(s4)?,
                        on_hit: Some(EnemyOnHit::Terrified {
                            base_chance_bp: param_bp(s4, 0)?,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::BlastAttackBonusVsFear {
                        element: Element::Physical,
                        main_multiplier_bp: param_bp(s5, 0)?,
                        adjacent_multiplier_bp: param_bp(s5, 1)?,
                        fear_bonus_multiplier_bp: param_bp(s5, 2)?,
                        main_sp_hit_milli: sp_milli(s5)?,
                        adjacent_sp_hit_milli: sp_milli(s5)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::HowlingCasket),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::HowlingCasketBloodlust {
                    threshold,
                    moon_rage_speed_bp: param_bp(sr, 0)?,
                },
                skills,
            }))
        }
        // 3003010 惊梦剧团的十七分熟: 2 actions/turn (1 in Fury), Stove Heating (6 hits/DoTs -> Ignite; +6 hits/DoTs -> Kitchen Mishap 30% self / 5% teammate MaxHP + permanent -50% DEF; else 620% Fire AoE), 50% Slow 20% 2t on attacks
        "3003010" => {
            let s1 = find_skill("300301001")?; // 大力颠勺 params=[3.2], spHit=10
            let s2 = find_skill("300301002")?; // 旋风翻锅 params=[2.8, 2.2], spHit=10
            let s6 = find_skill("300301003")?; // 点燃炉灶 params=[1]
            let s4 = find_skill("300301004")?; // 烈焰爆炒 params=[6.2], spHit=20
            let s5 = find_skill("300301005")?; // 厨房事故 params=[6, 0.3, 0.05, 0.5]
            let s3 = find_skill("300301006")?; // 火炼佳肴 params=[6]
            let sp = find_skill("300301007")?; // 猛火炉灶 params=[0, 0.5, 0.2, 2]
            let slow_on_hit = EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::Slow,
                base_chance_bp: param_bp(sp, 1)?,
                magnitude_bp: param_bp(sp, 2)?,
                turns: param_turns(sp, 3)?,
            };
            let heat_threshold = u8::try_from(param_turns(s3, 0)?).unwrap_or(6);
            let overload_threshold = u8::try_from(param_turns(s5, 0)?).unwrap_or(6);
            let self_damage_max_hp_bp = param_bp(s5, 1)?;
            let teammate_damage_max_hp_bp = param_bp(s5, 2)?;
            let self_defense_down_bp = param_bp(s5, 3)?;
            let charge_delay_bp = param_u16_bp(s6, 0)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: Some(slow_on_hit),
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Fire,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: sp_milli(s2)?,
                        adjacent_sp_hit_milli: sp_milli(s2)?,
                        on_hit: Some(slow_on_hit),
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::StoveIgnite,
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::AllAttackExitEnhanced {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                        on_hit: Some(slow_on_hit),
                        restore_extra_action: true,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::KitchenMishap {
                        self_damage_max_hp_bp,
                        teammate_damage_max_hp_bp,
                        self_defense_down_bp,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::BeyondOvercooked),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::StoveHeating {
                    heat_threshold,
                    overload_threshold,
                    self_damage_max_hp_bp,
                    teammate_damage_max_hp_bp,
                    self_defense_down_bp,
                    charge_delay_bp,
                },
                skills,
            }))
        }
        // 3003030 「身陷樊笼的往昔」: 2 actions/turn, Single 360%, Blast 300%/300%, Charge locks 1 random ally (+any unmarked attacker up to 4) -> 1500% split Physical AoE; break interrupts + 50% extra delay
        "3003030" => {
            let s1 = find_skill("300303001")?; // 鞭伤除净恶 params=[3.6, 0], spHit=10
            let s3 = find_skill("300303002")?; // 责打入人心 params=[3, 0], spHit=10
            let s4 = find_skill("300303003")?; // 使者带锁链 params=[]
            let s5 = find_skill("300303004")?; // 笼中传福音 params=[15], spHit=15
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Physical,
                        main_multiplier_bp: param_bp(s3, 0)?,
                        adjacent_multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        adjacent_sp_hit_milli: sp_milli(s3)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::LockRandomTargetForSplit,
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::SplitDamageMultiLocked {
                        element: Element::Physical,
                        total_multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::PastConfinedAndCaged),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::ChainLockCounter {
                    max_targets: 4,
                    break_delay_bp: 5_000,
                },
                skills,
            }))
        }
        // 3003050 「醉于盛会的此刻」: 2 actions/turn, applies Wind Shear (荒宴醉) & Shock (欢宴罪) (120% ATK, 2t, max 3 stacks), charges then detonates all ally DoTs at 125% and clears them
        "3003050" => {
            let s1 = find_skill("300305001")?; // 为你倾流宝血 params=[1, 2, 1.2, 3, 3]
            let s2 = find_skill("300305002")?; // 为你摆设筵席 params=[1, 2, 1.2]
            let s4 = find_skill("300305004")?; // 使你福杯满溢 params=[1, 2, 1.2]
            let s5 = find_skill("300305005")?; // 为你洗去一切罪 params=[1.25]
            let wind_max_stacks = u8::try_from(param_turns(s1, 3)?).unwrap_or(3);
            let shock_max_stacks = u8::try_from(param_turns(s1, 4)?).unwrap_or(3);
            let make_dots =
                |skill: &RawSkill| -> Result<(EnemyDotSpec, EnemyDotSpec), BattleError> {
                    let chance = param_bp(skill, 0)?;
                    let turns = param_turns(skill, 1)?;
                    let dmg = param_u16_bp(skill, 2)?;
                    Ok((
                        EnemyDotSpec {
                            element: Element::Wind,
                            scale: EnemyDotScale::Attack(dmg),
                            base_chance_bp: chance,
                            turns,
                            max_stacks: wind_max_stacks,
                        },
                        EnemyDotSpec {
                            element: Element::Thunder,
                            scale: EnemyDotScale::Attack(dmg),
                            base_chance_bp: chance,
                            turns,
                            max_stacks: shock_max_stacks,
                        },
                    ))
                };
            let (s1_wind, s1_shock) = make_dots(s1)?;
            let (s2_wind, s2_shock) = make_dots(s2)?;
            let (s4_wind, s4_shock) = make_dots(s4)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::InflictRandomDot {
                        single_target: true,
                        dot_a: s1_wind,
                        dot_b: s1_shock,
                        apply_both: false,
                        enter_dot_charge: false,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::InflictRandomDot {
                        single_target: false,
                        dot_a: s2_wind,
                        dot_b: s2_shock,
                        apply_both: false,
                        enter_dot_charge: false,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::InflictRandomDot {
                        single_target: false,
                        dot_a: s4_wind,
                        dot_b: s4_shock,
                        apply_both: true,
                        enter_dot_charge: true,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::DetonateAndClearAllAllyDots {
                        ratio_bp: param_u16_bp(s5, 0)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::PresentInebriatedInRevelry),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DotChargeMonitor,
                skills,
            }))
        }
        // 3013010 忆域迷因「狂怒褪去之壳」: 2 actions/turn, Safeguard (-60% DMG unbroken, +75% break delay, +50% vuln broken), builds 无明火 stacks (max 5) -> 3+stacks Quantum bounce
        "3013010" => {
            let s1 = find_skill("301301001")?; // 怀恨礼 params=[3], spHit=10
            let s4 = find_skill("301301002")?; // 怒叱如雷轰鸣 params=[]
            let s6 = find_skill("301301003")?; // 宿怨如浪翻涌 params=[1.8], spHit=10
            let s7 = find_skill("301301004")?; // 痛恶如刺剔骨 params=[2, 3], spHit=5
            let sp = find_skill("301301005")?; // 癔症身壳 params=[0.6, 0.75, 0.5]
            let base_hits = u8::try_from(param_turns(s7, 1)?).unwrap_or(3);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttackGainStack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        stack_gain: 1,
                        max_stacks: 5,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::AllAttackGainStack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                        stack_gain: 1,
                        max_stacks: 5,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SelfGainStack {
                        stack_gain: 3,
                        max_stacks: 5,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::StackScaledBounceAttack {
                        element: Element::Quantum,
                        base_hits,
                        multiplier_bp: param_bp(s7, 0)?,
                        sp_hit_milli: sp_milli(s7)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::ShellOfFadedRage),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::Safeguard {
                    damage_reduction_bp: param_bp(sp, 0)?,
                    extra_break_delay_bp: param_u16_bp(sp, 1)?,
                    broken_vulnerability_bp: param_bp(sp, 2)?,
                },
                skills,
            }))
        }
        // 1002020 流浪者: Skill01 Physical Single 250% (SP 10); Skill02 (CD 2, InitialCD 1) gives non-1002020 unbuffed teammate +30% ATK (2t, dispellable) + 100% Action Advance
        "1002020" => {
            let s1 = find_skill("100202001")?; // 铲击 params=[2.5], spHit=10
            let s2 = find_skill("100202002")?; // 鼓舞 params=[0.3, 0, 2]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::InspireTeammate {
                        attack_bonus_bp: param_bp(s2, 0)?,
                        turns: param_turns(s2, 2)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Vagrant),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 1002030 银鬃炮手: OnEnterBattle & Skill02 (InitialCD 2, CD 2) links an unsupported teammate (prefer non-1002030);
        // Skill01 Physical Blast 130%/100% (SP 10); SkillP01 Follow-up Physical Blast 220%/150% (SP 12) when supported teammate attacks (cleared on break/death)
        "1002030" => {
            let s1 = find_skill("100203001")?; // 炮击 params=[1.3, 1], spHit=10
            let s2 = find_skill("100203002")?; // 掩护支援 params=[]
            let sp = find_skill("100203003")?; // 掩护支援(天赋) params=[2.2, 1.5], spHit=12
            let s1_sp = sp_milli(s1)?;
            let sp_sp = sp_milli(sp)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Physical,
                        main_multiplier_bp: param_bp(s1, 0)?,
                        adjacent_multiplier_bp: param_bp(s1, 1)?,
                        sp_hit_milli: s1_sp,
                        adjacent_sp_hit_milli: s1_sp,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::LinkSupportingFire,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::SilvermaneCannoneer),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::SupportingFire {
                    element: Element::Physical,
                    main_multiplier_bp: param_bp(sp, 0)?,
                    adjacent_multiplier_bp: param_bp(sp, 1)?,
                    sp_hit_milli: sp_sp,
                    adjacent_sp_hit_milli: sp_sp,
                },
                skills,
            }))
        }
        // 1012020 自动机兵•蜘蛛: Sequence Skill01 (Physical Single 200%, SP 15) -> Skill02 (Charge) -> Skill03 (Fire Blast 500%/500%, SP 15 + self-KO without deathrattle);
        // Deathrattle 毁灭连锁: Fire 120% Caster Max HP + 20 Fire Toughness (60 stance / 3) to adjacent enemies
        "1012020" => {
            let s1 = find_skill("101202001")?; // 冲撞 params=[2], spHit=15
            let s2 = find_skill("101202002")?; // 定时模块 params=[]
            let s3 = find_skill("101202003")?; // 自爆模块 params=[5], spHit=15
            let sp = find_skill("101202004")?; // 毁灭连锁 params=[1.2, 60]
            let stance_raw = sp.params.get(1).copied().ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} skill {} missing param[1]",
                    raw.id, sp.id
                ))
            })?;
            let toughness = u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
                .map_err(|_| {
                    BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id))
                })?;
            let s3_mult = param_bp(s3, 0)?;
            let s3_sp = sp_milli(s3)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::ChargeSkill,
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SelfDestructBlast {
                        element: Element::Fire,
                        main_multiplier_bp: s3_mult,
                        adjacent_multiplier_bp: s3_mult,
                        sp_hit_milli: s3_sp,
                        adjacent_sp_hit_milli: s3_sp,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0, 1, 2]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DeathrattleExplodeAdjacent {
                    element: Element::Fire,
                    caster_max_hp_ratio_bp: param_bp(sp, 0)?,
                    toughness,
                },
                skills,
            }))
        }
        // 8001030 无想面具: Alternates Skill02 (聚焦充能: AllTeamMember +30% ATK 2t, dispellable; falls back to Skill01 if alone) and Skill01 (Imaginary Single 250%, SP 10);
        // Deathrattle 能量涌泄: grants 15 Energy to all living party units
        "8001030" => {
            let s1 = find_skill("800103001")?; // 虹彩光束 params=[2.5], spHit=10
            let s2 = find_skill("800103002")?; // 聚焦充能 params=[0.3, 2]
            let sp = find_skill("800103003")?; // 能量涌泄 params=[15]
            let energy_raw = sp.params.first().copied().ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} skill {} missing param[0]",
                    raw.id, sp.id
                ))
            })?;
            let energy_milli = scaled_u32(energy_raw * 1_000.0, "energy", &raw.id)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BuffAllEnemiesAttack {
                        attack_bonus_bp: param_bp(s2, 0)?,
                        turns: param_turns(s2, 1)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::MaskOfNoThought),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DeathrattleGrantPartyEnergy { energy_milli },
                skills,
            }))
        }
        // 2022010 魔阴身士卒: Skill01/02 Wind 3-hit Single (25%/25%/50% of 200%, SP 3.75/3.75/7.5) + single roll 100% 2 stacks Wind Shear (50% ATK, 3t);
        // Passive 复起: starts with dispellable Rebirth buff; on lethal hit revives once at 50% Max HP, clears debuffs, resets toughness, gains dispellable +50% SPD
        "2022010" => {
            let s1 = find_skill("202201001")?; // 梢杀 params=[2, 2, 3, 0.5, 1], spHit=15
            let s2 = find_skill("202201003")?; // 梢杀 params=[2, 2, 3, 0.5, 1], spHit=15
            let sp = find_skill("202201002")?; // 复起 params=[0.5, 0, 0.5]
            let make_slash = |skill: &RawSkill| -> Result<EnemySkillPlan, BattleError> {
                let total_mult = param_bp(skill, 0)?;
                let total_sp = sp_milli(skill)?;
                let stacks = u8::try_from(param_turns(skill, 1)?).unwrap_or(2);
                let dot = EnemyDotSpec {
                    element: Element::Wind,
                    scale: EnemyDotScale::Attack(param_u16_bp(skill, 3)?),
                    base_chance_bp: param_bp(skill, 4)?,
                    turns: param_turns(skill, 2)?,
                    max_stacks: 5,
                };
                Ok(EnemySkillPlan {
                    id: skill.id.clone(),
                    action: EnemySkillAction::SplitSingleAttackPostDot {
                        element: Element::Wind,
                        hit_multipliers_bp: [total_mult / 4, total_mult / 4, total_mult / 2],
                        hit_sp_milli: [total_sp / 4, total_sp / 4, total_sp / 2],
                        hit_count: 3,
                        post_dot: Some((dot, stacks)),
                    },
                })
            };
            let skills = vec![make_slash(s1)?, make_slash(s2)?];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::MaraStruckSoldier),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::MaraRebirth {
                    heal_max_hp_bp: param_bp(sp, 0)?,
                    speed_bonus_bp: param_bp(sp, 2)?,
                },
                skills,
            }))
        }
        // 2022020 「药王秘传」内丹士: Skill01 种丹 (up to 2 casts, marks unmarked party target with cleansable ThunderwoeMark);
        // Skill02 役雷 (Thunder Single 250%, SP 10); Deathrattle 丹毁: Thunder 450% ATK (SP 15) to all party targets marked by this caster
        "2022020" => {
            let s1 = find_skill("202202001")?; // 种丹 params=[]
            let s2 = find_skill("202202002")?; // 役雷 params=[2.5], spHit=10
            let sp = find_skill("202202003")?; // 丹毁 params=[4.5], spHit=15
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::InflictAlchemistMark,
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::InternalAlchemist),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DeathrattleDetonateMarked {
                    element: Element::Thunder,
                    multiplier_bp: param_bp(sp, 0)?,
                    sp_hit_milli: sp_milli(sp)?,
                },
                skills,
            }))
        }
        // 2022110 魔阴武弁: Starts with dispellable 嗔恚 (ValkyrieWrath); while active uses Skill02 锯恶•斩 (Wind 2-hit 200%+240%, SP 10+10);
        // once dispelled uses Skill01 锯恶•斫 (Wind Single 200%, SP 10)
        "2022110" => {
            let s1 = find_skill("202211001")?; // 锯恶•斫 params=[2], spHit=10
            let s2 = find_skill("202211002")?; // 锯恶•斩 params=[2, 2.4], spHit=20
            let _sp = find_skill("202211003")?; // 嗔恚 params=[]
            let s2_sp = sp_milli(s2)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SplitSingleAttackPostDot {
                        element: Element::Wind,
                        hit_multipliers_bp: [param_bp(s2, 0)?, param_bp(s2, 1)?, 0],
                        hit_sp_milli: [s2_sp / 2, s2_sp / 2, 0],
                        hit_count: 2,
                        post_dot: None,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::MaraStruckWarden),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::MaraWrath,
                skills,
            }))
        }
        // 8002010 虚数织叶者: Turn 1 Skill03 Imaginary Blast 250%/250% (SP 10/10) + 后手 (+100% DMG, dispellable, removed on break);
        // Turn 2 Skill02 3-hit (30%/30%/40% of 250%, SP 15) if 后手 active (consumes 后手) else Skill01 250% (SP 15).
        // Passive 800201004 虚数护甲 has params=[0] and only attaches visual effect in 4.7.0 ConfigAbility.
        "8002010" => {
            let s1 = find_skill("800201001")?; // 颂歌光束 params=[2.5], spHit=15
            let s2 = find_skill("800201002")?; // 颂歌爆发 params=[2.5], spHit=15 (3 hits: 0.3/0.3/0.4)
            let s3 = find_skill("800201003")?; // 颂歌震荡 params=[2.5, 1], spHit=10
            let _sp = find_skill("800201004")?; // 虚数护甲 params=[0]
            let s3_mult = param_bp(s3, 0)?;
            let s3_sp = sp_milli(s3)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SplitSingleAttack {
                        element: Element::Imaginary,
                        splits_bp: [3_000, 3_000, 4_000],
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        clear_enhanced_after: true,
                        set_overheat_after: false,
                        on_final_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::BlastAttackGainEnhancedDamage {
                        element: Element::Imaginary,
                        main_multiplier_bp: s3_mult,
                        adjacent_multiplier_bp: s3_mult,
                        sp_hit_milli: s3_sp,
                        adjacent_sp_hit_milli: s3_sp,
                        damage_bonus_bp: param_bp(s3, 1)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::ImaginaryWeaver),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 8012010 虚卒•掠夺者: Alternates Skill01 (3-hit 25%/25%/50% of 250% Imaginary, SP 10, ICD 1/CD 1, w=0.1)
        // and Skill02 (4-hit 20%/20%/20%/40% of 150% Imaginary Blast, SP 5, ICD 2/CD 2, w=0.2); prefers Distorter lock.
        // Passive 801201003 only attaches visual EffectController in 4.7.0 ConfigAbility (PassiveSpeedUp is never added).
        "8012010" => {
            let s1 = find_skill("801201001")?; // 狩猎之刃 params=[2.5], spHit=10 (0.25/0.25/0.50)
            let s2 = find_skill("801201002")?; // 涡旋跃袭 params=[1.5], spHit=5 (0.2/0.2/0.2/0.4 Blast)
            let _sp = find_skill("801201003")?; // PassiveSkill01 (visual only in 4.7.0)
            let s2_mult = param_bp(s2, 0)?;
            let s2_sp = sp_milli(s2)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SplitSingleAttack {
                        element: Element::Imaginary,
                        splits_bp: [2_500, 2_500, 5_000],
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        clear_enhanced_after: false,
                        set_overheat_after: false,
                        on_final_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SplitBlastAttack {
                        element: Element::Imaginary,
                        splits_bp: [2_000, 2_000, 2_000, 4_000],
                        main_multiplier_bp: s2_mult,
                        adjacent_multiplier_bp: s2_mult,
                        sp_hit_milli: s2_sp,
                        adjacent_sp_hit_milli: s2_sp,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::CooldownWeighted(vec![
                    CooldownDecision {
                        skill_index: 0,
                        weight_bp: 1_000,
                        initial_cd: 0,
                        cd: 0,
                    },
                    CooldownDecision {
                        skill_index: 1,
                        weight_bp: 2_000,
                        initial_cd: 1,
                        cd: 1,
                    },
                ]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 8012020 虚卒•篡改者: Skill01 locks ally for enemy team + +10% Vulnerability (when teammates>=1, living_allies>1, none locked);
        // Skill02 deals 500% Quantum Single (SP 15) and clears caster's TargetLock (also removed when caster dies).
        "8012020" => {
            let s1 = find_skill("801202001")?; // 虚无命意 params=[1, 0.1]
            let s2 = find_skill("801202002")?; // 无影虚击 params=[5], spHit=15
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::LockTeamTarget {
                        vulnerability_bp: param_bp(s1, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::ClearTeamLockAndSingleAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::VoidrangerDistorter),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 8012030 虚卒•抹消者: Skill01 3-hit (33%/33%/34% of 400% Imaginary, SP 15) applies 起爆 (75% ATK Imaginary Additional DMG,
        // 2t, 4 charges, dispellable) and enters 超负荷 (Overheat); Skill02 clears 超负荷. Prefers Distorter lock.
        "8012030" => {
            let s1 = find_skill("801203001")?; // 虚灼炮攻 params=[4, 0.75, 0.4], spHit=15
            let s2 = find_skill("801203002")?; // 热障阻塞 params=[]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SplitSingleAttack {
                        element: Element::Imaginary,
                        splits_bp: [3_300, 3_300, 3_400],
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        clear_enhanced_after: false,
                        set_overheat_after: true,
                        on_final_hit: Some(EnemyOnHit::DetonateMark {
                            base_chance_bp: 10_000,
                            multiplier_bp: param_bp(s1, 1)?,
                            charges: 4,
                            turns: 2,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::ClearOverheat,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::VoidrangerEliminator),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 1013010 自动机兵•灰熊: 2 actions/turn (drops to 1 on Charge->Annihilation turns).
        // Turn 1: Skill01 (5x60% Phys Single, SP 10) + Skill05 (Summon 2x 1012020 Automaton Spider if <=3 enemies);
        // Turn 2: Skill04 (50% AoE Taunt 2t) + Skill02 (Overload +50% DMG 1t, ends turn);
        // Turn 3: Skill03 (2-hit 70%/30% of 400% Phys AoE, SP 20, ends turn). Break while Overloaded clears buff & resets AIFlag=4.
        "1013010" => {
            let s1 = find_skill("101301009")?; // 破坏指令 params=[3], spHit=10 (5 hits * 0.2)
            let s2 = find_skill("101301003")?; // 过载指令 params=[0.5]
            let s3 = find_skill("101301004")?; // 剿灭指令 params=[4], spHit=20 (0.7 / 0.3)
            let s4 = find_skill("101301002")?; // 愤怒指令 params=[0.3, 2, 0.5]
            let s5 = find_skill("101301001")?; // 爆裂指令 params=[]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::RepeatedSingleAttack {
                        element: Element::Physical,
                        hit_count: 5,
                        per_hit_multiplier_bp: param_bp(s1, 0)? / 5,
                        per_hit_sp_milli: sp_milli(s1)? / 5,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::GrizzlyOverload {
                        damage_bonus_bp: param_bp(s2, 0)?,
                        turns: 1,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SplitAllAttack {
                        element: Element::Physical,
                        hit_count: 2,
                        per_hit_split_bp: 7_000,
                        final_hit_split_bp: 3_000,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        end_turn: true,
                        clear_enhanced_after: false,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::AllTaunt {
                        base_chance_bp: param_bp(s4, 2)?,
                        turns: param_turns(s4, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::GrizzlySummon { count: 2 },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AutomatonGrizzly),
                actions_per_turn: 2,
                summon_specs: vec!["1012020".into(), "1012020".into()],
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 2023010 「药王秘传」炼形者: 2 actions/turn; Action 1 always Skill01 (350% Thunder Single, SP 15);
        // Action 2 cycles Skill04 (10% Max HP cost, summon 2x 2022010 Mara-Struck Soldier, enter Draining Hit 采气) ->
        // Skill03 (8-hit 7x10%+30% of 500% Thunder Single, SP 20) -> Skill02 (300%/300% Thunder Blast, SP 10/10) ->
        // Skill03 -> Skill04 -> loops Skill02 <-> Skill03. While Draining Hit is active, heals 2.5% Max HP per hit dealt;
        // clears automatically once no living teammate still holds Rebirth.
        "2023010" => {
            let s1 = find_skill("202301001")?; // 震击 params=[3.5], spHit=15
            let s2 = find_skill("202301002")?; // 霆罚 params=[3], spHit=10
            let s3 = find_skill("202301003")?; // 劫雷 params=[5], spHit=20 (7x0.1 + 0.3)
            let s4 = find_skill("202301004")?; // 召遣 params=[0.1]
            let sp = find_skill("202301005")?; // 采气 params=[0.025]
            let s2_mult = param_bp(s2, 0)?;
            let s2_sp = sp_milli(s2)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Thunder,
                        main_multiplier_bp: s2_mult,
                        adjacent_multiplier_bp: s2_mult,
                        sp_hit_milli: s2_sp,
                        adjacent_sp_hit_milli: s2_sp,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SplitSingleTailAttack {
                        element: Element::Thunder,
                        hit_count: 8,
                        per_hit_split_bp: 1_000,
                        final_hit_split_bp: 3_000,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::ShapeShifterSummon {
                        self_hp_cost_bp: param_bp(s4, 0)?,
                        count: 2,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::DisciplesShapeShifter),
                actions_per_turn: 2,
                summon_specs: vec!["2022010".into(), "2022010".into()],
                passive: EnemyPassiveKind::DrainingHit {
                    heal_per_hit_max_hp_bp: param_bp(sp, 0)?,
                },
                skills,
            }))
        }
        // 8032010 基层员工•外勤: Skill01 Physical Single 280% (SP 10); Passive 提升业绩 (Performance Point, max 1, +50% DMG):
        // gains 1 stack after attacking without a stack, consumes stack after boosted attack; transfers to attacker on Break/Defeat.
        "8032010" => {
            let s1 = find_skill("803201001")?; // 打卡 params=[2.8], spHit=10
            let sp = find_skill("803201002")?; // 提升业绩 params=[0.5]
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Physical,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: None,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::PerformancePoint {
                    damage_per_stack_bp: param_bp(sp, 0)?,
                    max_stacks: 1,
                },
                skills,
            }))
        }
        // 8032020 基层员工•安保: Skill01 Physical Blast 200%/160% (SP 10/10); Passive 提升业绩 (Performance Point, max 1, +50% DMG).
        "8032020" => {
            let s1 = find_skill("803202001")?; // 申诉 params=[2, 1.6], spHit=10
            let sp = find_skill("803202002")?; // 提升业绩 params=[0.5]
            let s1_sp = sp_milli(s1)?;
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::BlastAttack {
                    element: Element::Physical,
                    main_multiplier_bp: param_bp(s1, 0)?,
                    adjacent_multiplier_bp: param_bp(s1, 1)?,
                    sp_hit_milli: s1_sp,
                    adjacent_sp_hit_milli: s1_sp,
                    on_hit: None,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::PerformancePoint {
                    damage_per_stack_bp: param_bp(sp, 0)?,
                    max_stacks: 1,
                },
                skills,
            }))
        }
        // 8033010 资深员工•组长: 2 actions/turn; Skill01 (320% Phys Single, SP 10), Skill02 (Charge 培训中…),
        // Skill03 (8x12.5% of 360% Phys AoE, SP 20), Skill04 (720度考核 absorbs PP from all IPC grunts, up to 3 stacks),
        // Skill05 (团建 summons up to 3 IPC grunts: 8032010@0.5AV + 8032020@1.0AV + 50/50 3rd, and grants 1 PP to all IPC grunts),
        // Skill06 (3-hit 30%/30%/40% of 380% Phys Single, SP 15). Break resets AI (<=5 -> 9, >5 -> 10) & transfers all PP.
        "8033010" => {
            let s1 = find_skill("803301001")?; // 处分 params=[3.2], spHit=10
            let s2 = find_skill("803301003")?; // 培训中… params=[]
            let s3 = find_skill("803301004")?; // 企业文化冲击 params=[3.6], spHit=20 (8x0.125)
            let s4 = find_skill("803301005")?; // 720度考核 params=[]
            let s5 = find_skill("803301006")?; // 团建 params=[1, 0.5]
            let s6 = find_skill("803301002")?; // 降本增效 params=[3.8], spHit=15 (0.3/0.3/0.4)
            let sp = find_skill("803301007")?; // 提升业绩 params=[0.5]
            let pp_dmg_bp = param_bp(sp, 0)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::ChargeSkill,
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SplitAllAttack {
                        element: Element::Physical,
                        hit_count: 8,
                        per_hit_split_bp: 1_250,
                        final_hit_split_bp: 1_250,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        end_turn: false,
                        clear_enhanced_after: true,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::TeamLeaderAppraisal,
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::TeamLeaderSummon {
                        grunt_a_delay_bp: param_bp(s5, 1)?,
                        grunt_b_delay_bp: param_bp(s5, 0)?,
                        damage_per_stack_bp: pp_dmg_bp,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::SplitSingleAttack {
                        element: Element::Physical,
                        splits_bp: [3_000, 3_000, 4_000],
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                        clear_enhanced_after: false,
                        set_overheat_after: false,
                        on_final_hit: None,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::SeniorStaffTeamLeader),
                actions_per_turn: 2,
                summon_specs: vec![
                    "8032010".into(),
                    "8032020".into(),
                    "8032010".into(),
                    "8032020".into(),
                ],
                passive: EnemyPassiveKind::PerformancePoint {
                    damage_per_stack_bp: pp_dmg_bp,
                    max_stacks: 3,
                },
                skills,
            }))
        }
        // 8022030 蚀蛰虫: Skill01 2-hit (50%/50% of 320% Quantum, SP 10), prefers Entangled ally and adds +1 extra Entanglement stack;
        // Deathrattle 蚀亡语 explodes on all enemy teammates for 60% Caster Max HP Quantum + 10 Quantum Toughness + stacking +10% Vulnerability (max 10, 3t).
        "8022030" => {
            let s1 = find_skill("802203001")?; // 角击 params=[3.2], spHit=10 (0.5/0.5)
            let sp = find_skill("802203002")?; // 蚀亡语 params=[0.6, 1, 0.1, 3, 10, 30]
            let stance_raw = sp.params.get(5).copied().ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} skill {} missing param[5]",
                    raw.id, sp.id
                ))
            })?;
            let toughness = u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
                .map_err(|_| {
                    BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id))
                })?;
            let vuln_max_stacks = u8::try_from(param_turns(sp, 4)?).unwrap_or(10);
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::StingHornAttack {
                    element: Element::Quantum,
                    hit_count: 2,
                    total_multiplier_bp: param_bp(s1, 0)?,
                    total_sp_hit_milli: sp_milli(s1)?,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DeathrattleStingBurst {
                    element: Element::Quantum,
                    caster_max_hp_ratio_bp: param_bp(sp, 0)?,
                    toughness,
                    vuln_stacks_added: 1,
                    vuln_per_stack_bp: param_bp(sp, 2)?,
                    vuln_max_stacks,
                    vuln_turns: param_turns(sp, 3)?,
                },
                skills,
            }))
        }
        // 1023020 深寒徘徊者: 2 actions/turn, summons 2x 1022010 (DelayRatio=0.5), 5-hit Single 300% Ice,
        // 5-hit AoE 100% Ice + Deep Freeze (-12% SPD, -20% Ice RES per stack, max 3), Devours summon (+50% ATK & TargetLock -> 10-hit 500% Ice + Deep Freeze)
        // or fails devour (-50% self DEF until next action).
        "1023020" => {
            let s1 = find_skill("102302001")?; // 冰轮铁拳 params=[3], spHit=10 (5 hits * 0.2)
            let s5 = find_skill("102302005")?; // 召来衍生物 params=[]
            let s6 = find_skill("102302006")?; // 冻结风暴 params=[0.12, 0.2, 1, 3], spHit=5 (4*0.15 + 0.4)
            let s7 = find_skill("102302007")?; // 吞噬衍生物(成功) params=[0.5]
            let s8 = find_skill("102302008")?; // 吞噬衍生物(失败) params=[0.5]
            let s9 = find_skill("102302009")?; // 冰轮碎碾 params=[5], spHit=20 (10 hits * 0.1)
            let deep_freeze = EnemyOnHit::DeepFreeze {
                base_chance_bp: 10_000,
                slow_per_stack_bp: param_u16_bp(s6, 0)?,
                ice_res_down_per_stack_bp: param_u16_bp(s6, 1)?,
                max_stacks: u8::try_from(param_turns(s6, 3)?).unwrap_or(3),
            };
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::RepeatedSingleAttack {
                        element: Element::Ice,
                        hit_count: 5,
                        per_hit_multiplier_bp: param_bp(s1, 0)? / 5,
                        per_hit_sp_milli: sp_milli(s1)? / 5,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::SummonAllies {
                        count: 2,
                        grant_extra_action: false,
                        inherit_current_hp: false,
                        delay_ratios_bp: [5_000, 5_000],
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::FrigidStorm {
                        element: Element::Ice,
                        hit_ratios_bp: [1_500, 1_500, 1_500, 1_500, 4_000],
                        total_multiplier_bp: param_bp(s6, 2)?,
                        total_sp_hit_milli: sp_milli(s6)?,
                        on_hit: deep_freeze,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::DevourSummonAndLock {
                        attack_bonus_bp: param_bp(s7, 0)?,
                    },
                },
                EnemySkillPlan {
                    id: s8.id.clone(),
                    action: EnemySkillAction::DevourFailedSelfDefDown {
                        defense_down_bp: param_bp(s8, 0)?,
                    },
                },
                EnemySkillPlan {
                    id: s9.id.clone(),
                    action: EnemySkillAction::FrigidCrush {
                        element: Element::Ice,
                        hit_count: 10,
                        per_hit_multiplier_bp: param_bp(s9, 0)? / 10,
                        per_hit_sp_milli: sp_milli(s9)? / 10,
                        on_hit: deep_freeze,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::FrigidProwler),
                actions_per_turn: 2,
                summon_specs: vec!["1022010".into(), "1022010".into()],
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 2013010 金人司阍: 1 action/turn normally (2 in Sanction Mode); Sanction Rate (0->3) accumulates on ally attacking Skill/Ultimate
        // or own Dread (AoE 150% Imaginary + 60% Weaken 20% 2t). At 3 stacks enters 2-turn Sanction Mode: immediate 100% advance,
        // locks all weaknesses, +30 SPD, summons 2x 2012010, acts twice/turn (Skill02 300% + Skill03 500% 2-hit + 100% Imprisonment 50% delay).
        "2013010" => {
            let sp = find_skill("201301001")?; // 奉辞罚罪 params=[30]
            let s1 = find_skill("201301002")?; // 儆惧 params=[1.5, 0.6, 0.2, 2], spHit=5
            let s2 = find_skill("201301003")?; // 戒退 params=[3], spHit=10
            let s3 = find_skill("201301004")?; // 缚束 params=[5, 1, 1, 0.5], spHit=15 (0.2 + 0.8)
            let speed_delta = sp.params.first().copied().ok_or_else(|| {
                BattleError::InvalidInput(format!("enemy {} skill {} missing speed", raw.id, sp.id))
            })?;
            let speed_bonus_micros = scaled_u64(speed_delta * 1_000_000.0, "speedDelta", &raw.id)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SanctionDread {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: EnemyOnHit::Debuff {
                            kind: EnemyDebuffKind::Weaken,
                            base_chance_bp: param_bp(s1, 1)?,
                            magnitude_bp: param_bp(s1, 2)?,
                            turns: param_turns(s1, 3)?,
                        },
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SanctionEnchainment {
                        element: Element::Imaginary,
                        hit_ratios_bp: [2_000, 8_000],
                        total_multiplier_bp: param_bp(s3, 0)?,
                        total_sp_hit_milli: sp_milli(s3)?,
                        on_hit: EnemyOnHit::Imprisonment {
                            base_chance_bp: param_bp(s3, 1)?,
                            delay_bp: param_u16_bp(s3, 3)?,
                            slow_bp: 1_000,
                        },
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AurumatonGatekeeper),
                actions_per_turn: 2,
                summon_specs: vec!["2012010".into(), "2012010".into()],
                passive: EnemyPassiveKind::SanctionRate { speed_bonus_micros },
                skills,
            }))
        }
        // 3003020 惊梦剧团的甜猿泰山: 2 actions/turn, summons 2x 3002030 (DelayRatio=0.25/0.75), Skill01 (380% Ice) &
        // Skill02 (4-hit 360% Ice bounce, ends turn) bounce back onto Sweet Gorilla if target has a Shield (8% Max HP Ice + 150% DEF Down 20% 2t),
        // Skill04 charges with Toughness Protection (韧性保护) until Skill02 fires.
        "3003020" => {
            let s1 = find_skill("300302001")?; // 限量赠饮 params=[3.8, 0.08, 1.5, 0.2, 2], spHit=10
            let s2 = find_skill("300302002")?; // 无限畅饮 params=[3.6, 0.08, 1.5, 0.2, 2], spHit=10
            let s3 = find_skill("300302003")?; // 苏乐达派对 params=[0.25, 0.75]
            let s4 = find_skill("300302004")?; // 酬宾喷泉 params=[]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SodaSingleToss {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        bounce_max_hp_bp: param_bp(s1, 1)?,
                        def_down_chance_bp: param_bp(s1, 2)?,
                        def_down_bp: param_bp(s1, 3)?,
                        def_down_turns: param_turns(s1, 4)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SodaQuadBounce {
                        element: Element::Ice,
                        hit_count: 4,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        bounce_max_hp_bp: param_bp(s2, 1)?,
                        def_down_chance_bp: param_bp(s2, 2)?,
                        def_down_bp: param_bp(s2, 3)?,
                        def_down_turns: param_turns(s2, 4)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SummonAllies {
                        count: 2,
                        grant_extra_action: false,
                        inherit_current_hp: false,
                        delay_ratios_bp: [param_bp(s3, 0)?, param_bp(s3, 1)?],
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::ChargeWithToughnessLock,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::SweetGorilla),
                actions_per_turn: 2,
                summon_specs: vec!["3002030".into(), "3002030".into()],
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 3003040 「同音共律的来日」: 2 actions/turn, Skill01 (300% Imaginary, prefers Alien Dream), Skill02 (120% ST Alien Dream 2t,
        // +50% dmg taken & 35% Max HP turn-start heal, prefers non-Alien Dream), Skill03 (420% Imaginary, prefers Alien Dream),
        // Skill04 (Charge) -> Skill05 (AoE 50% Alien Dream 2t). Break resets AIFlag=1 and cancels Charge.
        "3003040" => {
            let s1 = find_skill("300304001")?; // 光华射 params=[3], spHit=5
            let s2 = find_skill("300304002")?; // 万暗中 params=[1.2, 2, 0.5, 0.35], spHit=10
            let s3 = find_skill("300304003")?; // 救赎恩典 params=[4.2], spHit=15
            let s4 = find_skill("300304004")?; // 圣善夜 params=[]
            let s5 = find_skill("300304005")?; // 静享天赐安眠 params=[0.5, 0.5, 2], spHit=15
            let vuln_bp = param_bp(s2, 2)?;
            let heal_ratio_bp = param_u16_bp(s2, 3)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttackPreferAlienDream {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::InflictAlienDream {
                        aoe: false,
                        base_chance_bp: param_bp(s2, 0)?,
                        turns: param_turns(s2, 1)?,
                        vuln_bp,
                        heal_ratio_bp,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SingleAttackPreferAlienDream {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::ChargeSkill,
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::InflictAlienDream {
                        aoe: true,
                        base_chance_bp: param_bp(s5, 1)?,
                        turns: param_turns(s5, 2)?,
                        vuln_bp,
                        heal_ratio_bp,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::TomorrowInHarmoniousChords),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 3002010 惊梦剧团的圆幕先生: Starts in Fright Channel (FlopSide=-1, AIFlag=0);
        // Passive 串台 flips Fright <-> Surprise on hit (forced to Fright on Break or while Broken/CC'd);
        // Fright -> Skill02 惊吓播报 (AoE 160% ATK Quantum, SP 0 + fixed -20% Max Energy to all allies);
        // Surprise -> Skill01 惊喜综艺 (+50% Max Energy to 1 ally, ERR-scaled), then Skill03 频道切换 back to Fright.
        "3002010" => {
            let s1 = find_skill("300201001")?; // 惊喜综艺 params=[0.5]
            let s2 = find_skill("300201002")?; // 惊吓播报 params=[1.6, 0.2], spHit=null
            let s3 = find_skill("300201003")?; // 频道切换 params=[]
            let _sp = find_skill("300201004")?; // 串台 params=[]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::GrantSingleAllyEnergyRatio {
                        max_energy_ratio_bp: param_bp(s1, 0)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::AllAttackDrainEnergyRatio {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: 0,
                        drain_max_energy_ratio_bp: param_bp(s2, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::DomescreenSwitchToFright,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::MrDomescreen),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DomescreenChannelFlip,
                skills,
            }))
        }
        // 3002020 惊梦剧团的幸运贩售: Sequence([Skill04 摇奖热身 300% Physical Single, SP 15]);
        // Deathrattle 惊梦蛋池 triggers based on killing attack type:
        // Basic/DoT -> 歪了！ (+2 SP); Skill/Memosprite/FollowUp -> 保底！ (+20 Energy to all allies);
        // Ultimate -> 出货！ (+2 SP and +20 Energy to all allies).
        "3002020" => {
            let s4 = find_skill("300202001")?; // 摇奖热身 params=[3], spHit=15
            let _sp = find_skill("300202002")?; // 惊梦蛋池 params=[]
            let s1 = find_skill("300202003")?; // 歪了！ params=[2]
            let s2 = find_skill("300202004")?; // 保底！ params=[20]
            let _s3 = find_skill("300202005")?; // 出货！ params=[2, 20]
            let sp_gain = u8::try_from(param_turns(s1, 0)?).unwrap_or(2);
            let energy_milli = scaled_u32(
                s2.params.first().copied().unwrap_or(20.0) * 1_000.0,
                "energy",
                &raw.id,
            )?;
            let skills = vec![EnemySkillPlan {
                id: s4.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Physical,
                    multiplier_bp: param_bp(s4, 0)?,
                    sp_hit_milli: sp_milli(s4)?,
                    on_hit: None,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DeathrattleLuckyDraw {
                    sp_gain,
                    energy_milli,
                },
                skills,
            }))
        }
        // 3002040 惊梦剧团的发条暴徒: Turn 1 Skill01 预定闹钟 (Charge + grants OneMorePerTurn for next turn);
        // Turn 2 Action 1 Skill02 起床铃声 (clears Charge, 100% Action Advance to all other living enemies);
        // Turn 2 Action 2 Skill03 清醒铁拳 (250% Physical Single, SP 10, removes OneMorePerTurn).
        // Weakness Break clears Charge, removes OneMorePerTurn, and resets AIFlag=1.
        "3002040" => {
            let s1 = find_skill("300204001")?; // 预定闹钟 params=[]
            let s2 = find_skill("300204002")?; // 起床铃声 params=[]
            let s3 = find_skill("300204003")?; // 清醒铁拳 params=[2.5], spHit=10
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::WinderGoonChargeAlarm,
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::WinderGoonWakeUpAdvance,
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::WinderGoonPunch {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::WinderGoon),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 3012040 忆域迷因「虚荣永无餍足」: Skill01 浮名加封 selects highest-rank non-3012040 unpossessed teammate,
        // removes self (ForceKill), cleanses target's CC, restores full Toughness, and applies 虚骄冠冕:
        // +Physical/Fire weaknesses, +100% Break DMG vulnerability, heals 35% of non-DoT/non-Break damage after being
        // attacked (if not broken), and clears on Break (after Break/SuperBreak damage).
        // Passive 本真沉沦 self-destructs whenever 0 living non-3012040 enemies remain.
        "3012040" => {
            let s1 = find_skill("301204001")?; // 浮名加封 params=[]
            let s2 = find_skill("301204002")?; // (empty NoOp) params=[]
            let sp = find_skill("301204003")?; // 本真沉沦 params=[0.35, 1]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::PossessTeammateVanity {
                        heal_ratio_bp: param_bp(sp, 0)?,
                        break_vulnerability_bp: param_bp(sp, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::NoOp,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::InsatiableVanity),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::VanitySelfDestruct,
                skills,
            }))
        }
        // 2022050 丰饶灵兽•奎木: Starts with AIFlag=2 -> Skill02 啸聚 (summons 1 Shadow Jackhyena 2022051 inheriting
        // CurrentHP/MaxHP with DelayRatio=0.8 if <5 enemies, else Skill01 狼餐), alternating with Skill01 狼餐
        // (200% Thunder Single, SP 10, 100% Shock 150% ATK 3t). Summoned 2022051 only casts 狼餐.
        "2022050" => {
            let s1 = find_skill("202205001")?; // 狼餐 params=[2, 1.5, 3], spHit=10
            let s2 = find_skill("202205002")?; // 啸聚 params=[0.8]
            let _sp = find_skill("202205003")?; // SkillP01 (visual EffectController)
            let summon_delay = param_bp(s2, 0)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: Some(EnemyOnHit::Dot {
                            element: Element::Thunder,
                            scale: EnemyDotScale::Attack(param_u16_bp(s1, 1)?),
                            base_chance_bp: 10_000,
                            turns: param_turns(s1, 2)?,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SummonAllies {
                        count: 1,
                        grant_extra_action: false,
                        inherit_current_hp: true,
                        delay_ratios_bp: [summon_delay, summon_delay],
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::WoodenLupus),
                actions_per_turn: 1,
                summon_specs: vec![
                    "2022051".into(),
                    "2022051".into(),
                    "2022051".into(),
                    "2022051".into(),
                ],
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 5012010 全自动魔仙棒 (Monster_W3_TV_03):
        // AIFlag starts at 1 -> always casts Skill01 噼啪魔弹 (200% Quantum Single, SP 10).
        // Passive SkillP01 微笑魔法 (params=[3]): first time attacked while not broken/CC'd, grants
        // player team +3 Punchline (笑点) and immediately triggers Skill02 幸福魔咒
        // (params=[0.5, 0.5, 0.25, 0.33, 0.33, 0.34]): randomly (33%/33%/34%) grants self +50% ATK,
        // advances all enemies by 50%, or inflicts 强烈震荡 (100% base chance, 1t, 25% delay) on all
        // teammates excluding self.
        "5012010" => {
            let s1 = find_skill("501201001")?; // 噼啪魔弹 params=[2], spHit=10
            let s2 = find_skill("501201002")?; // 幸福魔咒 params=[0.5, 0.5, 0.25, 0.33, 0.33, 0.34]
            let sp = find_skill("501201003")?; // 微笑魔法 params=[3]
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Quantum,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: None,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::SmileMagic {
                    punchline_gain: param_turns(sp, 0)?,
                    attack_bonus_bp: param_bp(s2, 0)?,
                    advance_bp: param_u16_bp(s2, 1)?,
                    shake_delay_bp: param_u16_bp(s2, 2)?,
                    weight_attack_bp: param_bp(s2, 3)?,
                    weight_advance_bp: param_bp(s2, 4)?,
                    weight_shake_bp: param_bp(s2, 5)?,
                },
                skills,
            }))
        }
        // 5012020 治安忠犬 (Monster_W2_Beast01_05):
        // AI: if not guarding and a living unguarded teammate (rank <= 3) exists -> Skill02 护卫
        // (applies 忠勇 to highest-rank valid teammate; redirects 100% of damage from the next
        // attack on that teammate to self, then grants player team +3 Punchline and removes 忠勇);
        // otherwise -> Skill01 缉拿 (250% Physical Single, SP 10).
        "5012020" => {
            let s1 = find_skill("501202001")?; // 缉拿 params=[2.5], spHit=10
            let s2 = find_skill("501202002")?; // 护卫 params=[3]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::LoyalGuard {
                        punchline_gain: param_turns(s2, 0)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::LoyalHound),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 5012030 攻击性阅读物 (Monster_W5_JK_00):
        // Sequence([Skill01 读或死！: 250% Physical Single, SP 10]).
        // Passive SkillP01 知识的诅咒 (params=[0.5, 0.5, 20]): starts battle with 饱读感 (+50% DMG
        // dealt, 50% DMG reduction); permanently dispelled upon taking ElationDamage or when the
        // player team gains Punchline and reaches >= 20 total Punchline.
        "5012030" => {
            let s1 = find_skill("501203001")?; // 读或死！ params=[2.5], spHit=10
            let sp = find_skill("501203002")?; // 知识的诅咒 params=[0.5, 0.5, 20]
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Physical,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: None,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::CurseOfKnowledge {
                    damage_bonus_bp: param_bp(sp, 0)?,
                    damage_reduction_bp: param_bp(sp, 1)?,
                    punchline_threshold: param_turns(sp, 2)?,
                },
                skills,
            }))
        }
        // 5012040 助手涂鸦•拖稿 (Monster_W2_Mecha01_03):
        // Sequence([Skill01 拖？再拖啊！: 200% Ice Single, SP 10, 100% base chance +30% Vulnerability 2t]).
        // Passive 热情创作中… describes innate 80% Ice RES and -20% Thunder/Wind RES (from combatStats).
        "5012040" => {
            let s1 = find_skill("501204001")?; // 拖？再拖啊！ params=[2, 1, 0.3, 2], spHit=10
            let _sp = find_skill("501204002")?; // 热情创作中…
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Ice,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: Some(EnemyOnHit::Debuff {
                        kind: EnemyDebuffKind::Vulnerability,
                        base_chance_bp: param_bp(s1, 1)?,
                        magnitude_bp: param_bp(s1, 2)?,
                        turns: param_turns(s1, 3)?,
                    }),
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 5012050 助手涂鸦•赶稿 (Monster_W2_Mecha01_04):
        // Sequence([Skill01 快！再快点！: 200% Wind Single, SP 10, 100% base chance Wind Shear 50% ATK 2t, max 5 stacks]).
        // Passive 不怕耳旁风 describes innate 80% Wind RES and -20% Ice/Thunder RES (from combatStats).
        "5012050" => {
            let s1 = find_skill("501205001")?; // 快！再快点！ params=[2, 1, 2, 0.5, 5], spHit=10
            let _sp = find_skill("501205002")?; // 不怕耳旁风
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Wind,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: Some(EnemyOnHit::Dot {
                        element: Element::Wind,
                        scale: EnemyDotScale::Attack(param_u16_bp(s1, 3)?),
                        base_chance_bp: param_bp(s1, 1)?,
                        turns: param_turns(s1, 2)?,
                    }),
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 4062010 金血忆灵•雉形 (Monster_W4_Turkey_00):
        // AI: Monster_W4_Turkey_00_AI.json — casts Skill02 (罪血共鸣) if unpowered, else Skill01 (罪血啄食).
        // Skill02 powers all alive un-CC'd unbroken 4062010 teammates; cleared only on Weakness Break.
        // Skill01: Imaginary Single 280% (SP 10) + up to 4 powered un-CC'd unbroken 4062010 teammates each add 120% (SP 4).
        "4062010" => {
            let s1 = find_skill("406201001")?;
            let s2 = find_skill("406201002")?;
            let main_sp = sp_milli(s1)?;
            let assist_sp = scaled_u32(f64::from(main_sp) * 0.4, "assistSpHit", &raw.id)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::GoldenBloodPheasantPeck {
                        element: Element::Imaginary,
                        main_multiplier_bp: param_bp(s1, 0)?,
                        main_sp_hit_milli: main_sp,
                        assist_multiplier_bp: param_bp(s1, 1)?,
                        assist_sp_hit_milli: assist_sp,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::GoldenBloodPheasantResonance,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::GoldenBloodPheasant),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::GoldenBloodResonance,
                skills,
            }))
        }
        // 4062020 金血忆灵•犬形 (Monster_W2_Beast01_04):
        // AI: Sequence([Skill01 罪血啃噬: Imaginary Single 250%, SP 10]).
        // Passive SkillP01 (罪血之污): starts with GoldBlood_Enhance (50% of attack damage as guaranteed 1-turn Imaginary ByBaseDamage DoT, Stacking: Multiple).
        // Passive SkillP02 (同享罪血): OnDeathrattle grants GoldBlood_Enhance (50%) to adjacent alive enemy teammates.
        "4062020" => {
            let s1 = find_skill("406202001")?;
            let p1 = find_skill("406202002")?;
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Imaginary,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: None,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::GoldenBloodHound {
                    dot_ratio_bp: param_bp(p1, 0)?,
                },
                skills,
            }))
        }
        // 5012090 SD民用机铠 (Monster_W3_Clock_03):
        // AI: Monster_W3_Clock_03_AI.json — AIFlag=1 -> Skill01 (力量强化中, charge) & set 2; AIFlag=2 -> Skill02 (风车破颜拳) & set 1.
        // Passive (敌我识别失灵): while charged, hit by ElationDamage -> 100% traitor, else 25% traitor; if not broken, SetActionDelay(0) (100% advance).
        // Skill02: if traitor & >=2 alive enemies -> Physical friendly fire to random adjacent enemy (50% MaxHP, 30 toughness) + 5 Punchline;
        // else Physical Single 350% (SP 10), 50% StrongReverberation (20% delay, 1t) + 2 Punchline.
        "5012090" => {
            let s1 = find_skill("501209001")?;
            let s2 = find_skill("501209002")?;
            let p1 = find_skill("501209003")?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::CivilianMechCharge,
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::CivilianMechWindmillPunch {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        shake_chance_bp: param_bp(s2, 1)?,
                        shake_delay_bp: param_u16_bp(s2, 3)?,
                        normal_punchline: param_turns(s2, 2)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::CivilianMech),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::CivilianMechFoeMalfunction {
                    friendly_fire_max_hp_bp: param_bp(p1, 0)?,
                    friendly_fire_toughness: 30,
                    friendly_fire_punchline: param_turns(p1, 1)?,
                    normal_hit_traitor_chance_bp: param_bp(p1, 2)?,
                },
                skills,
            }))
        }
        // 5012100 魔法少女急袭剧团 (Monster_W5_Magical_00):
        // AI: Sequence([Skill01 恋爱❤雷暴天: Thunder Single 280%, SP 10, 7 hits = 6x10% + 1x40%]).
        // Passive (倾心❤雨转晴): starts in Rain; ally ElationSkill or ElationDamage switches Rain -> Sun (+2 Punchline, 25% self delay), reverts Sun -> Rain at own turn start.
        // Deathrattle: Rain -> Skill02 (柔雨❤好想你: 5 bounces Thunder 50% ATK, SP 10, 100% Shock 100% ATK 2t);
        //              Sun  -> Skill03 (初吻❤天气晴: all allies +25% CRIT DMG for 2 turns, Replace).
        "5012100" => {
            let s1 = find_skill("501210001")?;
            let s2 = find_skill("501210002")?;
            let s3 = find_skill("501210003")?;
            let p1 = find_skill("501210004")?;
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SplitSingleTailAttack {
                    element: Element::Thunder,
                    hit_count: 7,
                    per_hit_split_bp: 1_000,
                    final_hit_split_bp: 4_000,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::MagicalTroupeWeather {
                    sun_punchline: param_turns(p1, 1)?,
                    sun_self_delay_bp: param_u16_bp(p1, 2)?,
                    rain_bounce_count: 5,
                    rain_bounce_multiplier_bp: param_bp(s2, 3)?,
                    rain_bounce_sp_hit_milli: sp_milli(s2)?,
                    rain_shock_chance_bp: param_bp(s2, 2)?,
                    rain_shock_multiplier_bp: param_u16_bp(s2, 0)?,
                    rain_shock_turns: param_turns(s2, 1)?,
                    sun_crit_damage_bp: param_bp(s3, 0)?,
                    sun_crit_damage_turns: param_turns(s3, 1)?,
                },
                skills,
            }))
        }
        // 5012110 狸猫记者 (Monster_W5_Limao_00):
        // AI: Sequence([Skill01 抓拍: Imaginary Single 280%, SP 10]).
        // Passive (丑照特写): tracks killing attack damage vs MaxHP; on Deathrattle awards Rank S/A/B:
        //   Rank S (>=100% MaxHP): +10 Punchline, Killer +50% Elation (2t)
        //   Rank A (>=50% MaxHP):  +5 Punchline,  Killer +20% Elation (2t)
        //   Rank B (<50% MaxHP):   +3 Punchline,  Killer +10% Elation (2t)
        "5012110" => {
            let s1 = find_skill("501211001")?;
            let p1 = find_skill("501211002")?;
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Imaginary,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: None,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::LimaoReporterPhoto {
                    rank_s_ratio_bp: param_bp(p1, 0)?,
                    rank_a_ratio_bp: param_bp(p1, 1)?,
                    rank_s_punchline: param_turns(p1, 2)?,
                    rank_a_punchline: param_turns(p1, 3)?,
                    rank_b_punchline: param_turns(p1, 4)?,
                    rank_s_elation_bp: param_bp(p1, 5)?,
                    rank_a_elation_bp: param_bp(p1, 6)?,
                    rank_b_elation_bp: param_bp(p1, 7)?,
                    elation_turns: param_turns(p1, 8)?,
                },
                skills,
            }))
        }
        // 4032010 黑潮蚀刃: Sequence [Skill01]. Skill01 (破灭的锋芒): 4-hit Blast (20%/20%/20%/40% of 350% main / 240% adj Physical, SP 10)
        // + SkillP01 (末路既定): Corrosion (50% HP loss -> RallyHP, 20% per hit target heal, +50% DMG on next attack when cleared).
        "4032010" => {
            let s1 = find_skill("403201001")?; // 破灭的锋芒 params=[3.5, 2.4], spHit=10
            let sp = find_skill("403201002")?; // 末路既定 params=[0.5, 0.2, 0, 0.5]
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SplitBlastWithCorrosion {
                    element: Element::Physical,
                    hit_ratios_bp: [2_000, 2_000, 2_000, 4_000],
                    main_multiplier_bp: param_bp(s1, 0)?,
                    adjacent_multiplier_bp: param_bp(s1, 1)?,
                    sp_hit_milli: sp_milli(s1)?,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::BlackTideCorrosion {
                    transfer_ratio_bp: param_bp(sp, 0)?,
                    heal_per_target_bp: param_bp(sp, 1)?,
                    strongth_damage_bonus_bp: param_bp(sp, 3)?,
                },
                skills,
            }))
        }
        // 4032030 黑潮蚀斧: Skill01 (怒潮炽斧 300% Fire Single, SP 10), Skill02 (仇心忿火 1400% Fire AoE split equally, SP 10),
        // SkillP01 (仇隙): when another enemy dies, at most 1 eligible 黑潮蚀斧 advances immediately (AV=0) & queues Skill02; aborted on Break/CC.
        "4032030" => {
            let s1 = find_skill("403203001")?; // 怒潮炽斧 params=[3], spHit=10
            let s2 = find_skill("403203002")?; // 仇心忿火 params=[14], spHit=10
            let _sp = find_skill("403203003")?; // 仇隙 params=[]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SharedSplitAllAttack {
                        element: Element::Fire,
                        total_multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        reset_revenge: true,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::BlackTideAxe),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::BlackTideRevenge,
                skills,
            }))
        }
        // 4032040 黑潮参议: Skill01 (潜伏: Stealth +50% Vulnerability), Skill02 (破灭的理性 250% Physical Single, SP 10),
        // Skill03 (阴谋的躁动 450% Physical Single, SP 10, clears Stealth), SkillP01 (破绽: Break during Stealth -> 50% Action Delay + +50% Vuln until next turn).
        "4032040" => {
            let s1 = find_skill("403204001")?; // 潜伏 params=[]
            let s2 = find_skill("403204002")?; // 破灭的理性 params=[2.5], spHit=10
            let s3 = find_skill("403204003")?; // 阴谋的躁动 params=[4.5], spHit=10
            let sp = find_skill("403204004")?; // 破绽 params=[0.5, 0.5]
            let break_delay_bp = param_u16_bp(sp, 0)?;
            let vulnerability_bp = param_bp(sp, 1)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::EnterStealth { vulnerability_bp },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SingleAttackClearStealth {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::BlackTideScholar),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::BlackTideStealth {
                    break_delay_bp,
                    vulnerability_bp,
                },
                skills,
            }))
        }
        // 4032050 黑潮朽弓: Sequence [Skill01]. Skill01 (恶潮飞矢): 1-hit AoE 250% Physical, SP 10
        // + SkillP01 (末路既定): Corrosion (50% HP loss -> RallyHP, 20% per hit target heal, +50% DMG on next attack when cleared).
        "4032050" => {
            let s1 = find_skill("403205001")?; // 恶潮飞矢 params=[2.5], spHit=10
            let sp = find_skill("403205002")?; // 末路既定 params=[0.5, 0.2, 0, 0.5]
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::AllAttackWithCorrosion {
                    element: Element::Physical,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::BlackTideCorrosion {
                    transfer_ratio_bp: param_bp(sp, 0)?,
                    heal_per_target_bp: param_bp(sp, 1)?,
                    strongth_damage_bonus_bp: param_bp(sp, 3)?,
                },
                skills,
            }))
        }
        // 4052010 浪花侍女: Sequence [Skill01]. Skill01 (海的裙摆飘荡): 1-hit AoE 180% Ice, SP 10.
        // Skill02 (冥河的孤独难耐): Deathrattle Ice 15% Caster Max HP + 10 Toughness (30/3) to all enemy teammates.
        // PassiveSkill01 (请泊舟暂歇): after 5 hits from ally Basic/Skill/Ult/Memosprite Skill, advance action 100%.
        "4052010" => {
            let s1 = find_skill("405201001")?; // 海的裙摆飘荡 params=[1.8, 0.7], spHit=10
            let s2 = find_skill("405201002")?; // 冥河的孤独难耐 params=[0.15, 30]
            let p1 = find_skill("405201003")?; // 请泊舟暂歇 params=[5]
            let stance_raw = s2.params.get(1).copied().ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} skill {} missing param[1]",
                    raw.id, s2.id
                ))
            })?;
            let toughness = u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
                .map_err(|_| {
                    BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id))
                })?;
            let hit_threshold = u8::try_from(param_turns(p1, 0)?).unwrap_or(5);
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::AllAttack {
                    element: Element::Ice,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: None,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::WaveBerthAndDeathrattleAll {
                    hit_threshold,
                    element: Element::Ice,
                    caster_max_hp_ratio_bp: param_bp(s2, 0)?,
                    toughness,
                },
                skills,
            }))
        }
        // 4052020 泡影稚子: Skill01 (反刍腐烂的梦: 200% Quantum Single SP 10 + bonus 200% Quantum 0 SP if CommandMark active, prefers locked target),
        // Skill02 (向蜃楼冲锋: locks party target & suspends action bar while >=2 living 泡影稚子; ends on Break/Death/TargetDeath/alone -> 1-turn CD),
        // PassiveSkill01 (泡沫的宿命如此: Deathrattle Quantum 20% Caster Max HP + 10 Toughness to adjacent enemy teammates),
        // PassiveSkill02 (请泊舟暂歇: after 4 hits from ally Basic/Skill/Ult/Memosprite Skill, advance action 100% if not suspended).
        "4052020" => {
            let s1 = find_skill("405202001")?; // 反刍腐烂的梦 params=[2, 2], spHit=10
            let _s2 = find_skill("405202002")?; // 向蜃楼冲锋 params=[1]
            let p1 = find_skill("405202003")?; // 泡沫的宿命如此 params=[0.2, 30]
            let p2 = find_skill("405202004")?; // 请泊舟暂歇 params=[4]
            let stance_raw = p1.params.get(1).copied().ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} skill {} missing param[1]",
                    raw.id, p1.id
                ))
            })?;
            let toughness = u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
                .map_err(|_| {
                    BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id))
                })?;
            let hit_threshold = u8::try_from(param_turns(p2, 0)?).unwrap_or(4);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::MirageChildBite {
                        element: Element::Quantum,
                        base_multiplier_bp: param_bp(s1, 0)?,
                        bonus_multiplier_bp: param_bp(s1, 1)?,
                        sp_hit_milli: sp_milli(s1)?,
                    },
                },
                EnemySkillPlan {
                    id: _s2.id.clone(),
                    action: EnemySkillAction::MirageChildCharge,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::MirageChild),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::WaveBerthAndDeathrattleAdjacent {
                    hit_threshold,
                    element: Element::Quantum,
                    caster_max_hp_ratio_bp: param_bp(p1, 0)?,
                    toughness,
                },
                skills,
            }))
        }
        // 8022010 幼蛰虫: Sequence Skill01 振翅 (200% Wind Single, SP 10, 100% Wind Shear 50% ATK 3t max 5);
        // Passive Split inserts Skill02 次分裂 (summons 1x 8022010 with DelayRatio 0.5) on turn 1 and every 2 turns when field < 5 and not recovering from Break;
        // Deathrattle 蛰亡语 deals 50% Caster Max HP Wind + 10 Wind Toughness + 1 stack of +10% Vulnerability (max 10, 3t) to all enemy teammates.
        "8022010" => {
            let s1 = find_skill("802201001")?; // 振翅 params=[2, 1, 0.5, 3, 5], spHit=10
            let sp = find_skill("802201004")?; // 蛰亡语 params=[0.5, 1, 0.1, 3, 10, 30]
            let stance_raw = sp.params.get(5).copied().ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} skill {} missing param[5]",
                    raw.id, sp.id
                ))
            })?;
            let toughness = u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
                .map_err(|_| {
                    BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id))
                })?;
            let vuln_stacks_added = u8::try_from(param_turns(sp, 1)?).unwrap_or(1);
            let vuln_max_stacks = u8::try_from(param_turns(sp, 4)?).unwrap_or(10);
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Wind,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    on_hit: Some(EnemyOnHit::Dot {
                        element: Element::Wind,
                        scale: EnemyDotScale::Attack(param_u16_bp(s1, 2)?),
                        base_chance_bp: 10_000,
                        turns: param_turns(s1, 3)?,
                    }),
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: vec![
                    "8022010".into(),
                    "8022010".into(),
                    "8022010".into(),
                    "8022010".into(),
                ],
                passive: EnemyPassiveKind::JuvenileStingSplit {
                    element: Element::Wind,
                    caster_max_hp_ratio_bp: param_bp(sp, 0)?,
                    toughness,
                    vuln_stacks_added,
                    vuln_per_stack_bp: param_bp(sp, 2)?,
                    vuln_max_stacks,
                    vuln_turns: param_turns(sp, 3)?,
                    split_delay_ratio_bp: 5_000,
                },
                skills,
            }))
        }
        // 8022020 次蛰虫: AIFlag 1 -> Skill01 预备兵器 (Charge), AIFlag 2 -> Skill02 引爆扩散 (removes Deathrattle, Blast 300%/300% Wind, SP 10/10, 100% Outrage 2t, ForceKill self).
        // Weakness Break cancels charge and resets AIFlag to 1.
        // Deathrattle 蛰亡语 deals 60% Caster Max HP Wind + 10 Wind Toughness + 2 stacks of +10% Vulnerability (max 10, 3t) to all enemy teammates.
        "8022020" => {
            let s1 = find_skill("802202001")?; // 预备兵器 params=[]
            let s2 = find_skill("802202002")?; // 引爆扩散 params=[3, 3, 2], spHit=10
            let sp = find_skill("802202004")?; // 蛰亡语 params=[0.6, 2, 0.1, 3, 10, 30]
            let stance_raw = sp.params.get(5).copied().ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} skill {} missing param[5]",
                    raw.id, sp.id
                ))
            })?;
            let toughness = u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?)
                .map_err(|_| {
                    BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id))
                })?;
            let vuln_stacks_added = u8::try_from(param_turns(sp, 1)?).unwrap_or(2);
            let vuln_max_stacks = u8::try_from(param_turns(sp, 4)?).unwrap_or(10);
            let s2_sp = sp_milli(s2)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::ChargeSkill,
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastSelfDestructOutrage {
                        element: Element::Wind,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: s2_sp,
                        adjacent_sp_hit_milli: s2_sp,
                        outrage_chance_bp: 10_000,
                        outrage_turns: param_turns(s2, 2)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::LesserSting),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DeathrattleStingBurst {
                    element: Element::Wind,
                    caster_max_hp_ratio_bp: param_bp(sp, 0)?,
                    toughness,
                    vuln_stacks_added,
                    vuln_per_stack_bp: param_bp(sp, 2)?,
                    vuln_max_stacks,
                    vuln_turns: param_turns(sp, 3)?,
                },
                skills,
            }))
        }
        // 4012010 天谴斗士: War Armor 3 layers (-10% DMG taken; break deals 30% Max HP Imaginary, 30% delay, +6% Max Energy to breaker; +10% Max HP Imaginary per hit while broken; restores at turn end).
        // Skill01 第三轨道的冲撞: 300% Physical Single (SP 15); if War Armor >= 1, 40% Reverberation (1t, 40% delay) on target; if War Armor == 0, inflicts Reverberation (1t, 40% delay) on self.
        "4012010" => {
            let s1 = find_skill("401201001")?; // 第三轨道的冲撞 params=[3, 0.4, 1, 0.4], spHit=15
            let sp = find_skill("401201002")?; // 城邦守护者 params=[3, 0.3, 0.1, 0.1, 0.06, 0.3]
            let max_layers = u8::try_from(param_turns(sp, 0)?).unwrap_or(3);
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::StrongmanCharge {
                    element: Element::Physical,
                    multiplier_bp: param_bp(s1, 0)?,
                    sp_hit_milli: sp_milli(s1)?,
                    unstable_chance_bp: param_bp(s1, 1)?,
                    unstable_turns: param_turns(s1, 2)?,
                    shake_delay_bp: param_u16_bp(s1, 3)?,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::WarArmor {
                    max_layers,
                    dr_bp: param_bp(sp, 2)?,
                    break_damage_max_hp_bp: param_bp(sp, 5)?,
                    break_delay_bp: param_u16_bp(sp, 1)?,
                    break_energy_ratio_bp: param_bp(sp, 4)?,
                    post_break_damage_max_hp_bp: param_bp(sp, 3)?,
                    scholar_death_buff: None,
                    choir_halo_bonus_layers: 0,
                },
                skills,
            }))
        }
        // 4012020 天谴哲人: War Armor 3 layers; prefers Skill01 「斗争即正义」 (+30% SPD & +30% DMG to an enemy teammate until Scholar's next turn or War Armor break/death),
        // else Skill02 「战是万物父」 (300% Physical Single, SP 15).
        // Passive 「永恒的活火」: on death to an ally, grants killer +30% SPD & +30% DMG for 2 turns.
        "4012020" => {
            let s1 = find_skill("401202001")?; // 「斗争即正义」 params=[0.3, 0.3]
            let s2 = find_skill("401202002")?; // 「战是万物父」 params=[3], spHit=15
            let sp2 = find_skill("401202003")?; // 「永恒的活火」 params=[0.3, 0.3, 2]
            let sp = find_skill("401202004")?; // 城邦守护者 params=[3, 0.3, 0.1, 0.1, 0.06, 0.3]
            let max_layers = u8::try_from(param_turns(sp, 0)?).unwrap_or(3);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::ScholarPreach {
                        speed_ratio_bp: param_bp(s1, 0)?,
                        damage_bonus_bp: param_bp(s1, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Scholar),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::WarArmor {
                    max_layers,
                    dr_bp: param_bp(sp, 2)?,
                    break_damage_max_hp_bp: param_bp(sp, 5)?,
                    break_delay_bp: param_u16_bp(sp, 1)?,
                    break_energy_ratio_bp: param_bp(sp, 4)?,
                    post_break_damage_max_hp_bp: param_bp(sp, 3)?,
                    scholar_death_buff: Some((
                        param_bp(sp2, 0)?,
                        param_bp(sp2, 1)?,
                        param_turns(sp2, 2)?,
                    )),
                    choir_halo_bonus_layers: 0,
                },
                skills,
            }))
        }
        // 4012030 天谴猎手: War Armor 3 layers; Sequence Skill01 送出哀泣的飞矢:
        // If War Armor == 0: 1 shot of 100% Thunder (SP 8) at selected target;
        // If War Armor > 0: 5 shots, prioritizing unmarked party members right-to-left (100% Thunder, SP 8),
        // then random living party member (100% Thunder, SP 4 + bonus 200% Thunder, SP 0).
        "4012030" => {
            let s1 = find_skill("401203001")?; // 送出哀泣的飞矢 params=[1, 5, 2], spHit=8
            let sp = find_skill("401203002")?; // 城邦守护者 params=[3, 0.3, 0.1, 0.1, 0.06, 0.3]
            let max_layers = u8::try_from(param_turns(sp, 0)?).unwrap_or(3);
            let shielded_shots = u8::try_from(param_turns(s1, 1)?).unwrap_or(5);
            let skills = vec![EnemySkillPlan {
                id: s1.id.clone(),
                action: EnemySkillAction::ShooterVolley {
                    element: Element::Thunder,
                    hit_multiplier_bp: param_bp(s1, 0)?,
                    repeat_bonus_multiplier_bp: param_bp(s1, 2)?,
                    shielded_shots,
                    sp_hit_milli: sp_milli(s1)?,
                },
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Sequence(vec![0]),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::WarArmor {
                    max_layers,
                    dr_bp: param_bp(sp, 2)?,
                    break_damage_max_hp_bp: param_bp(sp, 5)?,
                    break_delay_bp: param_u16_bp(sp, 1)?,
                    break_energy_ratio_bp: param_bp(sp, 4)?,
                    post_break_damage_max_hp_bp: param_bp(sp, 3)?,
                    scholar_death_buff: None,
                    choir_halo_bonus_layers: 0,
                },
                skills,
            }))
        }
        // 4012040 天谴歌队: War Armor 2 layers; enters battle in 战歌 Halo (+2 max War Armor layers to all other War Armor teammates while Choir has War Armor > 0);
        // Skill03 礼赞尼卡多利 re-enters Halo when not active & not enhanced by another Choir & >=1 teammate;
        // Skill02 投进柔软的火焰: Blast 300%/200% Imaginary (SP 10/10).
        "4012040" => {
            let s3 = find_skill("401204001")?; // 礼赞尼卡多利 params=[0.05, 2, 2]
            let s2 = find_skill("401204002")?; // 投进柔软的火焰 params=[3, 2], spHit=10
            let sp = find_skill("401204003")?; // 城邦守护者 params=[2, 0.3, 0.1, 0.1, 0.06, 0.3]
            let max_layers = u8::try_from(param_turns(sp, 0)?).unwrap_or(2);
            let bonus_layers = u8::try_from(param_turns(s3, 1)?).unwrap_or(2);
            let s2_sp = sp_milli(s2)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::ChoirHymn { bonus_layers },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Imaginary,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: s2_sp,
                        adjacent_sp_hit_milli: s2_sp,
                        on_hit: None,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Choir),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::WarArmor {
                    max_layers,
                    dr_bp: param_bp(sp, 2)?,
                    break_damage_max_hp_bp: param_bp(sp, 5)?,
                    break_delay_bp: param_u16_bp(sp, 1)?,
                    break_energy_ratio_bp: param_bp(sp, 4)?,
                    post_break_damage_max_hp_bp: param_bp(sp, 3)?,
                    scholar_death_buff: None,
                    choir_halo_bonus_layers: bonus_layers,
                },
                skills,
            }))
        }
        // 4022010 流星铁鹰: Turn 1 uses Skill01 划破夜空 (200% Wind Single, SP 5), which sets _ListenSkillUsed=1 on all Harpies;
        // subsequently uses Skill02 如流星闪耀 (grants 1 stack of FastAction/风行 to a living teammate without it, causing them to immediately act at turn end),
        // or Skill01 if no valid teammate exists.
        "4022010" => {
            let s1 = find_skill("402201001")?; // 划破夜空 params=[2], spHit=5
            let s2 = find_skill("402201002")?; // 如流星闪耀 params=[]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::HarpyFastAction,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Harpy),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::HarpySwiftMonitor,
                skills,
            }))
        }
        // 4033010 黑潮蚀魔 (Monster_XP_Elite01_02):
        // 2 actions/turn (OneMorePerTurn). Corrosion (50% transfer, 20% per hit target heal, +50% DMG on clear).
        // Skill01 凋敝岩流 (300% Physical Single, SP 10, Corrosion),
        // Skill02 腐败骤陨 (5-hit Bounce 240% Physical, SP 10, Corrosion),
        // Skill03 吞浊纳污 (absorb all party Corrosion -> +1 Charge stack per ally, max 3 -> Charge_Complete),
        // Skill04 堕化 (Charge_Enhance + disable OneMorePerTurn),
        // Skill05 浑流奔涌 (450% Physical AoE, SP 15, all allies lose 20% Max HP floor 1 + Corrosion if uncorroded; resets Charge & restores OneMorePerTurn),
        // Skill06 吞浊纳污 (fail when 0 corroded allies: self -30% DEF for 1 turn).
        "4033010" => {
            let s1 = find_skill("403301001")?; // 凋敝岩流 params=[3], spHit=10
            let s2 = find_skill("403301002")?; // 腐败骤陨 params=[2.4, 4], spHit=10
            let s3 = find_skill("403301003")?; // 吞浊纳污 params=[]
            let s4 = find_skill("403301004")?; // 堕化 params=[]
            let s5 = find_skill("403301005")?; // 浑流奔涌 params=[4.5, 0.2], spHit=15
            let sp = find_skill("403301006")?; // 浊染 params=[3, 0.5, 0.2, 0, 0.5]
            let s6 = find_skill("403301007")?; // 吞浊纳污(fail) params=[0.3, 1]
            let charge_max = u8::try_from(param_turns(sp, 0)?).unwrap_or(3);
            let extra_bounces = u8::try_from(param_turns(s2, 1)?).unwrap_or(4);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttackWithCorrosion {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BounceAttackWithCorrosion {
                        element: Element::Physical,
                        hit_multiplier_bp: param_bp(s2, 0)?,
                        total_hits: extra_bounces.saturating_add(1),
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::DevourerAbsorbCorrosion { charge_max },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::DevourerCharge,
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::DevourerSurge {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                        hp_loss_ratio_bp: param_bp(s5, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::DevourerSelfDefDown {
                        def_down_bp: param_bp(s6, 0)?,
                        turns: param_turns(s6, 1)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::BlackTideDevourer),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::BlackTideCorrosion {
                    transfer_ratio_bp: param_bp(sp, 1)?,
                    heal_per_target_bp: param_bp(sp, 2)?,
                    strongth_damage_bonus_bp: param_bp(sp, 4)?,
                },
                skills,
            }))
        }
        // 4033020 黑潮斗将 (Monster_W4_Claymore_01):
        // Corrosion (50% / 20% / +50%).
        // Skill01 慑敌怖军 (Blast 350%/300% Physical, SP 10/10, Corrosion),
        // Skill02 死斗绝命 (Duel highest-buff ally: 30% Max HP threshold, 50% DR from outsiders, +50% SPD to both, +20% DMG stack on attack, grants 1 extra action; Break or HP threshold depleted -> party +20% DMG 2t & reset AIFlag=1),
        // Skill03 力拔云石 (Single 400% Physical on Dueled target, SP 10, Corrosion),
        // Skill04 破心灭道 (3-hit AoE 500% Physical [25/25/50], SP 10, Corrosion, ends Duel).
        "4033020" => {
            const CLAYMORE_S4_SPLITS: [u16; 3] = [2_500, 2_500, 5_000];
            let s1 = find_skill("403302001")?; // 慑敌怖军 params=[3.5, 3], spHit=10
            let s2 = find_skill("403302002")?; // 死斗绝命 params=[0.3, 0.5, 0.5, 0.5, 0.2, 0.2]
            let s3 = find_skill("403302003")?; // 力拔云石 params=[4], spHit=10
            let s4 = find_skill("403302004")?; // 破心灭道 params=[5], spHit=10
            let sp = find_skill("403302005")?; // 末路既定 params=[0.5, 0.2, 0, 0.5]
            let s1_sp = sp_milli(s1)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SplitBlastWithCorrosion {
                        element: Element::Physical,
                        main_multiplier_bp: param_bp(s1, 0)?,
                        adjacent_multiplier_bp: param_bp(s1, 1)?,
                        hit_ratios_bp: [10_000, 0, 0, 0],
                        sp_hit_milli: s1_sp,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::ClaymoreDeadLock {
                        hp_ratio_bp: param_bp(s2, 0)?,
                        dr_bp: param_bp(s2, 1)?,
                        self_speed_bp: param_bp(s2, 2)?,
                        target_speed_bp: param_bp(s2, 3)?,
                        powerup_bp: param_bp(s2, 4)?,
                        win_bonus_bp: param_bp(s2, 5)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::ClaymoreDuelStrike {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::ClaymoreFinisher {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s4, 0)?,
                        hit_splits_bp: &CLAYMORE_S4_SPLITS,
                        sp_hit_milli: sp_milli(s4)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::BlackTideClaymore),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::BlackTideCorrosion {
                    transfer_ratio_bp: param_bp(sp, 0)?,
                    heal_per_target_bp: param_bp(sp, 1)?,
                    strongth_damage_bonus_bp: param_bp(sp, 3)?,
                },
                skills,
            }))
        }
        // 4033030 黑日狮鹫 (Monster_W4_Griffin_01):
        // 2 actions/turn (OneMorePerTurn). Corrosion (50% / 20% / +50%).
        // Skill01 黑光透射 (300% Wind AoE, SP 10, Corrosion),
        // Skill02 永夜颁示 (Summon up to 2x 4032050 Shadow Archers at 70% Max HP / 80% ATK, MuteSpeed, follow-up on Griffin attack, 12% Griffin Max HP loss on death),
        // Skill03 日蚀预言 (Charge Enhance + disable OneMorePerTurn; Break resets AIFlag=1 & restores OneMorePerTurn),
        // Skill04 热寂颂歌 (4-hit AoE 450% Wind [55/15/15/15], SP 10, hit 1 adds 100% of excess RallyHP * target MaxHP, clears all party Corrosion, restores OneMorePerTurn).
        "4033030" => {
            const GRIFFIN_S4_SPLITS: [u16; 4] = [5_500, 1_500, 1_500, 1_500];
            let s1 = find_skill("403303001")?; // 黑光透射 params=[3, 0.5, 0.2, 0, 0.5], spHit=10
            let s2 = find_skill("403303002")?; // 永夜颁示 params=[0.7, 0.8, 0.12]
            let s3 = find_skill("403303003")?; // 日蚀预言 params=[]
            let s4 = find_skill("403303004")?; // 热寂颂歌 params=[4.5, 1], spHit=10
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::AllAttackWithCorrosion {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::GriffinSummonShadows {
                        count: 2,
                        hp_ratio_bp: param_bp(s2, 0)?,
                        atk_ratio_bp: param_bp(s2, 1)?,
                        death_hp_loss_bp: param_bp(s2, 2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::GriffinEclipseCharge,
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::GriffinHeatDeath {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s4, 0)?,
                        hit_splits_bp: &GRIFFIN_S4_SPLITS,
                        sp_hit_milli: sp_milli(s4)?,
                        rally_detonate_ratio_bp: param_bp(s4, 1)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::BlackSunGriffin),
                actions_per_turn: 2,
                summon_specs: vec![
                    "4032050".to_string(),
                    "4032050".to_string(),
                    "4032050".to_string(),
                    "4032050".to_string(),
                ],
                passive: EnemyPassiveKind::BlackTideCorrosion {
                    transfer_ratio_bp: param_bp(s1, 1)?,
                    heal_per_target_bp: param_bp(s1, 2)?,
                    strongth_damage_bonus_bp: param_bp(s1, 4)?,
                },
                skills,
            }))
        }
        // 4053020 飓风大母 (Monster_W4_Unicorn_01):
        // 2 actions/turn (OneMorePerTurn). Passive 请泊舟暂歇 (4 hits -> 100% action advance).
        // Skill01 唾弃深渊的黑 (350% Quantum Single, SP 10),
        // Skill02 啼哭落在岸上 (300%/300% Quantum Blast, SP 10/10),
        // Skill03 风雨雷的妊娠 (Gestation: SummonCount=4, -30% incoming direct DMG, disable OneMorePerTurn),
        // Skill04 雨自初生便落坠 (5-hit AoE 420% Quantum [20/20/20/20/20], SP 10),
        // Skill05 洪潮浪的分娩 (summon up to 2 weakened 4052020 at 50% HP / -30% DEF / 0.25 DelayRatio, lose 5% Max HP; when SummonCount==0 -> UltraReady Toughness Lock + AIFlag=6 if any 4052020 lives, else AIFlag=1 + restore OneMorePerTurn; Break during Gestation summons all remaining weakened 4052020).
        "4053020" => {
            let s1 = find_skill("405302001")?; // 唾弃深渊的黑 params=[3.5], spHit=10
            let s2 = find_skill("405302002")?; // 啼哭落在岸上 params=[3], spHit=10
            let s3 = find_skill("405302003")?; // 风雨雷的妊娠 params=[0.25, 0.5, 0.1, 4, 0.05, 0.3, 0.3]
            let s4 = find_skill("405302004")?; // 雨自初生便落坠 params=[4.2], spHit=10
            let s5 = find_skill("405302005")?; // 洪潮浪的分娩 params=[]
            let p1 = find_skill("405302006")?; // 请泊舟暂歇 params=[4, 2]
            let hit_threshold = u8::try_from(param_turns(p1, 0)?).unwrap_or(4);
            let summon_per_cast = u8::try_from(param_turns(p1, 1)?).unwrap_or(2);
            let total_summon_count = u8::try_from(param_turns(s3, 3)?).unwrap_or(4);
            let weak_delay_bp = param_bp(s3, 0)?;
            let weak_hp_ratio_bp = param_bp(s3, 1)?;
            let self_hp_loss_bp = param_bp(s3, 4)?;
            let gestation_dr_bp = param_bp(s3, 5)?;
            let weak_def_down_bp = param_bp(s3, 6)?;
            let s2_mult = param_bp(s2, 0)?;
            let s2_sp = sp_milli(s2)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Quantum,
                        main_multiplier_bp: s2_mult,
                        adjacent_multiplier_bp: s2_mult,
                        sp_hit_milli: s2_sp,
                        adjacent_sp_hit_milli: s2_sp,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::UnicornGestation {
                        summon_count: total_summon_count,
                        dr_bp: gestation_dr_bp,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SplitAllAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s4, 0)?,
                        hit_count: 5,
                        per_hit_split_bp: 2_000,
                        final_hit_split_bp: 2_000,
                        sp_hit_milli: sp_milli(s4)?,
                        end_turn: false,
                        clear_enhanced_after: false,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::UnicornParturition {
                        summon_per_cast,
                        weak_hp_ratio_bp,
                        weak_def_down_bp,
                        weak_delay_bp,
                        self_hp_loss_bp,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::HurricaneMother),
                actions_per_turn: 2,
                summon_specs: vec![
                    "4052020".to_string(),
                    "4052020".to_string(),
                    "4052020".to_string(),
                    "4052020".to_string(),
                ],
                passive: EnemyPassiveKind::HurricaneMother {
                    hit_threshold,
                    weak_hp_ratio_bp,
                    weak_def_down_bp,
                    weak_delay_bp,
                    self_hp_loss_bp,
                },
                skills,
            }))
        }
        // 5013010 摇滚狂徒 (Monster_W4_Claymore_02)
        "5013010" => {
            let s1 = find_skill("501301001")?; // 左扫弦！: params=[2.8], sp=10
            let s2 = find_skill("501301002")?; // 右扫弦！: params=[2.8], sp=10
            let s3 = find_skill("501301003")?; // 演出彩排: params=[6, 10, 0.4, 2]
            let s4 = find_skill("501301004")?; // 摇滚时刻！: params=[5], sp=20
            let s5 = find_skill("501301005")?; // 燥起来吧！: params=[0.5, 0.5, 2, 1, 1, 0.1, 120, 10]
            let ff_toughness = u16::try_from(param_turns(s5, 6)? / 3).map_err(|_| {
                BattleError::InvalidInput("enemy 5013010 friendly fire toughness overflow".into())
            })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::RockRebelSweep {
                        from_right: false,
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::RockRebelSweep {
                        from_right: true,
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::RockRebelCharge,
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::RockRebelFinale {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::RockRebelHypeUp {
                        speed_ratio_bp: param_bp(s5, 0)?,
                        speed_turns: param_turns(s5, 4)?,
                        friendly_fire_max_hp_bp: param_bp(s5, 5)?,
                        friendly_fire_toughness: ff_toughness,
                        stun_chance_bp: param_bp(s5, 1)?,
                        stun_max_targets: param_turns(s5, 2)? as usize,
                        stun_turns: param_turns(s5, 3)?,
                        punchline_gain: param_turns(s5, 7)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::RockRebel),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::RockRebelElation {
                    charge_punchline: param_turns(s3, 1)?,
                    charge_vuln_bp: param_bp(s3, 2)?,
                    charge_vuln_turns: param_turns(s3, 3)?,
                },
                skills,
            }))
        }
        // 5013030 画板孔雀 (Monster_W5_Peacock_00)
        "5013030" => {
            let s1 = find_skill("501303001")?; // 妙手: params=[2], sp=15
            let s3 = find_skill("501303002")?; // 扫色: params=[2], sp=15
            let s4 = find_skill("501303003")?; // 挥舞斑斓: params=[2.5], sp=10
            let s5 = find_skill("501303004")?; // 调色盘溃流: params=[2], sp=10
            let sp = find_skill("501303005")?; // 色相溢出: params=[0.4, 0.6, 1, 0.03, 0.5, 1, 2, 5]
            let all_res_bonus_bp = i16::try_from(param_bp(sp, 0)?).map_err(|_| {
                BattleError::InvalidInput("enemy 5013030 all_res_bonus overflow".into())
            })?;
            let color_res_down_bp = i16::try_from(param_bp(sp, 1)?).map_err(|_| {
                BattleError::InvalidInput("enemy 5013030 color_res_down overflow".into())
            })?;
            let elation_extra_pigments = u8::try_from(param_turns(sp, 6)?).map_err(|_| {
                BattleError::InvalidInput("enemy 5013030 elation_extra_pigments overflow".into())
            })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::PeacockSweepColor {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::PeacockWaveColor {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::PeacockOverflowColor {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::PalettePeacock),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::PalettePeacock {
                    all_res_bonus_bp,
                    color_res_down_bp,
                    color_extra_multiplier_bp: param_bp(sp, 2)?,
                    color_break_max_hp_bp: param_bp(sp, 3)?,
                    color_diff_dmg_bonus_bp: param_bp(sp, 4)?,
                    elation_extra_pigments,
                    punchline_per_max_color: param_turns(sp, 7)?,
                },
                skills,
            }))
        }
        // 5013040-5013070 破晓战队 (苍翼/赤焰/曙光/灰烬) (Monster_W5_Ranger_00..03)
        "5013040" | "5013050" | "5013060" | "5013070" => {
            let own_element = match raw.id.as_str() {
                "5013040" => Element::Quantum,
                "5013050" => Element::Fire,
                "5013060" => Element::Imaginary,
                _ => Element::Physical,
            };
            let s1_id = format!("{}01", raw.id);
            let s2_id = format!("{}02", raw.id);
            let s3_id = format!("{}03", raw.id);
            let s4_id = format!("{}04", raw.id);
            let s5_id = format!("{}05", raw.id);
            let s1 = find_skill(&s1_id)?; // 破晓战刃: params=[4], sp=10
            let s2 = find_skill(&s2_id)?; // 破晓飞轮: params=[6, 3, ...], sp=5, 5 hits (17.5%x4 + 30%)
            let s3 = find_skill(&s3_id)?; // 破晓意志: params=[7, 1]
            let s4 = find_skill(&s4_id)?; // 破晓剑影舞: params=[8], sp=10, 10 hits (5%x9 + 55%)
            let s5 = find_skill(&s5_id)?; // 破晓退散: params=[0.3, 0.4, 2]
            let max_charge = u8::try_from(param_turns(s3, 0)?).map_err(|_| {
                BattleError::InvalidInput(format!("enemy {} max_charge overflow", raw.id))
            })?;
            let hit_charge = u8::try_from(param_turns(s3, 1)?).map_err(|_| {
                BattleError::InvalidInput(format!("enemy {} hit_charge overflow", raw.id))
            })?;
            let res_down_bp = i16::try_from(param_bp(s5, 1)?).map_err(|_| {
                BattleError::InvalidInput(format!("enemy {} res_down_bp overflow", raw.id))
            })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: own_element,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SplitBlastFiveAttack {
                        element: own_element,
                        splits_bp: [1_750, 1_750, 1_750, 1_750, 3_000],
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: sp_milli(s2)?,
                        adjacent_sp_hit_milli: sp_milli(s2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::DawnRangerShield,
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SplitSingleTailAttack {
                        element: own_element,
                        hit_count: 10,
                        per_hit_split_bp: 500,
                        final_hit_split_bp: 5_500,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::DawnRangerRetreat {
                        own_element,
                        vuln_bp: param_bp(s5, 0)?,
                        res_down_bp,
                        turns: param_turns(s5, 2)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::DawnRanger),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::DawnRanger {
                    own_element,
                    max_charge,
                    hit_charge,
                },
                skills,
            }))
        }
        // 5023010 乐变化天人 (Monster_XP_Elite02_03): 2 actions/turn (OneMorePerTurn).
        // Skill01 狂喜吐息 (350% Wind Single, SP 10); Skill02 欢乐笑语 (4-hit Wind Bounce 300%, SP 5, 50% ElationControl/极乐 + teammate assist 35%);
        // Skill03 笑蕾 (Charge, ends turn); Skill04 极乐螺旋 (500% Wind AoE, SP 10, removes ElationControl -> 30% delay + -1 SP);
        // PassiveSkill01 邪愿裂变: LV1 splits on death into 2x 5023011 (85% HP, 85.7% toughness, delays 0.4/1.2) +5 Punchline;
        // LV2 splits on death into 2x 5023012 (66% HP, 57.1% toughness, delays 0.4/1.2) +5 Punchline.
        "5023010" => {
            let s1 = find_skill("502301001")?; // 狂喜吐息 params=[3.5], spHit=10
            let s2 = find_skill("502301002")?; // 欢乐笑语 params=[3, 0.5, 0.35, 0.7], spHit=5
            let s3 = find_skill("502301003")?; // 笑蕾 params=[]
            let s4 = find_skill("502301004")?; // 极乐螺旋 params=[5, 0.3, 1], spHit=10
            let sp = find_skill("502301005")?; // 邪愿裂变 params=[0.85, 0.4, 1.2, 0.66, 0.4, 1.2, 5, 0.857, 0.571]
            let sp_drain = u8::try_from(param_turns(s4, 2)?)
                .map_err(|_| BattleError::InvalidInput("enemy 5023010 sp_drain overflow".into()))?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::XpEliteBounce {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        elation_chance_bp: param_bp(s2, 1)?,
                        assist_ratio_bp: param_bp(s2, 2)?,
                        basic_sp_chance_bp: param_bp(s2, 3)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::XpEliteCharge,
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::XpEliteSpiral {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                        elation_delay_bp: param_u16_bp(s4, 1)?,
                        sp_drain,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::XpElite0203),
                actions_per_turn: 2,
                summon_specs: vec![
                    "5023011".into(),
                    "5023011".into(),
                    "5023012".into(),
                    "5023012".into(),
                    "5023012".into(),
                    "5023012".into(),
                ],
                passive: EnemyPassiveKind::XpEliteSplit {
                    lv1_hp_ratio_bp: param_bp(sp, 0)?,
                    lv1_delays_bp: [param_bp(sp, 1)?, param_bp(sp, 2)?],
                    lv2_hp_ratio_bp: param_bp(sp, 3)?,
                    lv2_delays_bp: [param_bp(sp, 4)?, param_bp(sp, 5)?],
                    punchline_gain: param_turns(sp, 6)?,
                    lv1_stance_ratio_bp: param_bp(sp, 7)?,
                    lv2_stance_ratio_bp: param_bp(sp, 8)?,
                    stage: 1,
                },
                skills,
            }))
        }
        // 5023020 吞神子嗣 (Monster_W5_Eater_00): 2 actions/turn (OneMorePerTurn).
        // Skill01 暴食祭 (200% Fire Single, 2 hits [0.3, 0.7], SP 10, 80% DEF -20% 1t);
        // Skill02 生贽的饱食 (Devours 1 non-servant ally: 50% DirtyHP cap, steals min(100% BaseATK, 1000) ATK, 6-hit counter, +50% self ATK);
        // Skill04 群兽的飨宴 (240% Fire AoE, 8 hits [0.125; 8], SP 5);
        // Passive 神圣反刍 & 赎愆祭: each hit restores 1/6 DirtyHP & stolen ATK; at 0 hits / Break / Death grants attacker +50% stolen ATK for 3t.
        "5023020" => {
            let s1 = find_skill("502302001")?; // 暴食祭 params=[2, 0.8, 0.2, 1], spHit=10
            let s2 = find_skill("502302002")?; // 生贽的饱食 params=[0.5, 1, 1000, 6, 0.5]
            let s3 = find_skill("502302003")?; // 赎愆祭 params=[0.5, 3]
            let s4 = find_skill("502302004")?; // 群兽的飨宴 params=[2.4], spHit=5
            let max_count = u8::try_from(param_turns(s2, 3)?).map_err(|_| {
                BattleError::InvalidInput("enemy 5023020 max_count overflow".into())
            })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::W5EaterBite {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s1, 0)?,
                        hit_splits_bp: [3_000, 7_000],
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: Some(EnemyOnHit::Debuff {
                            kind: EnemyDebuffKind::DefenseDown,
                            base_chance_bp: param_bp(s1, 1)?,
                            magnitude_bp: param_bp(s1, 2)?,
                            turns: param_turns(s1, 3)?,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::W5EaterDevour {
                        dirty_hp_ratio_bp: param_bp(s2, 0)?,
                        steal_atk_ratio_bp: param_bp(s2, 1)?,
                        steal_atk_cap: param_turns(s2, 2)?,
                        max_count,
                        self_atk_buff_bp: param_bp(s2, 4)?,
                        return_atk_ratio_bp: param_bp(s3, 0)?,
                        return_atk_turns: param_turns(s3, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::W5EaterFeast {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s4, 0)?,
                        hits: 8,
                        sp_hit_milli: sp_milli(s4)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::W5Eater),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::W5EaterRumination,
                skills,
            }))
        }
        // 5033010 渊兽原体 (Monster_W5_Snakeman_00): 2 actions/turn (OneMorePerTurn).
        // AIFlag 1: Skill02 饥饿的吐息 (350%/350% Wind Blast, 8 hits [0.125; 8], SP 10, 200% Fossil01/兽毒: 75% Fatigue + Ultra disable, 2t);
        // AIFlag 2: Skill03 拟态发光诱饵 (Charge);
        // AIFlag 3: Skill04 原初的圣餐 (400% Wind AoE, 5 hits [0.2; 5], SP 10, upgrades Fossil01 -> Fossil02/麻痹: 1t Hard Control + -30 Energy);
        // AIFlag 4: Skill01 截击捕食行为 (240% Wind AoE, 1 hit, SP 5).
        // Break resets AIFlag=1, clears Charge, and removes Fossil01 from all allies with 100% action advance.
        "5033010" => {
            let s1 = find_skill("503301001")?; // 截击捕食行为 params=[2.4], spHit=5
            let s2 = find_skill("503301002")?; // 饥饿的吐息 params=[3.5, 2, 0.75, 2], spHit=10
            let s3 = find_skill("503301003")?; // 拟态发光诱饵 params=[]
            let s4 = find_skill("503301004")?; // 原初的圣餐 params=[1, 4, 30], spHit=10
            let s2_mult = param_bp(s2, 0)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::W5SnakemanBreath {
                        element: Element::Wind,
                        main_multiplier_bp: s2_mult,
                        adjacent_multiplier_bp: s2_mult,
                        hits: 8,
                        sp_hit_milli: sp_milli(s2)?,
                        fossil_chance_bp: param_bp(s2, 1)?,
                        fatigue_bp: param_bp(s2, 2)?,
                        fossil_turns: param_turns(s2, 3)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::W5SnakemanCharge,
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::W5SnakemanCommunion {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s4, 1)?,
                        hits: 5,
                        sp_hit_milli: sp_milli(s4)?,
                        paralyze_turns: param_turns(s4, 0)?,
                        energy_drain_milli: param_turns(s4, 2)?.saturating_mul(1_000),
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::W5Snakeman),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::W5SnakemanBreakCleanse,
                skills,
            }))
        }
        // 8033020 「灯塔」 (Monster_W4_Claymore_04): 2 actions/turn (OneMorePerTurn), summons up to 4x 8032040 千星戍卫.
        // Skill01 光辉扫击 (200%/100% Physical Blast, SP 15);
        // Skill02 正道战线 (Summons 8032040 up to 5 enemies, DelayRatios [0, 0.2, 0.6, 1.0]);
        // Skill03 不屈正义 (Charge: 12 Honor/众愿 layers, Protect_Weakness + Enhanced 5%/layer DR on all enemies);
        // Skill04 除恶务尽 (5-hit [0.2; 5] Physical AoE 360% * (1 + 20% * Honor), SP 15, 50% ally delay, clears Charge/Honor/Enhanced);
        // Passive 指引航向: player attacks on Beacon -1 Honor, enemy attacks on players +1 Honor (cap 12); at 0 Honor dispels control,
        // resets AIFlag=1, delays self 50%, clears Charge/Enhanced/Protect_Weakness, and applies +100% Vulnerability (2t) to all enemies.
        "8033020" => {
            let s1 = find_skill("803302001")?; // 光辉扫击 params=[2, 1], spHit=15
            let s2 = find_skill("803302002")?; // 正道战线 params=[0, 0.2, 0.6, 1]
            let s3 = find_skill("803302003")?; // 不屈正义 params=[12, 1]
            let s4 = find_skill("803302004")?; // 除恶务尽 params=[3.6, 0.2, 0.5], spHit=15
            let sp = find_skill("803302005")?; // 指引航向 params=[0.05, 0, 1, 2, 0.5]
            let honor_layers = u8::try_from(param_turns(s3, 0)?).map_err(|_| {
                BattleError::InvalidInput("enemy 8033020 honor_layers overflow".into())
            })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Physical,
                        main_multiplier_bp: param_bp(s1, 0)?,
                        adjacent_multiplier_bp: param_bp(s1, 1)?,
                        sp_hit_milli: sp_milli(s1)?,
                        adjacent_sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::W4ClaymoreSummon {
                        delay_ratios_bp: [
                            param_bp(s2, 0)?,
                            param_bp(s2, 1)?,
                            param_bp(s2, 2)?,
                            param_bp(s2, 3)?,
                        ],
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::W4ClaymoreCharge { honor_layers },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::W4ClaymoreAnnihilate {
                        element: Element::Physical,
                        base_multiplier_bp: param_bp(s4, 0)?,
                        per_honor_bonus_bp: param_bp(s4, 1)?,
                        hits: 5,
                        sp_hit_milli: sp_milli(s4)?,
                        delay_bp: param_u16_bp(s4, 2)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::W4Claymore04),
                actions_per_turn: 2,
                summon_specs: vec![
                    "8032040".into(),
                    "8032040".into(),
                    "8032040".into(),
                    "8032040".into(),
                ],
                passive: EnemyPassiveKind::W4ClaymoreBeacon {
                    dr_per_layer_bp: param_bp(sp, 0)?,
                    defeated_vuln_bp: param_bp(sp, 2)?,
                    defeated_turns: param_turns(sp, 3)?,
                    self_delay_bp: param_u16_bp(sp, 4)?,
                },
                skills,
            }))
        }
        // 4013010 天谴先锋: 2 actions/turn, War Armor 6 layers (-10% DMG taken; break deals 15% Max HP Imaginary,
        // 20% delay, +15% Max Energy to breaker; +3% Max HP Imaginary per hit while broken; restores at turn end).
        // Skill01 从天帷斩向黎明 (left-3 formation blast 280% Imaginary, SP 10); Skill02 从黎明杀往天帷 (right-3 formation blast 280% Imaginary, SP 10);
        // Skill03 像威猛暴怒的雄狮 (Charge, ends OneMorePerTurn, interrupted by Break);
        // Skill04 在滔滔血海中沉溺 (Shared AoE Imaginary (1200% + 400%*sacrificed)/targets, SP 20, Vulnerability 120%/targets for 2t, sacrifices up to 2 summoned 4012010, restores OneMorePerTurn);
        // Skill05 快从坟墓中苏生 (Summons up to 2x 4012010 天谴斗士 when <=3 enemies, 1 when 4).
        "4013010" => {
            let s1 = find_skill("401301001")?; // 从天帷斩向黎明 params=[2.8], spHit=10
            let s2 = find_skill("401301002")?; // 从黎明杀往天帷 params=[2.8], spHit=10
            let s3 = find_skill("401301003")?; // 像威猛暴怒的雄狮 params=[]
            let s4 = find_skill("401301004")?; // 在滔滔血海中沉溺 params=[12, 1.2, 4, 2], spHit=20
            let s5 = find_skill("401301005")?; // 快从坟墓中苏生 params=[]
            let sp = find_skill("401301006")?; // 城邦守护者 params=[6, 0.2, 0.1, 0.03, 0.15, 0.15]
            let max_layers = u8::try_from(param_turns(sp, 0)?).unwrap_or(6);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::FormationBlast {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        from_right: false,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::FormationBlast {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        from_right: true,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::ClaymoreEnterCharge,
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::ClaymoreSharedBloodbath {
                        element: Element::Imaginary,
                        base_total_multiplier_bp: param_bp(s4, 0)?,
                        per_summon_multiplier_bp: param_bp(s4, 2)?,
                        max_sacrificed_summons: 2,
                        vuln_total_bp: param_bp(s4, 1)?,
                        vuln_turns: param_turns(s4, 3)?,
                        sp_hit_milli: sp_milli(s4)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::SummonClaymoreSoldiers,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::StrifeClaymore),
                actions_per_turn: 2,
                summon_specs: vec!["4012010".into(), "4012010".into()],
                passive: EnemyPassiveKind::WarArmor {
                    max_layers,
                    dr_bp: param_bp(sp, 2)?,
                    break_damage_max_hp_bp: param_bp(sp, 5)?,
                    break_delay_bp: param_u16_bp(sp, 1)?,
                    break_energy_ratio_bp: param_bp(sp, 4)?,
                    post_break_damage_max_hp_bp: param_bp(sp, 3)?,
                    scholar_death_buff: None,
                    choir_halo_bonus_layers: 0,
                },
                skills,
            }))
        }
        // 4023010 正阳狮鹫: 2 actions/turn, initialDelayRatio 0.5.
        // Skill01 穿透黑暗 (300% Fire Single, SP 5);
        // Skill02 降示黎明 (kills own summons, summons up to 4x 4022010 流星铁鹰 with delays 0.5/0.8/1.1/1.5, sweeps up to 3 leftmost allies 260% Fire SP 10 + Sun Mark);
        // Skill03 点亮未来 (locks 1 random Sun-marked ally or random ally, Charge, ends OneMorePerTurn);
        // Skill04 赞美艾格勒 (4-hit 25%x4 Blast 400%/300% Fire SP 20 on locked target + Sun Mark, restores OneMorePerTurn).
        // Passive: Sun Mark (2 stacks -> -40 Energy + 150% Fire; Sun+Moon -> 25% Max HP True DMG + -40 Energy + 120% Entangle 1t 40% delay 100% Quantum; dispelled on enemy kill).
        "4023010" => {
            let s1 = find_skill("402301001")?; // 穿透黑暗 params=[3], spHit=5
            let s2 = find_skill("402301002")?; // 降示黎明 params=[2.6, 0.5, 0.8, 1.1, 1.5], spHit=10
            let s3 = find_skill("402301003")?; // 点亮未来 params=[]
            let s4 = find_skill("402301004")?; // 赞美艾格勒 params=[4, 3], spHit=20
            let p1 = find_skill("402301005")?; // PassiveSkill01 params=[40, 1.5, 0.25]
            let p2 = find_skill("402301006")?; // PassiveSkill02 params=[1.2, 1, 0.4, 1, 1.5]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::GriffinDawnSweep {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        summon_delays_bp: [
                            param_bp(s2, 1)?,
                            param_bp(s2, 2)?,
                            param_bp(s2, 3)?,
                            param_bp(s2, 4)?,
                        ],
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::GriffinLockTarget,
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::GriffinPraiseAquila {
                        element: Element::Fire,
                        main_multiplier_bp: param_bp(s4, 0)?,
                        adjacent_multiplier_bp: param_bp(s4, 1)?,
                        sp_hit_milli: sp_milli(s4)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::SunGriffin),
                actions_per_turn: 2,
                summon_specs: vec![
                    "4022010".into(),
                    "4022010".into(),
                    "4022010".into(),
                    "4022010".into(),
                ],
                passive: EnemyPassiveKind::SunGriffinMark {
                    sp_cost_milli: param_turns(p1, 0)? * 1_000,
                    sun_detonate_bp: param_bp(p1, 1)?,
                    mix_lose_hp_bp: param_bp(p1, 2)?,
                    entangle_chance_bp: param_bp(p2, 0)?,
                    entangle_turns: param_turns(p2, 1)?,
                    entangle_delay_bp: param_u16_bp(p2, 2)?,
                    entangle_dot_bp: param_u16_bp(p2, 3)?,
                },
                skills,
            }))
        }
        // 4023020 月夜天马: 2 actions/turn.
        // Skill01 创造月光 (300% Quantum Single, SP 5);
        // Skill02 三倍下弦月 (sweeps up to 3 rightmost allies 260% Quantum SP 10 + Moon Mark);
        // Skill03 两倍上弦月 (locks up to 2 allies prioritizing Moon-marked, Charge, ends OneMorePerTurn);
        // Skill04 六倍满月 (450% Quantum split across 6 hits on locked targets: 3x 1/3 each for 2 targets, 6x 1/6 for 1 target, SP 20 + Moon Mark, restores OneMorePerTurn).
        // Passive: Moon Mark (2 stacks -> 150% Quantum + 120% Entangle 1t 40% delay 100% Quantum; Sun+Moon -> Mixed detonation; dispelled when marked ally casts Ultimate).
        "4023020" => {
            let s1 = find_skill("402302001")?; // 创造月光 params=[3], spHit=5
            let s2 = find_skill("402302002")?; // 三倍下弦月 params=[2.6], spHit=10
            let s3 = find_skill("402302003")?; // 两倍上弦月 params=[]
            let s4 = find_skill("402302004")?; // 六倍满月 params=[4.5], spHit=20
            let p1 = find_skill("402302005")?; // PassiveSkill01 params=[40, 1.5, 0.25]
            let p2 = find_skill("402302006")?; // PassiveSkill02 params=[1.2, 1, 0.4, 1, 1.5]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::UnicornCrescentSweep {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::UnicornLockTargets,
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::UnicornFullMoon {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::MoonUnicorn),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::MoonUnicornMark {
                    sp_cost_milli: param_turns(p1, 0)? * 1_000,
                    mix_lose_hp_bp: param_bp(p1, 2)?,
                    entangle_chance_bp: param_bp(p2, 0)?,
                    entangle_turns: param_turns(p2, 1)?,
                    entangle_delay_bp: param_u16_bp(p2, 2)?,
                    entangle_dot_bp: param_u16_bp(p2, 3)?,
                    moon_detonate_bp: param_bp(p2, 4)?,
                },
                skills,
            }))
        }
        // 4053010 波涛夫人: 2 actions/turn.
        // Skill01 摆袖醉意袭人 (Blast 250%/150% Ice, SP 10/10);
        // Skill02 蜜酿泼洒如星 (AoE 200% Ice, SP 10, 100% DEF -15% & All-RES -15% for 2t);
        // Skill03 高歌邀客入席 (Summons up to 2x 4052010 浪花侍女 with 0.25 delay);
        // Skill04 聆听海的礼赠 (Charge + BattleEvent 20020 countdown: reduces Wave Berth hit threshold by 1 and converts 70% of direct DMG taken by Wave Berth enemies into 2-turn Intoxication DoT);
        // Skill05 波涛与你相拥 (AoE 250% Ice, SP 10, converts 50% of DMG dealt into 2-turn Intoxication DoT on allies, cleansed at full HP).
        // Passive01 请泊舟暂歇: after 5 hits (4 during Skill04), advances action 100%.
        "4053010" => {
            let s1 = find_skill("405301001")?; // 摆袖醉意袭人 params=[2.5, 1.5], spHit=10
            let s2 = find_skill("405301002")?; // 蜜酿泼洒如星 params=[2, 1, 0.15, 2, 0.15], spHit=10
            let s3 = find_skill("405301003")?; // 高歌邀客入席 params=[0.25]
            let s4 = find_skill("405301004")?; // 聆听海的礼赠 params=[1, 0.7]
            let s5 = find_skill("405301005")?; // 波涛与你相拥 params=[2.5, 0.5], spHit=10
            let p1 = find_skill("405301006")?; // 请泊舟暂歇 params=[5]
            let p2 = find_skill("405301007")?; // PassiveSkill02 params=[2, 0.5]
            let s1_sp = sp_milli(s1)?;
            let summon_delay_bp = param_bp(s3, 0)?;
            let threshold_reduction = u8::try_from(param_turns(s4, 0)?).unwrap_or(1);
            let hit_threshold = u8::try_from(param_turns(p1, 0)?).unwrap_or(5);
            let virus_turns = param_turns(p2, 0)?;
            let virus_trigger_ratio_bp = param_bp(p2, 1)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Ice,
                        main_multiplier_bp: param_bp(s1, 0)?,
                        adjacent_multiplier_bp: param_bp(s1, 1)?,
                        sp_hit_milli: s1_sp,
                        adjacent_sp_hit_milli: s1_sp,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::MantaDefResDownAll {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        chance_bp: param_bp(s2, 1)?,
                        def_down_bp: param_bp(s2, 2)?,
                        all_res_down_bp: param_bp(s2, 4)?,
                        turns: param_turns(s2, 3)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SummonAllies {
                        count: 2,
                        grant_extra_action: false,
                        inherit_current_hp: false,
                        delay_ratios_bp: [summon_delay_bp, summon_delay_bp],
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::MantaSeaGift {
                        threshold_reduction,
                        transfer_ratio_bp: param_bp(s4, 1)?,
                        virus_turns,
                        virus_trigger_ratio_bp,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::MantaWaveEmbrace {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                        transfer_ratio_bp: param_bp(s5, 1)?,
                        virus_turns,
                        virus_trigger_ratio_bp,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::LadyOfCrashingWaves),
                actions_per_turn: 2,
                summon_specs: vec!["4052010".into(), "4052010".into()],
                passive: EnemyPassiveKind::LadyOfCrashingWaves {
                    hit_threshold,
                    enhanced_threshold_reduction: threshold_reduction,
                    virus_turns,
                    virus_trigger_ratio_bp,
                },
                skills,
            }))
        }
        // 4063010 金血忆灵•翼蛇形: 2 actions/turn.
        // Skill01 罪血鞭笞 (350% Imaginary Single, SP 10);
        // Skill02 罪血呛吐 (Blast 300%/250% Imaginary, SP 10/10);
        // Skill03 威慑警戒 (Charge 5 stacks, delayRatio 1.5, disables OneMorePerTurn; each unique ally attack per turn triggers Skill05 扭矩反打 AoE 150% Imaginary SP 5 + Corrosion and consumes 1 stack; 0 stacks or Break ends Charge);
        // Skill04 罪血涡旋 (7-hit [10%x6 + 40%] AoE Imaginary (350% + 200%*stacks), SP 10 + Corrosion, ends Charge & restores OneMorePerTurn).
        "4063010" => {
            let s1 = find_skill("406301001")?; // 罪血鞭笞 params=[3.5], spHit=10
            let s2 = find_skill("406301002")?; // 罪血呛吐 params=[3, 2.5], spHit=10
            let s3 = find_skill("406301003")?; // 威慑警戒 params=[5], delayRatio=1.5
            let s4 = find_skill("406301004")?; // 罪血涡旋 params=[3.5, 0.5, 0.2, 0.5, 2], spHit=10
            let s5 = find_skill("406301005")?; // 扭矩反打 params=[1.5, 0.5, 0.2, 0.5], spHit=5
            let s2_sp = sp_milli(s2)?;
            let charge_stacks = u8::try_from(param_turns(s3, 0)?).unwrap_or(5);
            let charge_delay_bp = scaled_u32(
                s3.delay_ratio.unwrap_or(1.5) * 10_000.0,
                "delay_ratio",
                &raw.id,
            )?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Imaginary,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: s2_sp,
                        adjacent_sp_hit_milli: s2_sp,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SerpentCoiledCharge {
                        stacks: charge_stacks,
                        delay_ratio_bp: charge_delay_bp,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SerpentSinbloodVortex {
                        element: Element::Imaginary,
                        base_multiplier_bp: param_bp(s4, 0)?,
                        per_stack_multiplier_bp: param_bp(s4, 4)?,
                        sp_hit_milli: sp_milli(s4)?,
                        corrosion_transfer_bp: param_bp(s4, 1)?,
                        corrosion_heal_bp: param_bp(s4, 2)?,
                        corrosion_strongth_bp: param_bp(s4, 3)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::GoldenBloodSerpent),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::GoldenBloodSerpent {
                    counter_multiplier_bp: param_bp(s5, 0)?,
                    counter_sp_hit_milli: sp_milli(s5)?,
                    corrosion_transfer_bp: param_bp(s5, 1)?,
                    corrosion_heal_bp: param_bp(s5, 2)?,
                    corrosion_strongth_bp: param_bp(s5, 3)?,
                },
                skills,
            }))
        }
        // 3012010 忆域迷因「何物藏于镜中」 (Monster_W3_TV_01)
        // Verified against Monster_W3_TV_01_AI.json & Monster_W3_TV_01_Ability.json:
        // Starts at AV 0 (PassiveSkill SetActionDelay=0), casts Skill01 镜像认同 (params=[0.1] elite chance)
        // to copy/transform while inheriting own base stats, then uses Skill02 (mimic attack); reverts on Break.
        "3012010" => {
            let s1 = find_skill("301201001")?;
            let s2 = find_skill("301201002")?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::MirrorMemeCopy {
                        elite_chance_bp: param_bp(s1, 0)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::MirrorMemeMimicAttack,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::MirrorMeme),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::MirrorMemeCopy,
                skills,
            }))
        }
        // 1004010 可可利亚 (Monster_W1_CocoliaP1_00) — 2-phase Boss + summons 1002011/1002012 (冰锋).
        // Verified against Monster_W1_CocoliaP1_00_AI.json & Monster_W1_CocoliaP1_00_Ability.json:
        // 2 actions/turn (OneMorePerTurn); Skill02/Skill03/Skill05 end turn.
        // Skill06 (100401001): 300% Ice Single, 7-hit [20,30,10,10,10,10,10]%, SP 10.
        // Skill02 (100401002): Summons 1002011 (delay 0) + 1002012 (delay 0.5), ends turn.
        // Skill03 (100401003): 500% Ice AoE, 3-hit [33,33,34]%, SP 20, clears Charge, ends turn.
        // Skill04 (100401004): 150% Ice Single, SP 10, 100% Frozen (2t, 150% ATK DoT).
        // Skill05 (100401005): Charge +25% DMG, ends turn.
        "1004010" => {
            let s6 = find_skill("100401001")?;
            let s2 = find_skill("100401002")?;
            let s3 = find_skill("100401003")?;
            let s4 = find_skill("100401004")?;
            let s5 = find_skill("100401005")?;
            let skills = vec![
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::CocoliaChillingSpikes {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::CocoliaSummonIceEdges,
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::CocoliaPunishment {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                        on_hit: Some(EnemyOnHit::Freeze {
                            base_chance_bp: 10_000,
                            damage_multiplier_bp: param_u16_bp(s4, 2)?,
                            turns: param_turns(s4, 1)?,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::CocoliaCharge {
                        damage_bonus_bp: param_bp(s5, 0)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Cocolia),
                actions_per_turn: 2,
                summon_specs: vec!["1002011".into(), "1002012".into()],
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 1004020 杰帕德 (Monster_W1_Gepard_00) — 2-phase Boss + summons 1002030 & 1002050.
        // Verified against Monster_W1_Gepard_00_AI.json & Monster_W1_Gepard_00_Ability.json:
        // 2 actions/turn (OneMorePerTurn); Skill04 ends turn.
        // Skill01 (100402001): 300% Ice Single, SP 10; Skill02 (100402002): 450% Ice Single, SP 15;
        // Skill03 (100402003): Barrier all other teammates; Skill04 (100402004): 350% Ice AoE, SP 15, ends turn;
        // Skill12 (100402005): Summon 1002030 / 2x 1002050 + Target Lock (2t).
        "1004020" => {
            let s1 = find_skill("100402001")?;
            let s2 = find_skill("100402002")?;
            let s3 = find_skill("100402003")?;
            let s4 = find_skill("100402004")?;
            let s12 = find_skill("100402005")?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::GepardBarrierAllTeammates,
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::GepardFrigidWaterfall {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                    },
                },
                EnemySkillPlan {
                    id: s12.id.clone(),
                    action: EnemySkillAction::GepardSummonAndLock {
                        lock_turns: param_turns(s12, 0)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Gepard),
                actions_per_turn: 2,
                summon_specs: vec!["1002030".into(), "1002050".into(), "1002050".into()],
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 1004030 布洛妮娅 (Monster_W1_Bronya_00) — 2-phase Boss + summons 1002040 & 1002050.
        // Verified against Monster_W1_Bronya_00_AI.json & Monster_W1_Bronya_00_Ability.json:
        // 2 actions/turn (OneMorePerTurn); Weakness Lock while any teammate is alive.
        // Skill01 (100403001): 300% Wind Single, SP 10; Skill02 (100403002): Cleanse + 100% Advance teammate;
        // Skill03 (100403003): Summon 1002040 + 1002050; Skill04 (100403004): 500% Wind Single, SP 15, +50% Delay.
        "1004030" => {
            let s1 = find_skill("100403001")?;
            let s2 = find_skill("100403002")?;
            let s3 = find_skill("100403003")?;
            let s4 = find_skill("100403004")?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BronyaRedeployTeammate,
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::BronyaSummonGuards,
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                        on_hit: Some(EnemyOnHit::ActionDelay {
                            base_chance_bp: 10_000,
                            delay_bp: param_u16_bp(s4, 1)?,
                        }),
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Bronya),
                actions_per_turn: 2,
                summon_specs: vec!["1002040".into(), "1002050".into()],
                passive: EnemyPassiveKind::BronyaWeaknessLock,
                skills,
            }))
        }
        // 1014010 史瓦罗 (Monster_W1_Svarog_00) — 2-phase Boss + summon 1012040 (辅助机械臂单元).
        // Verified against Monster_W1_Svarog_00_AI.json & Monster_W1_Svarog_00_Ability.json:
        // 2 actions/turn (OneMorePerTurn).
        // Skill01 (101401001): 300% Physical Single, SP 15;
        // Skill02 (101401002): 300% Physical Single, SP 15, +30% Action Delay;
        // Skill04 (101401004): 12 random hits x 20% Physical (SP 2 each) + 100% 30% DEF Down (2t) on all allies;
        // Skill07 (101401007): Summon 1012040 (Auxiliary Robot Arm) at delay 0.
        "1014010" => {
            let s1 = find_skill("101401001")?;
            let s2 = find_skill("101401002")?;
            let s4 = find_skill("101401004")?;
            let s7 = find_skill("101401007")?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: Some(EnemyOnHit::ActionDelay {
                            base_chance_bp: 10_000,
                            delay_bp: param_u16_bp(s2, 1)?,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SvarogBombardment {
                        element: Element::Physical,
                        hit_count: 12,
                        per_hit_multiplier_bp: param_bp(s4, 0)?,
                        per_hit_sp_milli: sp_milli(s4)?,
                        def_down_chance_bp: 10_000,
                        def_down_bp: param_bp(s4, 1)?,
                        def_down_turns: param_turns(s4, 2)?,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::SvarogSummonArm,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::Svarog),
                actions_per_turn: 2,
                summon_specs: vec!["1012040".into()],
                passive: EnemyPassiveKind::None,
                skills,
            }))
        }
        // 2004010 「星核猎手」卡芙卡: 2-phase Boss, 2 actions/turn (OneMorePerTurn).
        // Verified against Monster_W2_Kafka_00_AI.json & Monster_W2_Kafka_00_Ability.json:
        // Skill01 夜间喧嚣不止 (200401001): 2x50% Thunder Single (250% total, SP 10) + detonates Shock + 100% Shock (75% ATK, 3t).
        // Skill02 月光摩挲连绵 (200401002): 3-hit Blast Thunder (300%/200%, SP 10), prioritizes Shocked target, spreads Shock & detonates.
        // Skill03 缄默厉声嘲笑 (200401003): AoE Thunder (250%, SP 15) + detonates Shock on all allies.
        // Skill05 言灵 (200401004): 120% Dominated (2t, 200% ATK ally-on-ally Basic) + 100% Action Advance, SP 15.
        // Skill06 残酷 (200401006): Pursuit FUA (100% Thunder 6-hit, SP 10 + Shock detonation, 1/turn).
        "2004010" => {
            let s1 = find_skill("200401001")?; // params=[2.5, 1, 3, 0.75], spHit=10
            let s2 = find_skill("200401002")?; // params=[3, 2], spHit=10
            let s3 = find_skill("200401003")?; // params=[2.5], spHit=15
            let s5 = find_skill("200401004")?; // params=[2, 2, 1.5, 0.5, 1.2], spHit=15
            let s6 = find_skill("200401006")?; // params=[1, 1], spHit=10
            let shock_dot_bp = u16::try_from(param_bp(s1, 3)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2004010 shock dot overflow".into())
            })?;
            let shock_turns = param_u32(s1, 2)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::KafkaSingleShock {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        shock_chance_bp: param_bp(s1, 1)?,
                        shock_turns,
                        shock_dot_bp,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::KafkaBlastShockSpread {
                        element: Element::Thunder,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: sp_milli(s2)?,
                        shock_turns,
                        shock_dot_bp,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::KafkaAoEDetonate {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::KafkaSpiritWhisper {
                        chance_bp: param_bp(s5, 4)?,
                        turns: param_u32(s5, 0)?,
                        damage_ratio_bp: param_bp(s5, 1)?,
                        sp_hit_milli: sp_milli(s5)?,
                    },
                },
            ];
            let max_triggers = u8::try_from(param_u32(s6, 1)?)
                .map_err(|_| BattleError::InvalidInput("enemy 2004010 pursuit overflow".into()))?;
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::KafkaBoss),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::KafkaPursuit {
                    multiplier_bp: param_bp(s6, 0)?,
                    sp_hit_milli: sp_milli(s6)?,
                    max_triggers_per_turn: max_triggers,
                },
                skills,
            }))
        }
        // 2004020 云骑骁卫•彦卿: 2-phase Boss, 2 actions/turn (OneMorePerTurn).
        // Verified against Monster_W2_Yanqing_00_AI.json & Monster_W2_Yanqing_00_Ability.json:
        // Skill01 快哉风 (200402001): 2x50% Ice Single (350%, SP 10).
        // Skill02 燕归来 (200402002): Summons 4 Flying Swords (2x 2002020 delay 0%, 2x 2002021 delay 50%), Weakness Lock + +50 SPD;
        //   destroying all swords removes lock/SPD and deals 10% Max HP (floor 1).
        // Skill03 三尺水 (200402003): 5x20% Ice Single (400%, SP 15) + 100% Freeze (1t, 120% ATK).
        // Skill04 破阵歌 (200402004): 3-hit Blast Ice (400%/250%, SP 10).
        // Skill05 剑气近 (200402005): Charge.
        // Skill06 天河泻 (200402006): 6-hit AoE Ice (625%, SP 15).
        "2004020" => {
            let s1 = find_skill("200402001")?; // params=[3.5], spHit=10
            let s2 = find_skill("200402002")?; // params=[50, 0.1], spHit=10
            let s3 = find_skill("200402003")?; // params=[4, 1, 1, 1.2], spHit=15
            let s4 = find_skill("200402004")?; // params=[4, 2.5], spHit=10
            let s5 = find_skill("200402005")?; // params=[]
            let s6 = find_skill("200402006")?; // params=[6.25], spHit=15
            let speed_bonus_micros = scaled_u64(
                *s2.params.first().unwrap_or(&50.0) * 1_000_000.0,
                "speedDelta",
                "2004020",
            )?;
            let break_hp_loss_bp = param_bp(s2, 1)?;
            let freeze_dmg_bp = u16::try_from(param_bp(s3, 3)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2004020 freeze dmg overflow".into())
            })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleSplitAttack {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s1, 0)?,
                        splits: &[5_000, 5_000],
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::YanqingSummonSwords {
                        speed_bonus_micros,
                        break_hp_loss_bp,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SingleSplitAttack {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s3, 0)?,
                        splits: &[2_000, 2_000, 2_000, 2_000, 2_000],
                        sp_hit_milli: sp_milli(s3)?,
                        on_hit: Some(EnemyOnHit::Freeze {
                            base_chance_bp: param_bp(s3, 1)?,
                            damage_multiplier_bp: freeze_dmg_bp,
                            turns: param_u32(s3, 2)?,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::BlastSplitAttack {
                        element: Element::Ice,
                        main_multiplier_bp: param_bp(s4, 0)?,
                        adjacent_multiplier_bp: param_bp(s4, 1)?,
                        splits: &[3_000, 3_000, 4_000],
                        sp_hit_milli: sp_milli(s4)?,
                        adjacent_sp_hit_milli: sp_milli(s4)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::YanqingCharge,
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::AllSplitAttack {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s6, 0)?,
                        splits: &[1_500, 1_500, 1_500, 1_500, 1_500, 2_500],
                        sp_hit_milli: sp_milli(s6)?,
                        on_hit: None,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::YanqingBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "2002020".into(),
                    "2002020".into(),
                    "2002021".into(),
                    "2002021".into(),
                ],
                passive: EnemyPassiveKind::YanqingSwordFormation {
                    speed_bonus_micros,
                    break_hp_loss_bp,
                },
                skills,
            }))
        }
        // 2024010 丰饶玄鹿: 2-phase Boss, 2 actions/turn (OneMorePerTurn).
        // Verified against Monster_W2_Xuanlu_00_AI.json & Monster_W2_Xuanlu_00..04_Ability.json:
        // Skill01..04: Summons 2022070 (delay 0.5), 2022080 (delay 0), 2022090 (delay 1.0), 2022100 (delay 0).
        // Skill05 呦鸣 (202401005): Single Thunder 350%, SP 20.
        // Skill06 绾风 (202401006): AoE Wind 280%, SP 15.
        // Skill07 蕉覆 (202401007): +200% DEF & Weakness Lock for 1 turn.
        // Skill08 斑龙触 (202401008): 6-hit AoE Thunder 350% * (1 + alive_twigs * 25%), SP 20, ForceKills all Twigs.
        "2024010" => {
            let s1 = find_skill("202401001")?; // params=[0.5]
            let s2 = find_skill("202401002")?; // params=[0]
            let s3 = find_skill("202401003")?; // params=[1]
            let s4 = find_skill("202401004")?; // params=[0]
            let s5 = find_skill("202401005")?; // params=[3.5], spHit=20
            let s6 = find_skill("202401006")?; // params=[2.8], spHit=15
            let s7 = find_skill("202401007")?; // params=[2, 1]
            let s8 = find_skill("202401008")?; // params=[3.5, 0.25], spHit=20
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::XuanluSummonTwig {
                        enemy_id: "2022070",
                        delay_ratio_bp: param_bp(s1, 0)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::XuanluSummonTwig {
                        enemy_id: "2022080",
                        delay_ratio_bp: param_bp(s2, 0)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::XuanluSummonTwig {
                        enemy_id: "2022090",
                        delay_ratio_bp: param_bp(s3, 0)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::XuanluSummonTwig {
                        enemy_id: "2022100",
                        delay_ratio_bp: param_bp(s4, 0)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::XuanluDefenseLock {
                        def_bonus_bp: param_bp(s7, 0)?,
                        turns: param_u32(s7, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s8.id.clone(),
                    action: EnemySkillAction::XuanluFlamboyantGore {
                        base_multiplier_bp: param_bp(s8, 0)?,
                        per_minion_bonus_bp: param_bp(s8, 1)?,
                        sp_hit_milli: sp_milli(s8)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::XuanluBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "2022070".into(),
                    "2022080".into(),
                    "2022090".into(),
                    "2022100".into(),
                ],
                passive: EnemyPassiveKind::XuanluBoss,
                skills,
            }))
        }
        // 2034010 步离战首•呼雷: 2-phase Boss, 2 actions/turn (OneMorePerTurn).
        // Verified against Monster_W2_LycanKing_00_AI.json & Monster_W2_LycanKing_00_Ability.json:
        // Skill01 碎剑为牙 (203401001): Single Thunder 200%, SP 10.
        // Skill02 斩铁成爪 (203401002): Blast Thunder 180%/150%, SP 15.
        // Skill03 雷动风咆 (203401004): AoE Thunder 200%, SP 15.
        // Skill04 裂地三舍，寸草不留 (203401003): Delays allies 20% & teammates 30%, 50% Thunder AoE to allies & massive Thunder to teammates.
        // Skill05 贪狼逐驰，血色临照 (203401005): Insert Single Thunder 500%, SP 15 when Bloodlust hits 8.
        // SkillP01 (203401006): Moon Rage after 6 Borisin attacks -> +40% SPD (P1) / +80% SPD (P2) + 100% AA.
        // SkillP02 (203401007): Bloodlust starts at 3 (max 8); enemy attacks +1, ally attacks -1; at 0 -> 180 Toughness dmg, 25% delay, resets to 4.
        // SkillP03 (203401008): Summons Borisin wolves 2032010 & 2032020 (delay 15%/33%).
        "2034010" => {
            let s1 = find_skill("203401001")?; // params=[2], spHit=10
            let s2 = find_skill("203401002")?; // params=[1.8, 1.5], spHit=15
            let s3 = find_skill("203401004")?; // params=[2], spHit=15
            let s4 = find_skill("203401003")?; // params=[0.2, 0.3, 0.5, 1000]
            let s5 = find_skill("203401005")?; // params=[5, 1, 60], spHit=15
            let sp1 = find_skill("203401006")?; // params=[0.4, 4, 6, 0.8]
            let sp2 = find_skill("203401007")?; // params=[8, 3, 180, 4, 0.25], spHit=10
            let sp3 = find_skill("203401008")?; // params=[0, 0.15, 0.33]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Thunder,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: sp_milli(s2)?,
                        adjacent_sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::HoolayDevastation {
                        ally_delay_bp: param_bp(s4, 0)?,
                        enemy_delay_bp: param_bp(s4, 1)?,
                        ally_multiplier_bp: param_bp(s4, 2)?,
                        enemy_multiplier_bp: param_bp(s4, 3)?,
                    },
                },
            ];
            let moon_rage_threshold = u8::try_from(param_u32(sp1, 2)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2034010 threshold overflow".into())
            })?;
            let max_bloodlust = u8::try_from(param_u32(sp2, 0)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2034010 max bloodlust overflow".into())
            })?;
            let start_bloodlust = u8::try_from(param_u32(sp2, 1)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2034010 start bloodlust overflow".into())
            })?;
            let zero_bloodlust_toughness_damage =
                u16::try_from(param_u32(sp2, 2)?).map_err(|_| {
                    BattleError::InvalidInput("enemy 2034010 stance dmg overflow".into())
                })?;
            let reset_bloodlust = u8::try_from(param_u32(sp2, 3)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2034010 reset bloodlust overflow".into())
            })?;
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::HoolayBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "2032010".into(),
                    "2032020".into(),
                    "2032010".into(),
                    "2032020".into(),
                ],
                passive: EnemyPassiveKind::HoolayWarhead {
                    moon_rage_threshold,
                    phase1_speed_bp: param_bp(sp1, 0)?,
                    phase2_speed_bp: param_bp(sp1, 3)?,
                    max_bloodlust,
                    start_bloodlust,
                    reset_bloodlust,
                    zero_bloodlust_toughness_damage,
                    zero_bloodlust_delay_bp: param_bp(sp2, 4)?,
                    lupine_chase_multiplier_bp: param_bp(s5, 0)?,
                    lupine_chase_sp_hit_milli: sp_milli(s5)?,
                    wolf_delay_bp: [param_bp(sp3, 1)?, param_bp(sp3, 2)?],
                },
                skills,
            }))
        }
        // 8024011 虫群•真蛰虫: 2 phases, 2 actions/turn.
        // Skill01 作战时刻 (250% Wind Single, SP 10, 2 stacks Wind Shear 50% ATK 3t max 5);
        // Skill02 战争兵器 (300% Wind Single, SP 20, prefers Wind Shear target & detonates Wind Shear);
        // Skill03 飓风 (200% Wind AoE, SP 10, 1 stack Wind Shear);
        // Skill04 繁殖 (Phase 1: 1x 8022010; Phase 2: 1x 8022020 + 1x 8022010);
        // Skill05 指挥准备 (Charge); Skill06/Skill07 虫群突袭 (cleanses/unbreaks Swarm teammates + 200% follow-ups + 180% Wind AoE + Wind Shear);
        // PassiveSkill01 传衍信息素 (+8% DMG to all Swarm units per bug bred);
        // PassiveSkill02 蛰亡语 (40% Max HP Wind + 10 Toughness + 2 stacks +10% Vuln 3t max 10 on final defeat).
        "8024011" => {
            let s1 = find_skill("802401101")?; // 作战时刻 params=[2.5, 2, 0.5, 3, 5], spHit=10
            let s2 = find_skill("802401102")?; // 战争兵器 params=[3], spHit=20
            let s3 = find_skill("802401103")?; // 飓风 params=[2, 1], spHit=10
            let s4 = find_skill("802401104")?; // 繁殖 params=[]
            let s5 = find_skill("802401105")?; // 指挥准备 params=[]
            let s6 = find_skill("802401106")?; // 虫群突袭 params=[1.8, 1, 2, 1, 5], spHit=10
            let s7 = find_skill("802401107")?; // 虫群突袭(单) params=[], spHit=10
            let sp1 = find_skill("802401108")?; // 传衍信息素 params=[0.08, 0.08]
            let sp2 = find_skill("802401109")?; // 蛰亡语 params=[0.4, 2, 0.1, 3, 10, 30]
            let s1_stacks = u8::try_from(param_turns(s1, 1)?).unwrap_or(2);
            let ws_dmg_bp = param_u16_bp(s1, 2)?;
            let ws_turns = param_turns(s1, 3)?;
            let ws_max_stacks = u8::try_from(param_turns(s1, 4)?).unwrap_or(5);
            let s6_main_bp = param_bp(s6, 0)?;
            let s6_sp = sp_milli(s6)?;
            let s7_sp = sp_milli(s7)?;
            let stance_raw = sp2.params.get(5).copied().ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} skill {} missing param[5]",
                    raw.id, sp2.id
                ))
            })?;
            let deathrattle_toughness =
                u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?).map_err(
                    |_| BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id)),
                )?;
            let deathrattle_vuln_stacks = u8::try_from(param_turns(sp2, 1)?).unwrap_or(2);
            let deathrattle_vuln_max_stacks = u8::try_from(param_turns(sp2, 4)?).unwrap_or(10);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: Some(EnemyOnHit::WindShearStacks {
                            stacks: s1_stacks,
                            scale: EnemyDotScale::Attack(ws_dmg_bp),
                            base_chance_bp: 10_000,
                            turns: ws_turns,
                            max_stacks: ws_max_stacks,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::TrueStingDetonateWindShear {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        on_hit: Some(EnemyOnHit::Dot {
                            element: Element::Wind,
                            scale: EnemyDotScale::Attack(ws_dmg_bp),
                            base_chance_bp: 10_000,
                            turns: ws_turns,
                        }),
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::TrueStingBreed,
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::ChargeSkill,
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::TrueStingSwarmOnslaught {
                        main_multiplier_bp: s6_main_bp,
                        sp_hit_milli: s6_sp,
                        wind_shear_bp: ws_dmg_bp,
                        wind_shear_turns: ws_turns,
                        wind_shear_max_stacks: ws_max_stacks,
                        minion_multiplier_bp: 20_000, // 802201003/802202003 Skill03 params[0]=2.0
                        minion_sp_hit_milli: 10_000,
                        rally_minions: true,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::TrueStingSwarmOnslaught {
                        main_multiplier_bp: s6_main_bp,
                        sp_hit_milli: s7_sp,
                        wind_shear_bp: ws_dmg_bp,
                        wind_shear_turns: ws_turns,
                        wind_shear_max_stacks: ws_max_stacks,
                        minion_multiplier_bp: 20_000,
                        minion_sp_hit_milli: 10_000,
                        rally_minions: false,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::TrueStingBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "8022010".into(),
                    "8022010".into(),
                    "8022010".into(),
                    "8022010".into(),
                    "8022020".into(),
                    "8022020".into(),
                    "8022020".into(),
                    "8022020".into(),
                ],
                passive: EnemyPassiveKind::TrueStingSwarm {
                    pheromone_dmg_per_stack_bp: param_bp(sp1, 0)?,
                    deathrattle_element: Element::Wind,
                    deathrattle_max_hp_ratio_bp: param_bp(sp2, 0)?,
                    deathrattle_toughness,
                    deathrattle_vuln_stacks,
                    deathrattle_vuln_per_stack_bp: param_bp(sp2, 2)?,
                    deathrattle_vuln_max_stacks,
                    deathrattle_vuln_turns: param_turns(sp2, 3)?,
                },
                skills,
            }))
        }
        // 8025010 碎星王虫•斯喀拉卡巴兹（拟造）: 2 phases (Phase 2 Max HP x1.4), 2 actions/turn.
        // Skill01 王虫炮 (350% Quantum Single, SP 10);
        // Skill02 辐裂蛰毒 (300% Quantum Single, SP 15, prefers non-Entangled, 100% Entangle 50% delay 120% ATK, summons 1x 8022030);
        // Skill03 热解死光 (480%/400% Quantum Blast, SP 10/10);
        // Skill04 孳孽虫甲 (Multiply Carapace: -50% DMG taken, DelayRatio 1.5, summons 8022030 on each attack; Break deals own max toughness + 5x +10% Vuln 3t to other enemies);
        // Skill05 孕灾虫甲 (Phase 2 Carapace + Charge Skill06: -50% DMG taken, DelayRatio 1.25, summons 8022030/8022020 on attack; Break cancels Skill06 + AoE break/vuln);
        // Skill06 坍星之卵 (660% Quantum AoE, SP 20);
        // PassiveSkill01 Deathrattle (25% Max HP Quantum + 10 Toughness + 1x +10% Vuln 3t max 10).
        "8025010" => {
            let s1 = find_skill("802501001")?; // 王虫炮 params=[3.5], spHit=10
            let s2 = find_skill("802501002")?; // 辐裂蛰毒 params=[3, 0.5, 1.2, 1, 0], spHit=15
            let s3 = find_skill("802501003")?; // 热解死光 params=[4.8, 4], spHit=10
            let s4 = find_skill("802501005")?; // 孳孽虫甲 params=[0.3, 5, 0.1, 3, 10, 0.5], delayRatio=1.5
            let s5 = find_skill("802501007")?; // 孕灾虫甲 params=[0, 0.07], delayRatio=1.25
            let s6 = find_skill("802501006")?; // 坍星之卵 params=[6.6], spHit=20
            let s8 = find_skill("802501008")?; // Phase2 MaxHP ratio params=[1.4]
            let sp = find_skill("802501009")?; // PassiveSkill01 params=[0.25, 1, 0.1, 3, 10, 30]
            let s3_sp = sp_milli(s3)?;
            let carapace_dr_bp = param_bp(s4, 5)?;
            let break_vuln_stacks = u8::try_from(param_turns(s4, 1)?).unwrap_or(5);
            let break_vuln_max_stacks = u8::try_from(param_turns(s4, 4)?).unwrap_or(10);
            let stance_raw = sp.params.get(5).copied().ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} skill {} missing param[5]",
                    raw.id, sp.id
                ))
            })?;
            let deathrattle_toughness =
                u16::try_from(scaled_u32(stance_raw / 3.0, "toughness", &raw.id)?).map_err(
                    |_| BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id)),
                )?;
            let deathrattle_vuln_stacks = u8::try_from(param_turns(sp, 1)?).unwrap_or(1);
            let deathrattle_vuln_max_stacks = u8::try_from(param_turns(sp, 4)?).unwrap_or(10);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::StarcrusherRadiantVenom {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        entangle_chance_bp: 10_000,
                        entangle_delay_bp: param_u16_bp(s2, 1)?,
                        entangle_dot_bp: param_u16_bp(s2, 2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Quantum,
                        main_multiplier_bp: param_bp(s3, 0)?,
                        adjacent_multiplier_bp: param_bp(s3, 1)?,
                        sp_hit_milli: s3_sp,
                        adjacent_sp_hit_milli: s3_sp,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::StarcrusherCarapace {
                        is_phase2: false,
                        dr_bp: carapace_dr_bp,
                        next_turn_delay_ratio_bp: 15_000, // delayRatio=1.5
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::StarcrusherCarapace {
                        is_phase2: true,
                        dr_bp: carapace_dr_bp,
                        next_turn_delay_ratio_bp: 12_500, // delayRatio=1.25
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                        on_hit: None,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::StarcrusherSwarmKing),
                actions_per_turn: 2,
                summon_specs: vec![
                    "8022030".into(),
                    "8022030".into(),
                    "8022030".into(),
                    "8022030".into(),
                    "8022020".into(),
                    "8022020".into(),
                    "8022020".into(),
                    "8022020".into(),
                ],
                passive: EnemyPassiveKind::StarcrusherCarapace {
                    phase2_max_hp_ratio_bp: param_bp(s8, 0)?,
                    carapace_dr_bp,
                    break_vuln_stacks,
                    break_vuln_per_stack_bp: param_bp(s4, 2)?,
                    break_vuln_max_stacks,
                    break_vuln_turns: param_turns(s4, 3)?,
                    deathrattle_max_hp_ratio_bp: param_bp(sp, 0)?,
                    deathrattle_toughness,
                    deathrattle_vuln_stacks,
                    deathrattle_vuln_per_stack_bp: param_bp(sp, 2)?,
                    deathrattle_vuln_max_stacks,
                    deathrattle_vuln_turns: param_turns(sp, 3)?,
                },
                skills,
            }))
        }
        // 3024030 示死祸源：深魇蝗灾 (Monster_W3_Sam_01): 1 phase, 2 actions/turn.
        // Skill01Pre -> Skill04 (基因复制: +50% SPD, summon 2x 8022012 with 速效进化, grant 1 ally 100% advance + 天敌 +50% BE)
        // -> Skill03 -> Skill06 (+20 SPD 2t to 8022012) -> Skill01 -> Skill02 loop;
        // 5 stacks of 死灭本能 -> immediate Skill05 (300% Fire AoE + heals 侵蚀 pool + clears stacks).
        // Defeating all 8022012 exits 基因复制, clears 侵蚀, and applies 易伤 (cleared on Break recovery).
        "3024030" => {
            let s1 = find_skill("302403001")?; // 恶变鞘翅 params=[2.4, 0.3], spHit=10
            let s2 = find_skill("302403002")?; // 饕虐外肢 params=[2.4, 1.8, 0.3], spHit=10
            let s3 = find_skill("302403003")?; // 侵掠，撕碎，进食 params=[3, 0.4], spHit=10
            let s4 = find_skill("302403004")?; // 分裂，腐化，吞吃 params=[0.5, 0.5, 2, 2]
            let s5 = find_skill("302403005")?; // 荒潮到临，蝗灾示死 params=[3, 0.5], spHit=10
            let s6 = find_skill("302403006")?; // 原始饥饿 params=[20, 2]
            let sp1 = find_skill("302403007")?; // 旋覆甲壳 params=[0.01, 0.1, 0.15]
            let sp3 = find_skill("302403009")?; // 诸界噩兆，蚀生虫鸣 params=[1, 5, 0.75, 0.25]
            let s1_pre = find_skill("302403010")?; // Skill01Pre spHit=10
            let summon_count = u8::try_from(param_turns(s4, 2)?).unwrap_or(2);
            let instinct_per_hit = u8::try_from(param_turns(sp3, 0)?).unwrap_or(1);
            let instinct_threshold = u8::try_from(param_turns(sp3, 1)?).unwrap_or(5);
            let speed_flat_micros = u64::from(scaled_u32(
                s6.params.first().copied().unwrap_or(20.0) * 1_000_000.0,
                "speed",
                &raw.id,
            )?);
            let skills = vec![
                EnemySkillPlan {
                    id: s1_pre.id.clone(),
                    action: EnemySkillAction::SamSingleAttack {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s1, 0)?,
                        extra_per_sting_bp: 0,
                        sp_hit_milli: sp_milli(s1_pre)?,
                    },
                },
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SamSingleAttack {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s1, 0)?,
                        extra_per_sting_bp: param_bp(s1, 1)?,
                        sp_hit_milli: sp_milli(s1)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SamBlastAttack {
                        element: Element::Fire,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adj_multiplier_bp: param_bp(s2, 1)?,
                        extra_per_sting_bp: param_bp(s2, 2)?,
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SamSingleAttack {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s3, 0)?,
                        extra_per_sting_bp: param_bp(s3, 1)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SamGeneReplication {
                        speed_ratio_bp: param_bp(s4, 0)?,
                        predator_break_bp: param_bp(s4, 1)?,
                        summon_count,
                        predator_turns: param_turns(s4, 3)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::SamSwarmApocalypse {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s5, 0)?,
                        extra_per_sting_bp: param_bp(s5, 1)?,
                        sp_hit_milli: sp_milli(s5)?,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::SamPrimalHunger {
                        speed_flat_micros,
                        turns: param_turns(s6, 1)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::SamSwarmBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "8022012".into(),
                    "8022012".into(),
                    "8022012".into(),
                    "8022012".into(),
                ],
                passive: EnemyPassiveKind::SamSwarmBoss {
                    erosion_ratio_bp: param_bp(sp1, 2)?,
                    instinct_per_hit,
                    instinct_threshold,
                    exit_vuln_bp: param_bp(sp3, 3)?,
                },
                skills,
            }))
        }
        // 3025010 「齐响诗班」神主日 (Monster_W3_Sunday_00): 3 phases, 2 actions/turn in P1-2, 1/turn in P3.
        // P1-2: summons 4x 3022010 (shared HP), 3-layer toughness (60/layer), each layer break grants 在光明中行 team shield.
        // P2 adds Skill07 渐宽广 (尔在光明中 shield + DMG + DR + toughness lock) and Skill06 暴风骤雨的.
        // P3 (造物的工): 50% Max HP, 9-layer toughness (60% stance/layer = 36), all 7 weaknesses, 太初有力
        // (immediate action after every ally action, immune to ally delay, 7t countdown -> Skill10 太初有为 750% DEF-ignoring AoE).
        "3025010" => {
            let s1 = find_skill("302501001")?; // 幽雅的 params=[3], spHit=10
            let s2 = find_skill("302501002")?; // 庄严的 params=[4], spHit=10
            let s3 = find_skill("302501003")?; // 在梦中的 params=[2, 2]
            let s4 = find_skill("302501004")?; // 渐快
            let s42 = find_skill("302501005")?; // 渐强
            let s5 = find_skill("302501006")?; // 翩翩起舞的 params=[2.4]
            let s52 = find_skill("302501007")?; // 翩翩起舞的(失败)
            let s6 = find_skill("302501008")?; // 暴风骤雨的 params=[5, 3, 0.75], spHit=15
            let s7 = find_skill("302501009")?; // 渐宽广 params=[0.125, 0.3, 0.75]
            let s9 = find_skill("302501011")?; // 太初有道
            let s10 = find_skill("302501012")?; // 太初有为 params=[7.5], spHit=15
            let sp1 = find_skill("302501013")?; // 造物的工 params=[0.3, 0.6, 9, 0.5]
            let sp2 = find_skill("302501014")?; // 有如大梦 params=[0.75, 0.5, 1, 4, 2]
            let p3_layers = u8::try_from(param_turns(sp1, 2)?).unwrap_or(9);
            let p3_break_delay_bp = u16::try_from(param_bp(sp1, 0)?).unwrap_or(3_000);
            let echo_break_delay_bp = u16::try_from(param_bp(sp2, 1)?).unwrap_or(5_000);
            let light_dr_bp = 10_000_u32.saturating_sub(param_bp(s7, 2)?);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::InflictAlienDream {
                        aoe: false,
                        base_chance_bp: 10_000,
                        turns: param_turns(s3, 1)?,
                        vuln_bp: 5_000,
                        heal_ratio_bp: 1_000,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SundayCharge {
                        next_is_phase2: false,
                    },
                },
                EnemySkillPlan {
                    id: s42.id.clone(),
                    action: EnemySkillAction::SundayCharge {
                        next_is_phase2: true,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::SundayChorusDance {
                        echo_multiplier_bp: param_bp(s5, 0)?,
                        failed: false,
                    },
                },
                EnemySkillPlan {
                    id: s52.id.clone(),
                    action: EnemySkillAction::SundayChorusDance {
                        echo_multiplier_bp: 0,
                        failed: true,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::SundayTempest {
                        main_multiplier_bp: param_bp(s6, 0)?,
                        echo_multiplier_bp: param_bp(s6, 1)?,
                        sp_hit_milli: sp_milli(s6)?,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::SundayInTheLight {
                        shield_max_hp_bp: param_bp(s7, 0)?,
                        dmg_bonus_bp: param_bp(s7, 1)?,
                        dr_bp: light_dr_bp,
                    },
                },
                EnemySkillPlan {
                    id: s9.id.clone(),
                    action: EnemySkillAction::SundayWordCharge,
                },
                EnemySkillPlan {
                    id: s10.id.clone(),
                    action: EnemySkillAction::SundayWordUnleash {
                        multiplier_bp: param_bp(s10, 0)?,
                        sp_hit_milli: sp_milli(s10)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::SundayBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "3022010".into(),
                    "3022010".into(),
                    "3022010".into(),
                    "3022010".into(),
                ],
                passive: EnemyPassiveKind::SundayChoir {
                    p12_layers: 3,
                    p3_layers,
                    p3_hp_ratio_bp: param_bp(sp1, 3)?,
                    p3_stance_ratio_bp: param_bp(sp1, 1)?,
                    p3_break_delay_bp,
                    echo_break_delay_bp,
                    shield_ratio_bp: param_bp(sp2, 1)?,
                },
                skills,
            }))
        }
        // 3024010 银枝: 2-phase Boss, 2 actions/turn (Monster_W2_Argenti_00_AI).
        // Skill01 虔诚 (400% Physical Single, SP 15);
        // Skill02 渐臻虔诚 (360%/180% Physical Blast, SP 10/10);
        // Skill03 枪与盾 (Phase 1: summons 2 random statues from 3021020/3021030/3021040);
        // Skill04 坚韧灵魂 (Soulfrees 1 random un-Soulfreed statue);
        // Skill05 纯美的勇气赞歌 (360% Physical AoE, SP 10);
        // Skill07 枪与盾 (Phase 2: summons up to 4 random statues).
        "3024010" => {
            let s1 = find_skill("302401001")?; // 虔诚 params=[4], spHit=15
            let s2 = find_skill("302401002")?; // 渐臻虔诚 params=[3.6, 1.8], spHit=10
            let s3 = find_skill("302401003")?; // 枪与盾 params=[1, 0.5, 0.5]
            let s4 = find_skill("302401004")?; // 坚韧灵魂 params=[3]
            let s5 = find_skill("302401005")?; // 纯美的勇气赞歌 params=[3.6], spHit=10
            let s7 = find_skill("302401007")?; // 枪与盾 (Phase 2)
            let s2_sp = sp_milli(s2)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Physical,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: s2_sp,
                        adjacent_sp_hit_milli: s2_sp,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::ArgentiSummonStatues { count: 2 },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::ArgentiSoulfree,
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::ArgentiSummonStatues { count: 4 },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::ArgentiBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "3021020".into(),
                    "3021020".into(),
                    "3021020".into(),
                    "3021020".into(),
                    "3021030".into(),
                    "3021030".into(),
                    "3021030".into(),
                    "3021030".into(),
                    "3021040".into(),
                    "3021040".into(),
                    "3021040".into(),
                    "3021040".into(),
                ],
                passive: EnemyPassiveKind::ArgentiBoss,
                skills,
            }))
        }
        // 8034010 「石心十人」诡弈砂金: 2-phase Boss, 2 actions/turn (Monster_W3_Aventurine_00_AI).
        // Skill01 押以重注 (350% Imaginary Single, SP 10);
        // Skill02 分散投资 (110% Imaginary Bounce: 5 hits P1 / 8 hits P2, SP 5/hit);
        // Skill03 点数喷泉 (250% Imaginary AoE, 0 hit SP, drains 10 Energy from all allies);
        // Skill04 对赌时刻 (P1 single-ally Gamble, summons 2x 8032030, non-gamblers get unresistible 观局勿语);
        // Skill05 豪赌盛宴 (P2 all-ally Gamble, summons 4x 8032030, delayRatio 0.4);
        // Skill06 败者退席 (P1 loser insert: 570% Imaginary, SP 20, 100% Imprisonment 30% delay);
        // Skill07 胜者通杀 (P2 losers AoE: 570% Imaginary, SP 20, 100% Imprisonment 30% delay).
        "8034010" => {
            let s1 = find_skill("803401001")?; // 押以重注 params=[3.5], spHit=10
            let s2 = find_skill("803401002")?; // 分散投资 params=[1.1, 5, 8], spHit=5
            let s3 = find_skill("803401003")?; // 点数喷泉 params=[2.5, 10]
            let s4 = find_skill("803401004")?; // 对赌时刻 params=[1.5, 0]
            let s5 = find_skill("803401005")?; // 豪赌盛宴 params=[0.5, 0.2, 2, 2], delayRatio=0.4
            let s6 = find_skill("803401006")?; // 败者退席 params=[5.7, 1, 0.3], spHit=20
            let s7 = find_skill("803401007")?; // 胜者通杀 params=[5.7, 1, 0.3], spHit=20
            let phase1_hits = u8::try_from(param_turns(s2, 1)?).unwrap_or(5);
            let phase2_hits = u8::try_from(param_turns(s2, 2)?).unwrap_or(8);
            let energy_drain_milli = param_turns(s3, 1)?.saturating_mul(1_000);
            let win_dmg_up_bp = param_bp(s5, 0)?;
            let lose_vuln_bp = param_bp(s5, 1)?;
            let win_turns = param_turns(s5, 2)?;
            let lose_turns = param_turns(s5, 3)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::AventurineBounce {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s2, 0)?,
                        phase1_hits,
                        phase2_hits,
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::AventurinePointsFountain {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s3, 0)?,
                        energy_drain_milli,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::AventurineGambleSingle,
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::AventurineGambleAll {
                        next_turn_delay_ratio_bp: 4_000, // delayRatio=0.4
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::AventurineWinnerTakesAll {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s7, 0)?,
                        sp_hit_milli: sp_milli(s7)?,
                        imprison_chance_bp: param_bp(s7, 1)?,
                        imprison_delay_bp: param_u16_bp(s7, 2)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AventurineBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "8032030".into(),
                    "8032030".into(),
                    "8032030".into(),
                    "8032030".into(),
                ],
                passive: EnemyPassiveKind::AventurineBoss {
                    win_dmg_up_bp,
                    win_turns,
                    lose_vuln_bp,
                    lose_turns,
                    skill06_multiplier_bp: param_bp(s6, 0)?,
                    skill06_sp_milli: sp_milli(s6)?,
                    skill06_imprison_chance_bp: param_bp(s6, 1)?,
                    skill06_imprison_delay_bp: param_u16_bp(s6, 2)?,
                },
                skills,
            }))
        }
        // 3014020 忆域迷因「何物朝向死亡」 (Monster_W3_Death_00) — 2-phase Boss, 2 actions/turn.
        // Verified against Monster_W3_Death_00_AI.json, Monster_W3_Death_00_Config.json,
        // and MonsterSkillConfig (301402001..301402009):
        // - Skill01 葬仪之吻 (301402001): Single Physical 4.0, 15 EN.
        // - Skill02 沦没黑雨 (301402002): AoE Physical 2.5, 10 EN.
        // - Skill03 锋锐悼词 (301402003): +100% DMG for 1 turn, cleared on Weakness Break.
        // - Skill04 光明消歇 (301402004): Phase 1 【白日西沉】; 3 ally actions -> immediate capture via 301402005.
        // - Skill05 已在黄昏失色 (301402005): params=[0.5, 300, 1, 0]; inflicts 【梦死】 + summons 3012030 永眠墓碣.
        // - Skill06 步入良夜 (301402006): Phase 2 【夜幕将临】; restores full Energy to all allies, locks first 2 acting allies, ends turn.
        // - Skill07 如水逝于水中 (301402007): captures locked allies (or up to 2 random allies if none locked) into 【梦死】.
        // - PassiveSkill02 无从凭吊的荒场 (301402009): param[0]=3; all allies in 【梦死】 or defeated -> immediate Defeat.
        "3014020" => {
            let s1 = find_skill("301402001")?;
            let s2 = find_skill("301402002")?;
            let s3 = find_skill("301402003")?;
            let s4 = find_skill("301402004")?;
            let s5 = find_skill("301402005")?;
            let s6 = find_skill("301402006")?;
            let s7 = find_skill("301402007")?;
            let sp = find_skill("301402009")?;
            let sunset_threshold = u8::try_from(param_turns(sp, 0)?).map_err(|_| {
                BattleError::UnsupportedData("enemy 3014020 sunset threshold overflow".into())
            })?;
            let rescue_energy_milli = scaled_u32(
                s5.params.get(1).copied().ok_or_else(|| {
                    BattleError::UnsupportedData("enemy 3014020 missing rescue energy".into())
                })? * 1_000.0,
                "rescue_energy",
                "3014020",
            )?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Physical,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::DeathSharpEulogy {
                        damage_bonus_bp: param_bp(s3, 0)?,
                        turns: param_turns(s3, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::DeathFadingLight,
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::DeathEnterNightfall,
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::DeathWateryGrave,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::DeathMemeBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "3012030".into(),
                    "3012030".into(),
                    "3012030".into(),
                    "3012030".into(),
                ],
                passive: EnemyPassiveKind::DeathMemeBoss {
                    sunset_threshold,
                    rescue_hp_ratio_bp: param_bp(s5, 0)?,
                    rescue_energy_milli,
                },
                skills,
            }))
        }
        // 3024020 「星核猎手」萨姆 (Monster_W3_Sam_00) — 1-phase Boss, 1 action normal / 2 actions in Secondary Combustion.
        // Verified against Monster_W3_Sam_00_AI.json, Monster_W3_Sam_00_Config.json,
        // and MonsterSkillConfig (302402001..302402007):
        // - Starts with 【弱点无效】 (toughness_locked = true).
        // - Skill01 BHF-轰炎推进 (302402001): Single Fire 2.0, 10 EN.
        // - Skill02 BHF-天火 (302402002): Blast Fire 2.2/1.6 normal, 2.4/1.6 enhanced, 10 EN.
        // - Skill03 BBHF-焦土作战 (302402003): AoE Fire 1.8, 15 EN.
        // - Skill04 DHGDR-次级燃烧 (302402004): params=[0.5, 0.03, 180, 0.28, 0.5, 5];
        //   3% Max HP self-cost, removes toughness_locked, +50% SPD, +28% DMG, +1 action/turn, 5 Molten Energy.
        // - Skill05 DHGDR-超新星过载 (302402005): AoE Fire 2.7, 20 EN, 80% base chance Burn 1.2 ATK for 3 turns.
        // - PassiveSkill01 SGE-熔火垓心 (302402006): params=[0.01, 1.5, 0.3, 1.6, 0.9];
        //   burning SP costs ally HP (1.6*Sam ATK per SP, 1% Max HP floor), +30% extra Fire DMG on SP-spending attacks,
        //   -90% non-self healing received.
        // - Skill06 SGE-熔火引擎 (302402007): SP-spending attacks reduce Molten Energy; at 0 or on Break,
        //   exits Secondary Combustion (60 toughness reduction on Molten Energy depletion), +50% Vulnerability, restores all SP.
        "3024020" => {
            let s1 = find_skill("302402001")?;
            let s2 = find_skill("302402002")?;
            let s3 = find_skill("302402003")?;
            let s4 = find_skill("302402004")?;
            let s5 = find_skill("302402005")?;
            let sp = find_skill("302402006")?;
            let exit_toughness_damage = u16::try_from(scaled_u32(
                s4.params.get(2).copied().ok_or_else(|| {
                    BattleError::UnsupportedData("enemy 3024020 missing exit toughness".into())
                })? / 3.0,
                "exit_toughness",
                "3024020",
            )?)
            .map_err(|_| {
                BattleError::UnsupportedData("enemy 3024020 exit toughness overflow".into())
            })?;
            let molten_energy_max = u8::try_from(param_turns(s4, 5)?).map_err(|_| {
                BattleError::UnsupportedData("enemy 3024020 molten energy overflow".into())
            })?;
            let burn_multiplier_bp = u16::try_from(param_bp(s5, 1)?).map_err(|_| {
                BattleError::UnsupportedData("enemy 3024020 burn multiplier overflow".into())
            })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::SamCombustionBlastAttack {
                        element: Element::Fire,
                        normal_main_bp: param_bp(s2, 0)?,
                        normal_adj_bp: param_bp(s2, 1)?,
                        enhanced_main_bp: param_bp(s2, 2)?,
                        enhanced_adj_bp: param_bp(s2, 3)?,
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SamEnterSecondaryCombustion,
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::SamSupernovaOverload {
                        element: Element::Fire,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                        burn_multiplier_bp,
                        burn_turns: param_turns(s5, 2)?,
                        burn_chance_bp: param_bp(s5, 3)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::SamBoss),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::SamSecondaryCombustion {
                    speed_bonus_bp: param_bp(s4, 0)?,
                    self_hp_cost_bp: param_bp(s4, 1)?,
                    exit_toughness_damage,
                    enhanced_dmg_bonus_bp: param_bp(s4, 3)?,
                    exit_vuln_bp: param_bp(s4, 4)?,
                    molten_energy_max,
                    burning_sp_hp_floor_bp: param_bp(sp, 0)?,
                    burning_sp_bonus_fire_bp: param_bp(sp, 2)?,
                    burning_sp_hp_cost_atk_bp: param_bp(sp, 3)?,
                    heal_reduction_bp: param_bp(sp, 4)?,
                },
                skills,
            }))
        }
        // 4015011 至高，至阳，天空的化身 (Aquila, Monster_W4_DawnsEye_03): 3-phase BigBoss, 2 actions/turn.
        // Verified against MonsterTemplateConfig/MonsterConfig/MonsterSkillConfig/Monster_W4_DawnsEye_00_AI:
        // - Phase 1 (晴天): 温度 +1/turn, +1% ally DMG/deg, non-lethal 太阳风暴 Fire DoT, 氦闪 charge + 阳雷之鸦 (4012080)
        // - Phase 2 (雷云天): 雷云 stacks, 电离 charge + contesting stacks (all contested => Weakness Break + self Lightning DMG)
        // - Phase 3 (绝灭者): 黑潮同步率, 腐化 (heal cap reduction), 黑蚀 (lethal protection until all allies afflicted)
        // - Shared HP parts: 4012090 百眼之梢 & 4012091 百眼之末 (lethal hit => 40 toughness dmg to Aquila & part disabled until repaired)
        "4015011" => {
            let s1p1 = find_skill("401501101")?;
            let s2p1 = find_skill("401501102")?;
            let s3p1 = find_skill("401501103")?;
            let s4p1 = find_skill("401501104")?;
            let s5p1 = find_skill("401501105")?;
            let s1p2 = find_skill("401501106")?;
            let s2p2 = find_skill("401501107")?;
            let s3p2 = find_skill("401501108")?;
            let s4p2 = find_skill("401501109")?;
            let s5p2 = find_skill("401501110")?;
            let sp01 = find_skill("401501111")?;
            let sp02 = find_skill("401501112")?;
            let sp04 = find_skill("401501114")?;
            let s1p3 = find_skill("401501116")?;
            let s2p3 = find_skill("401501117")?;
            let s3p3 = find_skill("401501118")?;
            let s4p3 = find_skill("401501119")?;
            let part_break_toughness = u16::try_from(scaled_u32(
                sp01.params.get(5).copied().unwrap_or(120.0) / 3.0,
                "part_break_toughness",
                "4015011",
            )?)
            .unwrap_or(40);
            let skills = vec![
                // [0] Skill01P1 击三千里之火
                EnemySkillPlan {
                    id: s1p1.id.clone(),
                    action: EnemySkillAction::AquilaP1SweepAttack {
                        base_bp: param_bp(s1p1, 0)?,
                        temp_scale_bp: param_bp(s1p1, 1)?,
                        temp_add: param_turns(s1p1, 2)?,
                        sp_hit_milli: sp_milli(s1p1)?,
                    },
                },
                // [1] Skill02P1 抟九万里之炎
                EnemySkillPlan {
                    id: s2p1.id.clone(),
                    action: EnemySkillAction::AquilaP1AoeAttack {
                        base_bp: param_bp(s2p1, 0)?,
                        temp_scale_bp: param_bp(s2p1, 1)?,
                        temp_add: param_turns(s2p1, 2)?,
                        delay_bp: 0,
                        repair_both: false,
                        sp_hit_milli: sp_milli(s2p1)?,
                    },
                },
                // [2] Skill03P1 止长昼月之息
                EnemySkillPlan {
                    id: s3p1.id.clone(),
                    action: EnemySkillAction::AquilaP1AoeAttack {
                        base_bp: param_bp(s3p1, 0)?,
                        temp_scale_bp: param_bp(s3p1, 1)?,
                        temp_add: param_turns(s3p1, 3)?,
                        delay_bp: u16::try_from(param_bp(s3p1, 2)?).unwrap_or(500),
                        repair_both: true,
                        sp_hit_milli: sp_milli(s3p1)?,
                    },
                },
                // [3] Skill04P1 烜，若垂天之云
                EnemySkillPlan {
                    id: s4p1.id.clone(),
                    action: EnemySkillAction::AquilaP1ChargeHelium {
                        initial_helium: u8::try_from(param_turns(s4p1, 0)?).unwrap_or(40),
                    },
                },
                // [4] Skill05P1 怒，焚晨昏日星
                EnemySkillPlan {
                    id: s5p1.id.clone(),
                    action: EnemySkillAction::AquilaP1UnleashHelium {
                        base_bp: param_bp(s5p1, 0)?,
                        sp_hit_milli: sp_milli(s5p1)?,
                    },
                },
                // [5] Skill01P2 鸣三千里之雷
                EnemySkillPlan {
                    id: s1p2.id.clone(),
                    action: EnemySkillAction::AquilaP2SweepAttack {
                        base_bp: param_bp(s1p2, 0)?,
                        thunder_add: u8::try_from(param_turns(s1p2, 1)?).unwrap_or(5),
                        sp_hit_milli: sp_milli(s1p2)?,
                    },
                },
                // [6] Skill02P2 策九万里之电
                EnemySkillPlan {
                    id: s2p2.id.clone(),
                    action: EnemySkillAction::AquilaP2AoeAttack {
                        base_bp: param_bp(s2p2, 0)?,
                        thunder_add: u8::try_from(param_turns(s2p2, 1)?).unwrap_or(5),
                        repair_both: false,
                        sp_hit_milli: sp_milli(s2p2)?,
                    },
                },
                // [7] Skill03P2 落机缘月之光
                EnemySkillPlan {
                    id: s3p2.id.clone(),
                    action: EnemySkillAction::AquilaP2AoeAttack {
                        base_bp: param_bp(s3p2, 0)?,
                        thunder_add: u8::try_from(param_turns(s3p2, 1)?).unwrap_or(5),
                        repair_both: true,
                        sp_hit_milli: sp_milli(s3p2)?,
                    },
                },
                // [8] Skill04P2 霆，如山摇海倾
                EnemySkillPlan {
                    id: s4p2.id.clone(),
                    action: EnemySkillAction::AquilaP2ChargeIonized {
                        thunder_add: u8::try_from(param_turns(s4p2, 0)?).unwrap_or(20),
                    },
                },
                // [9] Skill05P2 愤，破昼夜长空
                EnemySkillPlan {
                    id: s5p2.id.clone(),
                    action: EnemySkillAction::AquilaP2UnleashThunder {
                        base_bp: param_bp(s5p2, 0)?,
                        max_consume: u8::try_from(param_turns(s5p2, 1)?).unwrap_or(20),
                        sp_hit_milli: sp_milli(s5p2)?,
                    },
                },
                // [10] Skill01P3 自灰烬彼岸
                EnemySkillPlan {
                    id: s1p3.id.clone(),
                    action: EnemySkillAction::AquilaP3SingleCorrupt {
                        base_bp: param_bp(s1p3, 0)?,
                        corruption: param_turns(s1p3, 2)?,
                        sp_hit_milli: sp_milli(s1p3)?,
                    },
                },
                // [11] Skill02P3 落灭死残星
                EnemySkillPlan {
                    id: s2p3.id.clone(),
                    action: EnemySkillAction::AquilaP3SharedAoe {
                        base_bp: param_bp(s2p3, 0)?,
                        sp_hit_milli: sp_milli(s2p3)?,
                    },
                },
                // [12] Skill03P3 张怖寂魔眼
                EnemySkillPlan {
                    id: s3p3.id.clone(),
                    action: EnemySkillAction::AquilaP3ChargeDarkTide,
                },
                // [13] Skill04P3 烬灰死寂•诸神屠灭
                EnemySkillPlan {
                    id: s4p3.id.clone(),
                    action: EnemySkillAction::AquilaP3UnleashDarkTide {
                        base_bp: param_bp(s4p3, 0)?,
                        corruption: param_turns(s1p3, 1)?,
                        sp_hit_milli: sp_milli(s4p3)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AquilaBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "4012090".into(),
                    "4012091".into(),
                    "4012080".into(),
                    "4012080".into(),
                ],
                passive: EnemyPassiveKind::AquilaBoss {
                    part_break_toughness,
                    temp_dmg_bonus_per_deg_bp: param_bp(sp04, 2)?,
                    temp_dot_atk_bp: param_bp(sp04, 0)?,
                    thunder_self_dmg_bp: param_bp(sp02, 1)?,
                    thunder_kill_shift: u8::try_from(param_turns(sp02, 4)?).unwrap_or(5),
                },
                skills,
            }))
        }
        // 4034010 至黑之剑，盗火行者 (Flame Reaver, Monster_W4_FireProwler_00): 2-phase LittleBoss, 2 actions/turn.
        // Verified against MonsterTemplateConfig/MonsterConfig/MonsterSkillConfig/Monster_W4_FireProwler_00_AI:
        // - Summons 4032020 残破容器 by sacrificing own HP into 苦痛缠绕 pool
        // - 永别的决绝: 4 stacks of 10% DR, loses 1 stack per defeated vessel
        // - 分离的哀痛 / 迷失的共祭: vessel death cancels its heal pool, deals Physical backlash to boss (6% P1 / 2% P2),
        //   and in P2 consumes 1 灾难之力 + 5% HP to re-summon vessel; 幽冥的悼念 co-attacks & absorbs vessels for heal + 灾难之力
        "4034010" => {
            let s1 = find_skill("403401001")?;
            let s2 = find_skill("403401002")?;
            let s3 = find_skill("403401003")?;
            let s6 = find_skill("403401004")?;
            let s4 = find_skill("403401005")?;
            let s5 = find_skill("403401006")?;
            let s7 = find_skill("403401007")?;
            let sp1 = find_skill("403401008")?;
            let hp_cost_bp = param_bp(s1, 2)?; // 0.05 = 500 bp
            let max_calamity = u8::try_from(param_turns(sp1, 1)?).unwrap_or(16);
            let skills = vec![
                // [0] Skill01 亡死的黑云
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::FlameReaverSummonBlast {
                        main_bp: param_bp(s1, 0)?,
                        adj_bp: param_bp(s1, 1)?,
                        hp_cost_bp,
                        sp_hit_milli: sp_milli(s1)?,
                    },
                },
                // [1] Skill02 将尽的命数
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::FlameReaverSummonAoe {
                        multiplier_bp: param_bp(s2, 0)?,
                        hp_cost_bp,
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
                // [2] Skill03 相混的道途
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::FlameReaverPrepareCoSacrifice,
                },
                // [3] Skill06 幽冥的悼念
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::FlameReaverCoSacrificeAbsorb {
                        sp_hit_milli: sp_milli(s6)?,
                    },
                },
                // [4] Skill05 却是必要的苦难
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::FlameReaverP1Finisher {
                        final_bp: param_bp(s5, 0)?,
                        per_stack_bp: param_bp(s5, 1)?,
                        sp_hit_milli: sp_milli(s5)?,
                    },
                },
                // [5] Skill04 沉默的悲叹
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::FlameReaverP2Charge {
                        calamity_gain: u8::try_from(param_turns(s4, 0)?).unwrap_or(8),
                        hp_cost_bp: param_bp(s4, 1)?,
                    },
                },
                // [6] Skill07 莫因舍弃而哭泣
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::FlameReaverP2Finisher {
                        base_bp: param_bp(s7, 1)?,
                        per_stack_bp: param_bp(s7, 0)?,
                        sp_hit_milli: sp_milli(s7)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::FlameReaverBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "4032020".into(),
                    "4032020".into(),
                    "4032020".into(),
                    "4032020".into(),
                ],
                passive: EnemyPassiveKind::FlameReaverBoss {
                    max_calamity,
                    dr_per_stack_bp: 1_000,
                    initial_dr_stacks: 4,
                    hp_cost_bp,
                },
                skills,
            }))
        }
        // 4035010 反造物主，流溢之恨: 3-phase Boss, 1 action/turn (Monster_W4_IronTombCore_00_AI).
        // Summons 4035020 (铁墓), 4032060 (被囚禁的秘所思), and 4032070 (被操弄的逻各斯) at battle start.
        "4035010" => {
            let s1 = find_skill("403501001")?; // 掷下血与伤: params=[4.5, 0.05], spHit=10
            let s2 = find_skill("403501002")?; // 编织受难与死亡: params=[4.5, 0.08], spHit=10
            let s3 = find_skill("403501003")?; // 莫要臣服暴政: params=[4.5, 0.5, 0.08]
            let s4 = find_skill("403501004")?; // 莫要困毙洞中: params=[5, 0.08, 3, 2], spHit=15
            let s5 = find_skill("403501005")?; // 神的冠冕将要粉碎: params=[5, 0.5, 0.08]
            let s6 = find_skill("403501006")?; // 灵的囚笼必遭焚毁: params=[5, 0.08, 3, 2], spHit=15
            let s7 = find_skill("403501007")?; // 去反抗，去毁灭: params=[6, 10]
            let s8 = find_skill("403501008")?; // 烧尽神国，弃绝世界: params=[9, 0.2, 0.5], spHit=20
            let sp1 = find_skill("403501009")?; // 翁法罗斯的「恨」: params=[0.35, 0.6, 0.85, 0, 0.1]
            let sp2 = find_skill("403501010")?; // 三千万转，罪业回环: params=[0.5, 0.35, 1, 1.25, 1]
            let sp3 = find_skill("403501012")?; // PassiveSkill03: params=[50, 20]
            let s4_lock_val = u8::try_from(param_turns(s4, 2)?).unwrap_or(3);
            let s4_lock_step = u8::try_from(param_turns(s4, 3)?).unwrap_or(2);
            let s6_lock_val = u8::try_from(param_turns(s6, 2)?).unwrap_or(3);
            let s6_lock_step = u8::try_from(param_turns(s6, 3)?).unwrap_or(2);
            let break_hate_reduce_bp = scaled_u32(
                sp3.params.get(1).copied().unwrap_or(20.0) * 100.0,
                "breakHateReduce",
                &raw.id,
            )?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::AntiCreatorAttack {
                        element: Element::Physical,
                        aoe: false,
                        use_part_locked: false,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        hate_gain_bp: param_bp(s1, 1)?,
                        energy_drain_ratio_bp: 0,
                        time_lock_value: 0,
                        time_lock_advance_step: 0,
                        clear_part_charge: 0,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::AntiCreatorAttack {
                        element: Element::Physical,
                        aoe: true,
                        use_part_locked: false,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        hate_gain_bp: param_bp(s2, 1)?,
                        energy_drain_ratio_bp: 0,
                        time_lock_value: 0,
                        time_lock_advance_step: 0,
                        clear_part_charge: 0,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::AntiCreatorAttack {
                        element: Element::Quantum,
                        aoe: false,
                        use_part_locked: true,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: 0,
                        hate_gain_bp: param_bp(s3, 2)?,
                        energy_drain_ratio_bp: param_bp(s3, 1)?,
                        time_lock_value: 0,
                        time_lock_advance_step: 0,
                        clear_part_charge: 2,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::AntiCreatorAttack {
                        element: Element::Imaginary,
                        aoe: false,
                        use_part_locked: true,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                        hate_gain_bp: param_bp(s4, 1)?,
                        energy_drain_ratio_bp: 0,
                        time_lock_value: s4_lock_val,
                        time_lock_advance_step: s4_lock_step,
                        clear_part_charge: 1,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::AntiCreatorAttack {
                        element: Element::Quantum,
                        aoe: true,
                        use_part_locked: false,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: 0,
                        hate_gain_bp: param_bp(s5, 2)?,
                        energy_drain_ratio_bp: param_bp(s5, 1)?,
                        time_lock_value: 0,
                        time_lock_advance_step: 0,
                        clear_part_charge: 2,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::AntiCreatorAttack {
                        element: Element::Imaginary,
                        aoe: false,
                        use_part_locked: true,
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                        hate_gain_bp: param_bp(s6, 1)?,
                        energy_drain_ratio_bp: 0,
                        time_lock_value: s6_lock_val,
                        time_lock_advance_step: s6_lock_step,
                        clear_part_charge: 1,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::AntiCreatorSkill07Charge,
                },
                EnemySkillPlan {
                    id: s8.id.clone(),
                    action: EnemySkillAction::AntiCreatorSkill08Unleash {
                        multiplier_bp: param_bp(s8, 0)?,
                        sp_hit_milli: sp_milli(s8)?,
                        hate_gain_bp: param_bp(s8, 1)?,
                        energy_drain_ratio_bp: param_bp(s8, 2)?,
                        time_lock_value: s4_lock_val,
                        time_lock_advance_step: s4_lock_step,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AntiCreatorCore),
                actions_per_turn: 1,
                summon_specs: vec!["4035020".into(), "4032060".into(), "4032070".into()],
                passive: EnemyPassiveKind::AntiCreatorCore {
                    dr_none_broken_bp: param_bp(sp2, 0)?,
                    dr_one_broken_bp: param_bp(sp2, 1)?,
                    phase1_hp_ratio_bp: param_bp(sp2, 2)?,
                    phase2_hp_ratio_bp: param_bp(sp2, 3)?,
                    phase3_hp_ratio_bp: param_bp(sp2, 4)?,
                    hate_tier_thresholds_bp: [
                        param_bp(sp1, 4)?,
                        param_bp(sp1, 0)?,
                        param_bp(sp1, 1)?,
                        param_bp(sp1, 2)?,
                    ],
                    break_hate_reduce_bp,
                },
                skills,
            }))
        }
        // 4035020 铁墓，反诺斯，灵知的葬仪: 1-phase Boss (Monster_W4_IronTombPhantom_00_Config).
        // Linked summon of 4035010 (triggers 「智识」的陨落 on Hate gain) or standalone Boss.
        "4035020" => {
            let sp1 = find_skill("403502001")?; // 「智识」的陨落
            let skills = vec![EnemySkillPlan {
                id: sp1.id.clone(),
                action: EnemySkillAction::IrontombFallOfErudition,
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::IrontombPhantom),
                actions_per_turn: 1,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::IrontombPhantom,
                skills,
            }))
        }
        // 4014010 蛮神，疯王，纷争的化身 (Monster_W4_Nikadory_00) — 2-phase Boss, 2 actions/turn.
        // Verified against MonsterTemplateConfig, MonsterConfig, Monster_W4_Nikadory_00_Config,
        // Monster_W4_Nikadory_00_AI, and MonsterSkillConfig (401401001..401401012):
        // - PassiveSkill01 城邦守护者 (401401011): params=[7, 0.1, 0.1, 0.15, 0.1, 0.01] (7 War Armor layers, 10% DR,
        //   10% break delay, 15% Max HP break DMG, 10% break Energy, 1% Max HP post-break hit DMG).
        // - PassiveSkill02 宁战死，毋荣归 (401401012): params=[0.3, 2, 0.1, 0.2, 0.6, 0.3] (30% Titan Body DR,
        //   max 2 Glory stacks, +10% DMG & +20% ERR per Glory, +60% next-attack DMG + 30% Imprisonment while holding Titan Body).
        // - Skill05 不磨不灭的灾厄 (401401009): params=[0.8, 12, 0.3, 0.15], 80% AoE Imaginary, 12 Titan Body layers,
        //   30% team Energy on Titan Body break, 15% Max HP self-DMG on break.
        // - Skill06 千邦荡平，万军成灰 (401401010): params=[22], 2200% Imaginary split evenly among all allies.
        "4014010" => {
            let s01 = find_skill("401401001")?; // Skill01 曾为苍穹的雷枪 params=[2.4], spHit=10
            let s11 = find_skill("401401002")?; // Skill11 撕裂大地的脊髓 params=[2.2, 1.8], spHit=10
            let s02 = find_skill("401401003")?; // Skill02 劈断冥河的湍流 params=[3.6], spHit=15
            let s12 = find_skill("401401004")?; // Skill12 将生者掀入死水 params=[4], spHit=15
            let s03 = find_skill("401401005")?; // Skill03 那战火漫无边际 params=[2.8, 3.2], spHit=10
            let s13 = find_skill("401401006")?; // Skill13 点燃高山的坟堆 params=[] (uses s03[1]=3.2), spHit=10
            let s04 = find_skill("401401007")?; // Skill04 那矛尖刺入天帷 params=[1.2, 5, 10], spHit=5
            let s14 = find_skill("401401008")?; // Skill14 令昼与夜都焚毁 params=[] (uses s04[0]=1.2, s04[2]=10), spHit=5
            let s05 = find_skill("401401009")?; // Skill05 不磨不灭的灾厄 params=[0.8, 12, 0.3, 0.15], spHit=5
            let s06 = find_skill("401401010")?; // Skill06 千邦荡平，万军成灰 params=[22], spHit=15
            let sp1 = find_skill("401401011")?; // PassiveSkill01 城邦守护者 params=[7, 0.1, 0.1, 0.15, 0.1, 0.01]
            let sp2 = find_skill("401401012")?; // PassiveSkill02 宁战死，毋荣归 params=[0.3, 2, 0.1, 0.2, 0.6, 0.3]
            let max_layers = u8::try_from(param_turns(sp1, 0)?).unwrap_or(7);
            let titan_layers = u8::try_from(param_turns(s05, 1)?).unwrap_or(12);
            let glory_max_stacks = u8::try_from(param_turns(sp2, 1)?).unwrap_or(2);
            let p1_bounces = u8::try_from(param_turns(s04, 1)?).unwrap_or(5);
            let p2_bounces = u8::try_from(param_turns(s04, 2)?).unwrap_or(10);
            let s04_mult = param_bp(s04, 0)?;
            let s04_sp = sp_milli(s04)?;
            let s14_sp = sp_milli(s14)?;
            let s11_sp = sp_milli(s11)?;
            let skills = vec![
                // 0: Skill01 曾为苍穹的雷枪
                EnemySkillPlan {
                    id: s01.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s01, 0)?,
                        sp_hit_milli: sp_milli(s01)?,
                        on_hit: None,
                    },
                },
                // 1: Skill11 撕裂大地的脊髓
                EnemySkillPlan {
                    id: s11.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Imaginary,
                        main_multiplier_bp: param_bp(s11, 0)?,
                        adjacent_multiplier_bp: param_bp(s11, 1)?,
                        sp_hit_milli: s11_sp,
                        adjacent_sp_hit_milli: s11_sp,
                        on_hit: None,
                    },
                },
                // 2: Skill02 劈断冥河的湍流
                EnemySkillPlan {
                    id: s02.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s02, 0)?,
                        sp_hit_milli: sp_milli(s02)?,
                        on_hit: None,
                    },
                },
                // 3: Skill12 将生者掀入死水
                EnemySkillPlan {
                    id: s12.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s12, 0)?,
                        sp_hit_milli: sp_milli(s12)?,
                        on_hit: None,
                    },
                },
                // 4: Skill03 那战火漫无边际
                EnemySkillPlan {
                    id: s03.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s03, 0)?,
                        sp_hit_milli: sp_milli(s03)?,
                        on_hit: None,
                    },
                },
                // 5: Skill13 点燃高山的坟堆
                EnemySkillPlan {
                    id: s13.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s03, 1)?,
                        sp_hit_milli: sp_milli(s13)?,
                        on_hit: None,
                    },
                },
                // 6: Skill04 那矛尖刺入天帷
                EnemySkillPlan {
                    id: s04.id.clone(),
                    action: EnemySkillAction::BounceAttack {
                        element: Element::Imaginary,
                        primary_multiplier_bp: s04_mult,
                        primary_sp_hit_milli: s04_sp,
                        bounce_count: p1_bounces.saturating_sub(1),
                        bounce_multiplier_bp: s04_mult,
                        bounce_sp_hit_milli: s04_sp,
                        on_hit: None,
                    },
                },
                // 7: Skill14 令昼与夜都焚毁
                EnemySkillPlan {
                    id: s14.id.clone(),
                    action: EnemySkillAction::BounceAttack {
                        element: Element::Imaginary,
                        primary_multiplier_bp: s04_mult,
                        primary_sp_hit_milli: s14_sp,
                        bounce_count: p2_bounces.saturating_sub(1),
                        bounce_multiplier_bp: s04_mult,
                        bounce_sp_hit_milli: s14_sp,
                        on_hit: None,
                    },
                },
                // 8: Skill05 不磨不灭的灾厄
                EnemySkillPlan {
                    id: s05.id.clone(),
                    action: EnemySkillAction::NikadorCalamity {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s05, 0)?,
                        sp_hit_milli: sp_milli(s05)?,
                        titan_layers,
                    },
                },
                // 9: Skill06 千邦荡平，万军成灰
                EnemySkillPlan {
                    id: s06.id.clone(),
                    action: EnemySkillAction::NikadorSplitJudgment {
                        element: Element::Imaginary,
                        total_multiplier_bp: param_bp(s06, 0)?,
                        sp_hit_milli: sp_milli(s06)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::NikadorBoss),
                actions_per_turn: 2,
                summon_specs: Vec::new(),
                passive: EnemyPassiveKind::NikadorBoss {
                    max_layers,
                    dr_bp: param_bp(sp1, 1)?,
                    break_delay_bp: param_u16_bp(sp1, 2)?,
                    break_damage_max_hp_bp: param_bp(sp1, 3)?,
                    break_energy_ratio_bp: param_bp(sp1, 4)?,
                    post_break_damage_max_hp_bp: param_bp(sp1, 5)?,
                    titan_dr_bp: param_bp(sp2, 0)?,
                    glory_max_stacks,
                    titan_next_dmg_bp: param_bp(sp2, 4)?,
                    titan_break_delay_bp: param_u16_bp(sp2, 5)?,
                    titan_break_energy_bp: param_bp(s05, 2)?,
                    titan_break_self_dmg_bp: param_bp(s05, 3)?,
                },
                skills,
            }))
        }
        // 4014030 冥魂渡者，死龙残躯，玻吕刻斯 (Monster_W4_Pollux_00) — 2-phase Boss, 1 action/turn,
        // spawns 2 shared-HP arms (4012070 & 4012071 哀悯长臂) on wave start.
        // Verified against MonsterTemplateConfig, MonsterConfig, Monster_W4_Pollux_00_Config,
        // Monster_W4_Pollux_00_AI, and MonsterSkillConfig (401403001..401403008).
        "4014030" => {
            let s01 = find_skill("401403001")?; // Skill01 沦殁者攫手挽留 params=[3, 0.15, 0.5, 1], spHit=5
            let s02 = find_skill("401403002")?; // Skill02 长眠者厚土安葬 params=[8, 0.1, 0.5, 2], spHit=5
            let s03 = find_skill("401403003")?; // Skill03 辞世者临别哀悼 params=[0.3], spHit=5
            let s04 = find_skill("401403004")?; // Skill04 苦涩送来迟到的死讯 params=[1, 3], spHit=5
            let s05 = find_skill("401403005")?; // Skill05 于痛苦的芬芳中死去 params=[0.05, 1, 1.2, 11, 0.5, 0.9], spHit=5
            let s06 = find_skill("401403006")?; // Skill06 死亡想要更多的死亡 params=[0.3, 0.15, 0.5, 1, 2, 1], spHit=5
            let sp1 = find_skill("401403007")?; // PassiveSkill01 濒死之梦，浓烟似墨 params=[1, 0.6, 0.45, 1, 1, 5]
            let sp2 = find_skill("401403008")?; // PassiveSkill02 汝不能停步等候死神 params=[0.65, 0.5, 1, 0.12, 0.9]
            let arm_turns = u8::try_from(param_turns(s04, 1)?).unwrap_or(3);
            let fragrance_hits_to_end = u8::try_from(param_turns(sp1, 5)?).unwrap_or(5);
            let skills = vec![
                // 0: Skill01 沦殁者攫手挽留
                EnemySkillPlan {
                    id: s01.id.clone(),
                    action: EnemySkillAction::PolluxDecaySingle {
                        multiplier_bp: param_bp(s01, 0)?,
                        decay_max_hp_bp: param_bp(s01, 1)?,
                        hp_threshold_bp: param_bp(s01, 2)?,
                        sp_hit_milli: sp_milli(s01)?,
                    },
                },
                // 1: Skill02 长眠者厚土安葬
                EnemySkillPlan {
                    id: s02.id.clone(),
                    action: EnemySkillAction::PolluxDecaySplitAoe {
                        total_multiplier_bp: param_bp(s02, 0)?,
                        decay_max_hp_bp: param_bp(s02, 1)?,
                        hp_threshold_bp: param_bp(s02, 2)?,
                        sp_hit_milli: sp_milli(s02)?,
                    },
                },
                // 2: Skill03 辞世者临别哀悼
                EnemySkillPlan {
                    id: s03.id.clone(),
                    action: EnemySkillAction::PolluxDecayRandomThree {
                        decay_max_hp_bp: param_bp(s03, 0)?,
                        sp_hit_milli: sp_milli(s03)?,
                    },
                },
                // 3: Skill04 苦涩送来迟到的死讯
                EnemySkillPlan {
                    id: s04.id.clone(),
                    action: EnemySkillAction::PolluxEmpowerArms {
                        advance_bp: param_u16_bp(s04, 0)?,
                        turns: arm_turns,
                    },
                },
                // 4: Skill05 于痛苦的芬芳中死去
                EnemySkillPlan {
                    id: s05.id.clone(),
                    action: EnemySkillAction::PolluxEnterFragrance {
                        leave_hp_ratio_bp: param_bp(s05, 0)?,
                        sp_hit_milli: sp_milli(s05)?,
                    },
                },
                // 5: Skill06 死亡想要更多的死亡
                EnemySkillPlan {
                    id: s06.id.clone(),
                    action: EnemySkillAction::PolluxDeathDesiresMore {
                        base_decay_bp: param_bp(s06, 0)?,
                        slumber_bonus_decay_bp: param_bp(s06, 1)?,
                        slumber_delay_bp: param_u16_bp(s06, 2)?,
                        entangle_chance_bp: param_bp(s06, 3)?,
                        sp_hit_milli: sp_milli(s06)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::PolluxBoss),
                actions_per_turn: 1,
                summon_specs: vec!["4012070".into(), "4012071".into()],
                passive: EnemyPassiveKind::PolluxBoss {
                    init_dr_bp: param_bp(sp2, 4)?,
                    fragrance_speed_bp: param_bp(sp1, 1)?,
                    pool_fill_team_hp_bp: param_bp(sp1, 2)?,
                    fragrance_hits_to_end,
                    exit_heal_bp: param_bp(sp1, 2)?,
                    exit_self_dmg_bp: 1_500,
                    thirst_dot_bp: param_bp(sp2, 3)?,
                    slumber_dr_bp: param_bp(s05, 4)?,
                    slumber_heal_threshold_bp: param_bp(sp2, 1)?,
                },
                skills,
            }))
        }
        // 4044010 第一位天才，隐德来希，赞达尔 (Monster_W4_Theoroi_00):
        // Single HP bar MultiForm Boss, 2 actions/turn (OneMorePerTurn).
        // Form 1 (演化形态): Skill01 天球偏移论 (200%/200% Quantum Blast, SP 10),
        // Skill02 潜能实现猜想 (+30% DMG, 50% Max HP turn-start heal, immediate advance),
        // Skill03 智识的二律背反 (200% Quantum Single, SP 10, 100% advance, cleanse CC, 1t Antinomy: activate Ult, 50% Max HP shield-first non-lethal on Ult, restore energy if unused),
        // Skill04 虚数几何演绎法 (6-hit 48% Quantum Bounce, SP 5),
        // Skill05 SET 论证方法=黑潮 (triggered on 4 spawns -> Form 2 + Black Tide summons + +50% vuln stack).
        // Form 2 (论证形态): Skill11 DEL 入侵变量 (250%/200% Quantum Blast, SP 10),
        // Skill12 DEFRAG 生命优化 (teammates gain permanent FastAction + 20% Max HP drain/action while Form 2),
        // Skill13 创生&&毁灭 (300% Quantum to 2 allies, SP 10, 100% advance, cleanse CC, 1t Antinomy),
        // Skill14 FORMAT 故障空间 (6-hit 60% Quantum Bounce, SP 5),
        // Skill16 求解：第一因之果 (triggered on 10 defeats -> 1800%*(1+0.5*(count-1)) shared Quantum AoE, SP 15, Entangle up to count targets -> Form 1 + +50% vuln stack).
        "4044010" => {
            let s1 = find_skill("404401001")?; // 天球偏移论 params=[2, 2], spHit=10
            let s2 = find_skill("404401002")?; // 潜能实现猜想 params=[0.3, 0.5]
            let s3 = find_skill("404401003")?; // 智识的二律背反 params=[2, 1, 0.5], spHit=10
            let s4 = find_skill("404401004")?; // 虚数几何演绎法 params=[0.48], spHit=5
            let s5 = find_skill("404401005")?; // SET 论证方法=黑潮 params=[]
            let s11 = find_skill("404401006")?; // DEL 入侵变量 params=[2.5, 2], spHit=10
            let s12 = find_skill("404401007")?; // DEFRAG 生命优化 params=[0.2]
            let s13 = find_skill("404401008")?; // 创生&&毁灭 params=[3], spHit=10
            let s14 = find_skill("404401009")?; // FORMAT 故障空间 params=[0.6], spHit=5
            let s16 = find_skill("404401010")?; // 求解：第一因之果 params=[18, 0.5, 1, 0.5, 0.6, 1], spHit=15
            let p1 = find_skill("404401011")?; // 秘所思公理 params=[4, 0.7]
            let p2 = find_skill("404401012")?; // 逻各斯ALG params=[0.4, 10, 10, 1]
            let p3 = find_skill("404401013")?; // 化形公式 params=[0.4, 0, 0.5, 1, 1.5, 5]
            let s3_duration = u8::try_from(param_turns(s3, 1)?).unwrap_or(1);
            let s3_hp_loss_bp = param_bp(s3, 2)?;
            let phase1_threshold = u8::try_from(param_turns(p1, 0)?).unwrap_or(4);
            let phase2_threshold = u8::try_from(param_turns(p2, 1)?).unwrap_or(10);
            let form_switch_vuln_bp = param_bp(p3, 2)?;
            let form_switch_max_stacks = u8::try_from(param_turns(p3, 5)?).unwrap_or(5);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Quantum,
                        main_multiplier_bp: param_bp(s1, 0)?,
                        adjacent_multiplier_bp: param_bp(s1, 1)?,
                        sp_hit_milli: sp_milli(s1)?,
                        adjacent_sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::ZandarPotentialRealize {
                        damage_bp: param_bp(s2, 0)?,
                        heal_bp: param_bp(s2, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::ZandarAntinomy {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        target_count: 1,
                        duration_turns: s3_duration,
                        ult_hp_loss_bp: s3_hp_loss_bp,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::BounceAttack {
                        element: Element::Quantum,
                        primary_multiplier_bp: param_bp(s4, 0)?,
                        primary_sp_hit_milli: sp_milli(s4)?,
                        bounce_count: 5,
                        bounce_multiplier_bp: param_bp(s4, 0)?,
                        bounce_sp_hit_milli: sp_milli(s4)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::ZandarSwitchToPhase2,
                },
                EnemySkillPlan {
                    id: s11.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Quantum,
                        main_multiplier_bp: param_bp(s11, 0)?,
                        adjacent_multiplier_bp: param_bp(s11, 1)?,
                        sp_hit_milli: sp_milli(s11)?,
                        adjacent_sp_hit_milli: sp_milli(s11)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s12.id.clone(),
                    action: EnemySkillAction::ZandarDefragOptimize {
                        law_hp_loss_bp: param_bp(s12, 0)?,
                    },
                },
                EnemySkillPlan {
                    id: s13.id.clone(),
                    action: EnemySkillAction::ZandarAntinomy {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s13, 0)?,
                        sp_hit_milli: sp_milli(s13)?,
                        target_count: 2,
                        duration_turns: s3_duration,
                        ult_hp_loss_bp: s3_hp_loss_bp,
                    },
                },
                EnemySkillPlan {
                    id: s14.id.clone(),
                    action: EnemySkillAction::BounceAttack {
                        element: Element::Quantum,
                        primary_multiplier_bp: param_bp(s14, 0)?,
                        primary_sp_hit_milli: sp_milli(s14)?,
                        bounce_count: 5,
                        bounce_multiplier_bp: param_bp(s14, 0)?,
                        bounce_sp_hit_milli: sp_milli(s14)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s16.id.clone(),
                    action: EnemySkillAction::ZandarFirstCause {
                        element: Element::Quantum,
                        base_total_multiplier_bp: param_bp(s16, 0)?,
                        per_stack_bonus_bp: param_bp(s16, 1)?,
                        sp_hit_milli: sp_milli(s16)?,
                        entangle_chance_bp: param_bp(s16, 2)?,
                        entangle_delay_bp: param_u16_bp(s16, 3)?,
                        entangle_dmg_bp: param_bp(s16, 4)?,
                        entangle_turns: param_turns(s16, 5)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::ZandarBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "4012010".into(),
                    "4012010".into(),
                    "4012010".into(),
                    "4012010".into(),
                    "4032010".into(),
                    "4032010".into(),
                    "4032030".into(),
                    "4032030".into(),
                ],
                passive: EnemyPassiveKind::ZandarEntelechy {
                    phase1_spawn_threshold: phase1_threshold,
                    phase2_defeat_threshold: phase2_threshold,
                    form_switch_vuln_bp,
                    form_switch_max_stacks,
                },
                skills,
            }))
        }
        // 4064010 金血忆灵•裁定忘却之形 (Monster_W4_Serpent_01):
        // 2-phase Boss, 2 actions/turn (OneMorePerTurn), 4 toughness bars (StanceCount=4, 120/bar).
        // Skill01 罪血嚼齿 (450% Imaginary Single, SP 10; shielded target -> self -60 toughness floor 1),
        // Skill02 执刑就位 (summon 2x 4062010 执行队; each death -> Boss -60 toughness),
        // Skill03 罪血眈视 (+50% SPD 3t, lock non-memosprite ally, AttackFlag=1, +1 extra action),
        // Skill04 罪血锯刑 (600% Imaginary Single, SP 15, Corrosion 50%/20%/50%; shielded -> self -60 toughness floor 1),
        // Skill05 罪血钳刑 (400% Imaginary AoE, SP 10, Corrosion 50%/20%/50%),
        // Skill06 指名祸首 (P2 Charge 备刑, mark 首犯, ends turn),
        // Skill07 罪血枭首 (P2 1400% 首犯 / 450% others Imaginary AoE, SP 15; 50% unshielded DMG -> 罪血腐蚀 DoT),
        // Passive 决狱从速 (-50% DMG taken unbroken; full 4-bar break -> +200% delay, 20% Max HP self Imaginary DMG, +50% vuln while broken).
        "4064010" => {
            let s1 = find_skill("406401001")?; // 罪血嚼齿 params=[4.5, 180, 0], spHit=10
            let s2 = find_skill("406401002")?; // 执刑就位 params=[0.1, 2, 180, 0.5]
            let s3 = find_skill("406401003")?; // 罪血眈视 params=[0.5, 0, 3]
            let s4 = find_skill("406401004")?; // 罪血锯刑 params=[6, 180], spHit=15
            let s5 = find_skill("406401005")?; // 罪血钳刑 params=[4, 0.5, 0.2, 0.5], spHit=10
            let s6 = find_skill("406401006")?; // 指名祸首 params=[1]
            let s7 = find_skill("406401007")?; // 罪血枭首 params=[14, 4.5, 0.5], spHit=15
            let sp = find_skill("406401008")?; // 决狱从速 params=[0.5, 2, 0.5, 0.2]
            let s1_self_tough = u16::try_from(scaled_u32(
                s1.params.get(1).copied().unwrap_or(180.0) / 3.0,
                "skillParam",
                &raw.id,
            )?)
            .unwrap_or(60);
            let s2_count = u8::try_from(param_turns(s2, 1)?).unwrap_or(2);
            let s2_death_tough = u16::try_from(scaled_u32(
                s2.params.get(2).copied().unwrap_or(180.0) / 3.0,
                "skillParam",
                &raw.id,
            )?)
            .unwrap_or(60);
            let s4_self_tough = u16::try_from(scaled_u32(
                s4.params.get(1).copied().unwrap_or(180.0) / 3.0,
                "skillParam",
                &raw.id,
            )?)
            .unwrap_or(60);
            let corrosion_transfer_bp = param_bp(s5, 1)?;
            let corrosion_heal_bp = param_bp(s5, 2)?;
            let corrosion_strongth_bp = param_bp(s5, 3)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::JudgeOfOblivionBite {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        shield_self_toughness: s1_self_tough,
                        corrosion_transfer_bp: 0,
                        corrosion_heal_bp: 0,
                        corrosion_strongth_bp: 0,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::JudgeOfOblivionSummon {
                        summon_count: s2_count,
                        death_toughness: s2_death_tough,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::JudgeOfOblivionGaze {
                        speed_bonus_bp: param_bp(s3, 0)?,
                        duration_turns: u8::try_from(param_turns(s3, 2)?).unwrap_or(3),
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::JudgeOfOblivionBite {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                        shield_self_toughness: s4_self_tough,
                        corrosion_transfer_bp,
                        corrosion_heal_bp,
                        corrosion_strongth_bp,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::JudgeOfOblivionPincers {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                        corrosion_transfer_bp,
                        corrosion_heal_bp,
                        corrosion_strongth_bp,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::JudgeOfOblivionIndict,
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::JudgeOfOblivionBehead {
                        element: Element::Imaginary,
                        prime_multiplier_bp: param_bp(s7, 0)?,
                        other_multiplier_bp: param_bp(s7, 1)?,
                        sp_hit_milli: sp_milli(s7)?,
                        sin_blood_dot_ratio_bp: param_bp(s7, 2)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::JudgeOfOblivionBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "4062010".into(),
                    "4062010".into(),
                    "4062010".into(),
                    "4062010".into(),
                ],
                passive: EnemyPassiveKind::JudgeOfOblivionPassive {
                    stance_layers: 4,
                    unbroken_dr_bp: param_bp(sp, 0)?,
                    break_delay_bp: param_u16_bp(sp, 1)?,
                    broken_vuln_bp: param_bp(sp, 2)?,
                    break_self_dmg_bp: param_bp(sp, 3)?,
                    execution_death_toughness: s2_death_tough,
                },
                skills,
            }))
        }
        // 5014010 火花大会@Official (Monster_W5_Vtuber_00):
        // 2-phase Planarcadia boss with 连麦PK (duelist + sub-battlefield 直播小助手 + main-stage 1号/2号输出端).
        "5014010" => {
            let s1 = find_skill("501401001")?; // 网络对线！ params=[3.5], spHit=10
            let s2 = find_skill("501401002")?; // 节奏带起来！ params=[3.5], spHit=10
            let s3 = find_skill("501401003")?; // 抬你上麦！ params=[0.6, 0, 4, 0.3, 0.6, 0.3]
            let s4 = find_skill("501401004")?; // 推流 params=[0.25, 0.25, 1]
            let s6 = find_skill("501401006")?; // 开始控评！ params=[1, 2, 6, 1, 20, 6, 0.5, 0.5, 0.5]
            let s7 = find_skill("501401008")?; // 弹幕满载！ params=[12, 2, 0.1, 2, 1.2, 1, 0.5, 0.5]
            let sp1 = find_skill("501401009")?; // 好感度调整 params=[4, 0.2, 0.4]
            let sp2 = find_skill("501401010")?; // 粉丝的狂欢 params=[0.75]
            let main_dr_bp = param_bp(sp2, 0)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::SparkleConOpenPk { main_dr_bp },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::SparkleConPushStream {
                        advance_bp: param_u16_bp(s4, 0)?,
                        dmg_boost_bp: param_bp(s4, 1)?,
                        turns: param_u32(s4, 2)?.max(1),
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::SparkleConBoss),
                actions_per_turn: 2,
                summon_specs: vec!["5012070".into(), "5012080".into(), "5014011".into()],
                passive: EnemyPassiveKind::SparkleConBoss {
                    main_dr_bp,
                    hp_advance_threshold_bp: param_bp(s3, 0)?,
                    max_popularity: param_u32(sp1, 0)? as u8,
                    popularity_advance_bp: param_u16_bp(sp1, 1)?,
                    reward_dmg_per_stack_bp: param_bp(sp1, 1)?,
                    pk_win_vuln_bp: param_bp(s6, 6)?,
                    pk_win_delay_bp: param_u16_bp(s6, 7)?,
                    pk_win_sp: param_u32(s6, 1)?,
                    pk_win_aha_punchline: param_u32(s6, 4)?,
                    pk_p1_fail_mult_bp: param_bp(s6, 2)?,
                    pk_p1_fail_entangle_delay_bp: param_u16_bp(s6, 8)?,
                    pk_p2_fail_base_mult_bp: param_bp(s7, 1)?.saturating_add(param_bp(s7, 5)?),
                    pk_p2_fail_bonus_mult_bp: param_bp(s7, 1)?.saturating_add(param_bp(s7, 5)?),
                },
                skills,
            }))
        }
        // 5014020 合金机铠•帕姆王 (Monster_W5_Pam_00):
        // 2-phase Planarcadia boss with 蒸汽洗涤/长效抗菌, 会场秩序维持 countdown, 合金保姆, 劳动最快乐！, 摩拳擦掌.
        "5014020" => {
            let s1 = find_skill("501402001")?; // 灵魂修正剪 params=[3, 0], spHit=10
            let s2 = find_skill("501402002")?; // 无死角洗涤 params=[3, 3], spHit=10
            let s3 = find_skill("501402003")?; // 高温消毒模式 params=[0.3, 2, 0.3, 0.1, 2, 0.45]
            let s4 = find_skill("501402004")?; // 强效肥皂泡 params=[1.5, 1, 0.02, 5, 2, 1], spHit=10
            let s5 = find_skill("501402005")?; // 值日准备中… params=[]
            let s6 = find_skill("501402006")?; // 饱和式大扫除！ params=[5, 8], spHit=15
            let sp1 = find_skill("501402008")?; // 洗地机之乱 params=[20, 0.55, 0, 10, 0.6, 0.8]
            let steam_dmg_boost_bp = param_bp(s3, 0)?;
            let steam_stacks = param_u32(s3, 1)? as u8;
            let steam_dr_bp = param_bp(s3, 2)?;
            let steam_exit_dmg_bp = param_bp(s3, 3)?;
            let labor_true_dmg_bp = param_bp(s4, 2)?;
            let labor_punchline = param_u32(s4, 3)?;
            let labor_turns = param_u32(s4, 4)? as u8;
            let labor_sp = param_u32(s4, 5)?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::PomPomKingAoEPunchline {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        punchline: param_u32(s2, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::PomPomKingSteamWash {
                        dmg_boost_bp: steam_dmg_boost_bp,
                        stacks: steam_stacks,
                        dr_bp: steam_dr_bp,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::PomPomKingSoapBubbles {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                        punchline: param_u32(s4, 1)?,
                        labor_turns,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::PomPomKingPrepareDuty,
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::PomPomKingSaturatedClean {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                        punchline: param_u32(s6, 1)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::PomPomKingBoss),
                actions_per_turn: 2,
                summon_specs: vec!["5012120".into(), "5012120".into()],
                passive: EnemyPassiveKind::PomPomKingBoss {
                    nanny_charge_threshold: param_u32(sp1, 0)?,
                    nanny_true_dmg_bp: param_u32(sp1, 3)?.saturating_mul(100),
                    steam_dmg_boost_bp,
                    steam_stacks,
                    steam_dr_bp,
                    steam_exit_dmg_bp,
                    labor_true_dmg_bp,
                    labor_punchline,
                    labor_turns,
                    labor_sp,
                },
                skills,
            }))
        }
        // 5014030 始作画者，无量塔绘世 (Monster_W5_Painter_00):
        // 2-phase Boss, 2 actions/turn (OneMore), summons up to 2x 502302001 吞神子嗣.
        "5014030" => {
            let s1 = find_skill("501403001")?; // 余烬赤绘 params=[3], spHit=10
            let s2 = find_skill("501403002")?; // 炼狱无惨绘 params=[4, 2, 1], spHit=15
            let s3 = find_skill("501403003")?; // 炼狱无惨绘•艳墨 params=[4, 2, 1], spHit=15
            let s5 = find_skill("501403005")?; // 空想异魔画 params=[0, 0.5, 0.01, 0.05, 1, 0.1]
            let s6 = find_skill("501403006")?; // 绝景•吞天无量塔 params=[4, 2, 1, 2, 0], spHit=15
            let sp = find_skill("501403007")?; // 怨火无消 params=[0.7, 0.3, 0.33, 2, 0.3]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::MurataPainterEmberSingle {
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::MurataPainterInfernoSingle {
                        multiplier_bp: param_bp(s2, 0)?,
                        inferno_turns: u8::try_from(param_turns(s2, 1)?).unwrap_or(2),
                        inferno_chance_bp: param_bp(s2, 2)?,
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::MurataPainterInfernoDual {
                        multiplier_bp: param_bp(s3, 0)?,
                        inferno_turns: u8::try_from(param_turns(s3, 1)?).unwrap_or(2),
                        inferno_chance_bp: param_bp(s3, 2)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::MurataPainterSummonEnhance {
                        hp_per_stack_bp: param_bp(s5, 1)?,
                        dmg_per_stack_bp: param_bp(s5, 5)?,
                        death_boss_hp_bp: param_bp(s5, 3)?,
                        death_sp_gain: u8::try_from(param_turns(s5, 4)?).unwrap_or(1),
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::MurataPainterSkyTowerAoe {
                        multiplier_bp: param_bp(s6, 0)?,
                        inferno_turns: u8::try_from(param_turns(s6, 1)?).unwrap_or(2),
                        inferno_chance_bp: param_bp(s6, 2)?,
                        sp_hit_milli: sp_milli(s6)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::MurataPainterBoss),
                actions_per_turn: 2,
                summon_specs: vec!["502302001".into(), "502302001".into()],
                passive: EnemyPassiveKind::MurataPainterInferno {
                    extinguish_fail_ratio_bp: param_bp(sp, 0)?,
                    endure_dr_bp: param_bp(sp, 1)?,
                    extinguish_chance_bp: param_bp(sp, 2)?,
                    turn_start_ratio_bp: param_bp(sp, 3)?,
                    endure_turns: 1,
                },
                skills,
            }))
        }
        // 5024010 极乐颠倒•邪愿莲华主 (Monster_W5_Ripper_00):
        // 2-phase Boss, 2 actions/turn (OneMore), summons up to 4x 5022010 邪愿莲华.
        "5024010" => {
            let s1 = find_skill("502401001")?; // 空裂刺蕊 params=[4], spHit=15
            let s3 = find_skill("502401003")?; // 凶梦汲取 params=[0.2, 0.005], spHit=10
            let s4 = find_skill("502401004")?; // 邪愿散华 params=[2, 6, 3, 2, 2, 0.25, 0.75, 0.8, 2, 2], spHit=10
            let s5 = find_skill("502401005")?; // 待放 params=[]
            let s6 = find_skill("502401006")?; // 极乐之拥 params=[6, 1, 2, 2, 0.1, 10], spHit=20
            let sp = find_skill("502401007")?; // 笑止 params=[6, 0.2, 5, 0.1, 10, 2]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::EvilLotusSpikeSingle {
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::EvilLotusDrainAoe {
                        drain_max_hp_bp: param_bp(s3, 0)?,
                        boss_heal_max_hp_bp: param_bp(s3, 1)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::EvilLotusScatterPetals {
                        multiplier_bp: param_bp(s4, 0)?,
                        puppet_threshold: u8::try_from(param_turns(s4, 1)?).unwrap_or(6),
                        init_stacks: u8::try_from(param_turns(s4, 2)?).unwrap_or(3),
                        turn_start_stacks: u8::try_from(param_turns(s4, 3)?).unwrap_or(2),
                        target_count: u8::try_from(param_turns(s4, 4)?).unwrap_or(2),
                        crit_punchline_chance_bp: param_bp(s4, 5)?,
                        severance_crit_dmg_bp: param_bp(s4, 7)?,
                        severance_turns: param_turns(s4, 8)?,
                        puppet_turns: u8::try_from(param_turns(s4, 9)?).unwrap_or(2),
                        sp_hit_milli: sp_milli(s4)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::EvilLotusCharge,
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::EvilLotusEmbraceAoe {
                        multiplier_bp: param_bp(s6, 0)?,
                        puppet_turns: u8::try_from(param_turns(s6, 2)?).unwrap_or(2),
                        sp_hit_milli: sp_milli(s6)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::EvilLotusBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "5022010".into(),
                    "5022010".into(),
                    "5022010".into(),
                    "5022010".into(),
                ],
                passive: EnemyPassiveKind::EvilLotusLaughStop {
                    defeat_threshold: u8::try_from(param_turns(sp, 0)?).unwrap_or(6),
                    vuln_bp: param_bp(sp, 1)?,
                    vuln_turns: param_turns(sp, 5)?,
                    bud_death_punchline: param_turns(sp, 2)?,
                    smile_dmg_per_stack_bp: param_bp(sp, 3)?,
                    smile_max_stacks: u8::try_from(param_turns(sp, 4)?).unwrap_or(10),
                },
                skills,
            }))
        }
        "5034010" => {
            // 5034010 堕神之血•亚婆离 (Monster_W5_Fallen_00): 2-phase Boss, summons 5032010 狂兽的胚芽.
            let s1 = find_skill("503401001")?; // 猎食标记 params=[5], spHit=10
            let s2 = find_skill("503401002")?; // 饥饿的鸣响 params=[1.8], spHit=10
            let s3 = find_skill("503401003")?; // 宏观生态系统 params=[0.1, 2, 0.04, 5]
            let s4 = find_skill("503401004")?; // 万物于我之中 params=[5, 0.1], spHit=20
            let p1 = find_skill("503401005")?; // 集群连带应激 params=[0.08, 0.7, ..., 66]
            let p2 = find_skill("503401006")?; // 兽瞳百相 params=[0.7, ..., 1, 0.5, ..., 40]
            let p3 = find_skill("503401007")?; // 胎儿之梦 params=[3, 2, 3, 0.02]
            let p4 = find_skill("503401008")?; // 血脑屏障 params=[0.3, 0.2, 0.98, 1]
            let decay_threshold = u8::try_from(param_turns(p3, 0)?).unwrap_or(3);
            let phantom_turns = u8::try_from(param_turns(p3, 1)?).unwrap_or(2);
            let s3_max_stacks = u8::try_from(param_turns(s3, 3)?).unwrap_or(5);
            let phase1_mitosis_speed = param_turns(p1, 9)?.max(1);
            let phase2_mitosis_speed = param_turns(p2, 9)?.max(1);
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::ApoliHuntMark {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        decay_threshold,
                        phantom_turns,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::ApoliHungerRoar {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::ApoliMacroEcosystem {
                        dmg_bonus_bp: param_bp(s3, 0)?,
                        dmg_turns: param_turns(s3, 1)?,
                        heal_ratio_bp: param_bp(s3, 2)?,
                        max_stacks: s3_max_stacks,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::ApoliAllInMe {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                        hp_drain_bp: param_bp(s4, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: "503401005_ritual".into(),
                    action: EnemySkillAction::ApoliPhase1Ritual,
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::ApoliBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "5032010".into(),
                    "5032010".into(),
                    "5032010".into(),
                    "5032010".into(),
                ],
                passive: EnemyPassiveKind::ApoliFallenBlood {
                    phase1_hit_advance_bp: param_bp(p1, 0)?,
                    barrier_hp_threshold_bp: param_bp(p1, 1)?,
                    barrier_dr_bp: param_bp(p4, 2)?,
                    barrier_speed_bp: param_bp(p2, 5)?,
                    barrier_break_dmg_bp: param_bp(p4, 0)?,
                    instability_per_charge_bp: param_bp(p4, 1)?,
                    sprout_death_hp_loss_bp: param_bp(p3, 3)?,
                    eye_trigger_count: 3,
                    ultimate_multiplier_bp: param_bp(s4, 0)?,
                    ultimate_sp_hit_milli: sp_milli(s4)?,
                    ultimate_hp_drain_bp: param_bp(s4, 1)?,
                    phase1_mitosis_speed,
                    phase2_mitosis_speed,
                },
                skills,
            }))
        }
        "8015030" => {
            // 8015030 万色返空主，归寂 (Monster_W5_AsatPramad_00): 3-phase Boss, summons 8012040 喜剧学家.
            let s1 = find_skill("801503001")?; // 存在的闹剧 params=[2.5], spHit=10
            let s2 = find_skill("801503002")?; // 讥讽的目光 params=[3.5], spHit=10
            let s1p3 = find_skill("801503003")?; // 虚无的愉悦 params=[2.5], spHit=10
            let s2p3 = find_skill("801503004")?; // 三重的蔑视 params=[3.5], spHit=10
            let s3 = find_skill("801503005")?; // 埋梗时刻 params=[3, 0.15, 5, 0.6, 0, 0], spHit=10
            let s4 = find_skill("801503006")?; // 爆梗狂欢 params=[5.6], spHit=10
            let s5 = find_skill("801503007")?; // 收束命运的博弈 params=[]
            let s6 = find_skill("801503008")?; // 清除存在的球戏 params=[3, 0.6], spHit=10
            let s7 = find_skill("801503009")?; // 愿此行终抵毁灭 params=[5.6], spHit=20
            let s8 = find_skill("801503010")?; // 令欢愉终归死寂 params=[5.6, 0.35], spHit=20
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::GuijiFarceAoe {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::GuijiMockingGaze {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                    },
                },
                EnemySkillPlan {
                    id: s1p3.id.clone(),
                    action: EnemySkillAction::GuijiFarceAoe {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1p3, 0)?,
                        sp_hit_milli: sp_milli(s1p3)?,
                    },
                },
                EnemySkillPlan {
                    id: s2p3.id.clone(),
                    action: EnemySkillAction::GuijiFarceAoe {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s2p3, 0)?,
                        sp_hit_milli: sp_milli(s2p3)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::GuijiSetupPunchline {
                        total_stacks: 4,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::GuijiDetonatePunchline {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                        stun_chance_bp: param_bp(s3, 3)?,
                        hp_drain_bp: param_bp(s3, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::GuijiFateGamble,
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::GuijiExistenceOrb {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                        stun_chance_bp: param_bp(s6, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::GuijiShowtimeUltimate {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s7, 0)?,
                        sp_hit_milli: sp_milli(s7)?,
                        hp_drain_bp: 0,
                    },
                },
                EnemySkillPlan {
                    id: s8.id.clone(),
                    action: EnemySkillAction::GuijiShowtimeUltimate {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s8, 0)?,
                        sp_hit_milli: sp_milli(s8)?,
                        hp_drain_bp: param_bp(s8, 1)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::GuijiBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "8012040".into(),
                    "8012040".into(),
                    "8012040".into(),
                    "8012040".into(),
                ],
                passive: EnemyPassiveKind::GuijiAsatPramad {
                    showtime_p2_multiplier_bp: param_bp(s7, 0)?,
                    showtime_p3_multiplier_bp: param_bp(s8, 0)?,
                    showtime_p3_hp_drain_bp: param_bp(s8, 1)?,
                    showtime_sp_hit_milli: sp_milli(s7)?,
                },
                skills,
            }))
        }
        // 8015012 诛尽杀绝的灭星兽 (Apocalyptic Shadow Doomsday Beast): 2 phases,
        // spawns 3 linked parts (8012146 Right Hand, 8013145 Antimatter Engine, 8012147 Left Hand).
        // Body is untargetable while any part is alive; damage to parts mirrors to body.
        // Defeating all 3 parts exposes & breaks body (破竹之势: +100% Vuln, full party Energy & SP).
        "8015012" => {
            let ex1 = find_skill("801501202")?; // params=[0.5, 1, 1.5, 0.5, 1, 1.5]
            let ex4 = find_skill("801501205")?; // params=[0.2, 0.05]
            let sp1 = find_skill("801501201")?; // params=[1, 1.5, 0.5, 0.6, 1, 15]
            let skills = vec![EnemySkillPlan {
                id: sp1.id.clone(),
                action: EnemySkillAction::AsDoomsdayCoreRecover,
            }];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AsDoomsdayCore),
                actions_per_turn: 1,
                summon_specs: vec!["8012146".into(), "8013145".into(), "8012147".into()],
                passive: EnemyPassiveKind::AsDoomsdayCore {
                    unbroken_dr_bp: param_bp(ex1, 0)?,
                    broken_vuln_bp: param_bp(ex1, 1)?,
                    broken_delay_bp: param_bp(ex1, 2)?,
                    tenacity_base_dr_bp: param_bp(ex4, 0)?,
                    tenacity_per_weak_bp: param_bp(ex4, 1)?,
                    collision_mult_bp: 12_000,
                    collision_delay_bp: param_u16_bp(sp1, 2)?,
                    collision_dot_bp: param_u16_bp(sp1, 3)?,
                },
                skills,
            }))
        }
        // 8025011 遮天蔽日的噬星蠹 (Apocalyptic Shadow Starcrusher Swarm King): 2 phases,
        // 2 actions/turn, 3 toughness layers, Swarm Eggs (虫卵), summons 8022031 / 8022021.
        "8025011" => {
            let s1 = find_skill("802501101")?; // 王虫炮 params=[3.5], spHit=10
            let s2 = find_skill("802501102")?; // 辐裂蛰毒 params=[3, 0.5, 0.6, 1, 0], spHit=15
            let s3 = find_skill("802501103")?; // 热解死光 params=[4.5, 3.5, ...], spHit=10
            let s7 = find_skill("802501104")?; // 同类相食 params=[0.4]
            let s4 = find_skill("802501105")?; // params=[0, 3, 0.1, 3, 10, 60]
            let s6 = find_skill("802501106")?; // 坍星之卵 params=[6], spHit=20
            let s5 = find_skill("802501107")?; // 筑巢育卵 params=[0, 0.05], delayRatio=1.25
            let s8 = find_skill("802501108")?; // Phase2 HP ratio params=[1]
            let sp = find_skill("802501109")?; // PassiveSkill01 params=[0.15, 1, 0.1, 3, 10, 60]
            let ex1 = find_skill("802501111")?; // 破竹之势 params=[0.5, 1, 1.5]
            let sp2 = find_skill("802501116")?; // 无限繁殖 params=[3, 0, 0, 7, 3, 150]
            let s3_sp = sp_milli(s3)?;
            let break_vuln_stacks = u8::try_from(param_turns(s4, 1)?).unwrap_or(3);
            let break_vuln_max_stacks = u8::try_from(param_turns(s4, 4)?).unwrap_or(10);
            let deathrattle_toughness =
                u16::try_from(scaled_u32(sp.params[5] / 3.0, "toughness", &raw.id)?).map_err(
                    |_| BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id)),
                )?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Quantum,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::AsStarcrusherRadiantVenom {
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        entangle_delay_bp: param_u16_bp(s2, 1)?,
                        entangle_dot_bp: param_u16_bp(s2, 2)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Quantum,
                        main_multiplier_bp: param_bp(s3, 0)?,
                        adjacent_multiplier_bp: param_bp(s3, 1)?,
                        sp_hit_milli: s3_sp,
                        adjacent_sp_hit_milli: s3_sp,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::AsStarcrusherCannibalism {
                        growth_atk_bp: param_bp(s7, 0)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::AsStarcrusherNestCharge {
                        eggs_gain: u8::try_from(param_turns(sp2, 0)?).unwrap_or(3),
                        next_turn_delay_ratio_bp: 12_500,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::AsStarcrusherCollapseAoe {
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AsStarcrusherBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "8022031".into(),
                    "8022031".into(),
                    "8022031".into(),
                    "8022031".into(),
                    "8022021".into(),
                    "8022021".into(),
                    "8022021".into(),
                    "8022021".into(),
                ],
                passive: EnemyPassiveKind::AsStarcrusherBoss {
                    phase2_max_hp_ratio_bp: param_bp(s8, 0)?,
                    stance_layers: 3,
                    unbroken_dr_bp: param_bp(ex1, 0)?,
                    broken_vuln_bp: param_bp(ex1, 1)?,
                    broken_delay_bp: param_bp(ex1, 2)?,
                    turn_end_eggs: u8::try_from(param_turns(sp2, 0)?).unwrap_or(3),
                    max_eggs: u8::try_from(param_turns(sp2, 3)?).unwrap_or(7),
                    break_vuln_stacks,
                    break_vuln_per_stack_bp: param_bp(s4, 2)?,
                    break_vuln_max_stacks,
                    break_vuln_turns: param_turns(s4, 3)?,
                    deathrattle_max_hp_ratio_bp: param_bp(sp, 0)?,
                    deathrattle_toughness,
                    deathrattle_vuln_stacks: u8::try_from(param_turns(sp, 1)?).unwrap_or(1),
                    deathrattle_vuln_per_stack_bp: param_bp(sp, 2)?,
                    deathrattle_vuln_max_stacks: u8::try_from(param_turns(sp, 4)?).unwrap_or(10),
                    deathrattle_vuln_turns: param_turns(sp, 3)?,
                },
                skills,
            }))
        }
        // 1004014 无望冽风的幻灭者 (Apocalyptic Shadow Cocolia): 2 phases, 2 actions/turn.
        // Spawns Gepard (1004026) at battle start; Skill02 summons Ice Edges (1002015/1002016)
        // with weakness transfer (无望冽风) and Target Lock extra-casts (逃无可逃).
        "1004014" => {
            let s1 = find_skill("100401401")?; // 刺骨凝血的寒芒 params=[3], spHit=10
            let s2 = find_skill("100401402")?; // 漫长冰期的预兆
            let s3 = find_skill("100401403")?; // 无尽长冬的绝罚 params=[3.8], spHit=20
            let s4 = find_skill("100401404")?; // 永囚于此的白霜 params=[1.8, 0.5, 1, 2], spHit=10
            let s5 = find_skill("100401405")?; // 雪国圣徒的烈怒 params=[0.3]
            let s7 = find_skill("100401406")?; // 碎冰震荡 params=[2, 1], spHit=10
            let sp1 = find_skill("100401407")?; // 愈寒愈烈 params=[..., 0.5]
            let ex1 = find_skill("100401410")?; // 破竹之势 params=[0.5, 1, 1.5]
            let ex2 = find_skill("100401411")?; // 无望冽风 params=[2.2, 0.9, 60]
            let ex4 = find_skill("100401413")?; // 坚韧之志 params=[0.2, 0.05]
            let ice_edge_death_toughness =
                u16::try_from(scaled_u32(ex2.params[2] / 3.0, "toughness", &raw.id)?).map_err(
                    |_| BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id)),
                )?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::AsCocoliaSingleWithExtra {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        freeze_chance_bp: 0,
                        freeze_turns: 0,
                        freeze_dot_bp: 0,
                        imprison_chance_bp: 0,
                        imprison_delay_bp: 0,
                        imprison_slow_bp: 0,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::AsCocoliaSummonIceEdges,
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::AsCocoliaUltimateAoe {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::AsCocoliaSingleWithExtra {
                        element: Element::Ice,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                        freeze_chance_bp: 10_000,
                        freeze_turns: param_turns(s4, 2)?,
                        freeze_dot_bp: param_u16_bp(s4, 1)?,
                        imprison_chance_bp: 0,
                        imprison_delay_bp: 0,
                        imprison_slow_bp: 0,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::AsCocoliaCharge {
                        damage_bonus_bp: param_bp(s5, 0)?,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::AsCocoliaShatterBlast {
                        main_multiplier_bp: param_bp(s7, 0)?,
                        adjacent_multiplier_bp: param_bp(s7, 1)?,
                        sp_hit_milli: sp_milli(s7)?,
                    },
                },
                // Phase 2 skills (from 1005014 无望冽风的幻灭者•虚妄之母: 创世和弦 & 创世绝响)
                EnemySkillPlan {
                    id: "100501407".into(),
                    action: EnemySkillAction::AsCocoliaSingleWithExtra {
                        element: Element::Imaginary,
                        multiplier_bp: 20_000,
                        sp_hit_milli: 10_000,
                        freeze_chance_bp: 0,
                        freeze_turns: 0,
                        freeze_dot_bp: 0,
                        imprison_chance_bp: 10_000,
                        imprison_delay_bp: 3_000,
                        imprison_slow_bp: 1_000,
                    },
                },
                EnemySkillPlan {
                    id: "100501409".into(),
                    action: EnemySkillAction::AsCocoliaUltimateAoe {
                        element: Element::Imaginary,
                        multiplier_bp: 50_000,
                        sp_hit_milli: 20_000,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AsCocoliaBoss),
                actions_per_turn: 2,
                summon_specs: vec!["1004026".into(), "1002015".into(), "1002016".into()],
                passive: EnemyPassiveKind::AsCocoliaBoss {
                    unbroken_dr_bp: param_bp(ex1, 0)?,
                    broken_vuln_bp: param_bp(ex1, 1)?,
                    broken_delay_bp: param_bp(ex1, 2)?,
                    ice_edge_death_toughness,
                    tenacity_base_dr_bp: param_bp(ex4, 0)?,
                    tenacity_per_weak_bp: param_bp(ex4, 1)?,
                    freeze_dmg_bonus_bp: param_bp(sp1, 5)?,
                },
                skills,
            }))
        }
        // 2004014 勾魂摄魄的支配者 (Apocalyptic Shadow Kafka): 2-phase Boss, 2 actions/turn.
        // Verified against Monster_W2_Kafka_00_IF03_AI.json & MonsterSkillConfig.json:
        // Skill01 (200401401): Single Thunder 250%, SP 10, 100% Shock (3t, 50% ATK) + detonate.
        // Skill02 (200401402): Blast Thunder 250%/175%, SP 10, prioritizes Shocked, spreads & detonates.
        // Skill03 (200401403): AoE Thunder 300%, SP 15, detonates Shock.
        // Skill05 (200401404): Dominated 120% (1t, 250% ATK) + 100% AA, SP 15.
        // Skill04 (200401405): Phase 2 Single Thunder 250% + Shock + 120% AoE Thunder to all Shocked, SP 10.
        // Skill07 (200401406): Phase 2 Psychological Suggestion + Reveal countdown -> Dominated (1t, 150% ATK, 120%).
        // Skill06 (200401408): Pursuit FUA 100% Thunder, SP 10 + detonate.
        // SkillEX01 (200401410): Steadfast Safeguard (-50% DR unbroken, +100% vuln & +150% break delay broken).
        // SkillEX02 (200401411): Summons 2 Elites (P1: 8003020/8003010; P2: 3003010/3013010), shared HP loss,
        //   240 Toughness dmg on summon defeat, weakness transfer & Bloodshot Eyes (+50% vuln, +50% SPD).
        // SkillEX03 (200401412): +25% DR per living summon.
        "2004014" => {
            let s1 = find_skill("200401401")?; // params=[2.5, 1, 3, 0.5], spHit=10
            let s2 = find_skill("200401402")?; // params=[2.5, 1.75], spHit=10
            let s3 = find_skill("200401403")?; // params=[3], spHit=15
            let s5 = find_skill("200401404")?; // params=[1, 2.5, 1.5, 0.5, 1.2], spHit=15
            let s4 = find_skill("200401405")?; // params=[2.5, 1.2], spHit=10
            let s7 = find_skill("200401406")?; // params=[1.5, 1, 1.2]
            let s6 = find_skill("200401408")?; // params=[1], spHit=10
            let ex1 = find_skill("200401410")?; // params=[0.5, 1, 1.5, 0, 0, 0]
            let ex2 = find_skill("200401411")?; // params=[240, 0, 1, 0.5, 0.5, 0]
            let ex3 = find_skill("200401412")?; // params=[0.25]
            let shock_dot_bp = u16::try_from(param_bp(s1, 3)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2004014 shock dot overflow".into())
            })?;
            let shock_turns = param_u32(s1, 2)?;
            let steadfast_break_delay_bp = u16::try_from(param_bp(ex1, 2)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2004014 break delay overflow".into())
            })?;
            let summon_death_toughness_dmg = u16::try_from(param_u32(ex2, 0)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2004014 summon toughness dmg overflow".into())
            })?;
            let summon_break_delay_bp = u16::try_from(param_bp(ex2, 3)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2004014 summon break delay overflow".into())
            })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::KafkaSingleShock {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        shock_chance_bp: param_bp(s1, 1)?,
                        shock_turns,
                        shock_dot_bp,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::KafkaBlastShockSpread {
                        element: Element::Thunder,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: sp_milli(s2)?,
                        shock_turns,
                        shock_dot_bp,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::KafkaAoEDetonate {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::KafkaSpiritWhisper {
                        chance_bp: param_bp(s5, 4)?,
                        turns: param_u32(s5, 0)?,
                        damage_ratio_bp: param_bp(s5, 1)?,
                        sp_hit_milli: sp_milli(s5)?,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::AsKafkaWhisperOfDead {
                        element: Element::Thunder,
                        single_multiplier_bp: param_bp(s4, 0)?,
                        shocked_aoe_multiplier_bp: param_bp(s4, 1)?,
                        sp_hit_milli: sp_milli(s4)?,
                        shock_chance_bp: param_bp(s1, 1)?,
                        shock_turns,
                        shock_dot_bp,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::AsKafkaPsychSuggestion {
                        turns: param_u32(s7, 1)?,
                        damage_ratio_bp: param_bp(s7, 0)?,
                        chance_bp: param_bp(s7, 2)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AsKafkaBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "8003020".into(),
                    "8003010".into(),
                    "3003010".into(),
                    "3013010".into(),
                ],
                passive: EnemyPassiveKind::AsKafkaDominator {
                    steadfast_dr_bp: param_bp(ex1, 0)?,
                    steadfast_broken_vuln_bp: param_bp(ex1, 1)?,
                    steadfast_break_delay_bp,
                    pursuit_multiplier_bp: param_bp(s6, 0)?,
                    pursuit_sp_hit_milli: sp_milli(s6)?,
                    per_summon_dr_bp: param_bp(ex3, 0)?,
                    summon_death_toughness_dmg,
                    summon_break_delay_bp,
                    bloodshot_vuln_bp: param_bp(ex2, 3)?,
                    bloodshot_speed_bp: param_bp(ex2, 4)?,
                },
                skills,
            }))
        }
        // 2024016 弗有垂暮的不老仙 (Apocalyptic Shadow Abundant Ebon Deer): 2-phase Boss, 2 actions/turn, 3 toughness layers.
        // Verified against Monster_W2_Xuanlu_00_AI_IF.json & MonsterSkillConfig.json:
        // Skill05 (202401605): Single Thunder 350%, SP 20.
        // Skill06 (202401606): AoE Wind 280%, SP 15.
        // Skill07 (202401607): +200% DEF & Weakness Lock for 1t.
        // Skill08 (202401608): Phase 2 Ultra AoE Thunder 400% * (1 + alive_twigs * 20%), SP 20, ForceKills Twigs (3 charges).
        // Skill09 (202401609): Heals all living summons by 1.5% of boss Max HP.
        // SkillP01 (202401610): Summon death -> 60 Toughness + 0.8% HP (normal) / 480 Toughness + 8% HP (Lieutenant) + re-summon.
        // SkillP02 (202401611): Phase 2 summons 2 Lieutenants (2023010, 2023030), -45% DMG taken per living Lieutenant.
        // SkillP03 (202401612): Twig auras (70% Outrage DR / 6% AA on hit / 5% turn-start heal).
        // SkillP04 (202401613): Defeating a Twig grants killer +10% DMG stack (滋养之力).
        // SkillEX01 (202401614): Steadfast Safeguard (-50% DR unbroken, +100% vuln & +150% break delay broken).
        "2024016" => {
            let s5 = find_skill("202401605")?; // params=[3.5], spHit=20
            let s6 = find_skill("202401606")?; // params=[2.8], spHit=15
            let s7 = find_skill("202401607")?; // params=[2, 1]
            let s8 = find_skill("202401608")?; // params=[4, 0.2, 3], spHit=20
            let s9 = find_skill("202401609")?; // params=[0.015]
            let sp1 = find_skill("202401610")?; // params=[..., 60, 0.008, 480, 0.08, 0.5]
            let sp2 = find_skill("202401611")?; // params=[0.45]
            let sp3 = find_skill("202401612")?; // params=[0.7, 0.06, 0.05]
            let sp4 = find_skill("202401613")?; // params=[0.1]
            let ex1 = find_skill("202401614")?; // params=[0.5, 1, 1.5]
            let steadfast_break_delay_bp = u16::try_from(param_bp(ex1, 2)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2024016 break delay overflow".into())
            })?;
            let minion_death_toughness_dmg = u16::try_from(param_u32(sp1, 8)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2024016 minion toughness dmg overflow".into())
            })?;
            let lieutenant_death_toughness_dmg =
                u16::try_from(param_u32(sp1, 10)?).map_err(|_| {
                    BattleError::InvalidInput(
                        "enemy 2024016 lieutenant toughness dmg overflow".into(),
                    )
                })?;
            let aura_advance_bp = u16::try_from(param_bp(sp3, 1)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2024016 aura advance overflow".into())
            })?;
            let ultra_charge_max = u8::try_from(param_u32(s8, 2)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2024016 ultra charge max overflow".into())
            })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::XuanluDefenseLock {
                        def_bonus_bp: param_bp(s7, 0)?,
                        turns: param_u32(s7, 1)?,
                    },
                },
                EnemySkillPlan {
                    id: s8.id.clone(),
                    action: EnemySkillAction::XuanluFlamboyantGore {
                        base_multiplier_bp: param_bp(s8, 0)?,
                        per_minion_bonus_bp: param_bp(s8, 1)?,
                        sp_hit_milli: sp_milli(s8)?,
                    },
                },
                EnemySkillPlan {
                    id: s9.id.clone(),
                    action: EnemySkillAction::AsImmortalRejuvenate {
                        heal_boss_max_hp_bp: param_bp(s9, 0)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AsImmortalBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "2022010".into(),
                    "2022060".into(),
                    "2022070".into(),
                    "2022080".into(),
                    "2022090".into(),
                    "2022100".into(),
                    "2023010".into(),
                    "2023030".into(),
                ],
                passive: EnemyPassiveKind::AsImmortalDeer {
                    steadfast_dr_bp: param_bp(ex1, 0)?,
                    steadfast_broken_vuln_bp: param_bp(ex1, 1)?,
                    steadfast_break_delay_bp,
                    stance_layers: 3,
                    p2_lieutenant_dr_bp: param_bp(sp2, 0)?,
                    minion_death_toughness_dmg,
                    minion_death_hp_bp: param_bp(sp1, 9)?,
                    lieutenant_death_toughness_dmg,
                    lieutenant_death_hp_bp: param_bp(sp1, 11)?,
                    nourish_dmg_bp: param_bp(sp4, 0)?,
                    aura_outrage_dr_bp: param_bp(sp3, 0)?,
                    aura_advance_bp,
                    aura_heal_bp: param_bp(sp3, 2)?,
                    ultra_charge_max,
                },
                skills,
            }))
        }
        // 2034014 雷奔云谲的恶狼主 (Apocalyptic Shadow Hoolay): 2-phase Boss, 2 actions/turn.
        // Verified against Monster_W2_LycanKing_00_AI_IF.json & MonsterSkillConfig.json:
        // Skill01 (203401401): Single Thunder 320%, SP 10.
        // Skill02 (203401402): Blast Thunder 240%/160%, SP 10.
        // Skill03 (203401404): AoE Thunder 260%, SP 10.
        // Skill04 (203401403): Delays allies 20% & enemy teammates 30%, 220% Thunder AoE to allies & 3000% to teammates.
        // Skill05 (203401405): Single Thunder 600%, SP 15.
        // Skill08 (203401409): Solo Duel (孤战) 200% Thunder single + departs other allies/enemies, grants SP/HP/ATK/Battle Fervor.
        // SkillP01 (203401406): Toughness locked before Moon Rage; enemy attacks grant Bloodthirst (P1:4, P2:5 -> Moon Rage + Solo Duel).
        // SkillP02 (203401407): Moon Rage unlocks Toughness, 4 Fury (decays 1/turn end -> exits Moon Rage & Solo Duel), 60% DR.
        // SkillP03 (203401408): Wolf defeat -> 90 Toughness & 3% Max HP to Hoolay, +1 Blood Surge to allies, +1 Bloodthirst, re-summon wolf.
        // SkillEX01 (203401410): Steadfast Safeguard (-50% DR unbroken, +100% vuln & +150% break delay broken).
        "2034014" => {
            let s1 = find_skill("203401401")?; // params=[3.2], spHit=10
            let s2 = find_skill("203401402")?; // params=[2.4, 1.6], spHit=10
            let s3 = find_skill("203401404")?; // params=[2.6], spHit=10
            let s4 = find_skill("203401403")?; // params=[0.2, 0.3, 2.2, 30], spHit=10
            let s5 = find_skill("203401405")?; // params=[6, 2], spHit=15
            let s8 = find_skill("203401409")?; // params=[2, 0.15, 5, 5, 0.05, 0.05]
            let sp1 = find_skill("203401406")?; // params=[4, 4, 5, 4]
            let sp2 = find_skill("203401407")?; // params=[4, 4, 3, 0.06, 2, 0.6]
            let sp3 = find_skill("203401408")?; // params=[0, 1.15, 1.33, 90, 0.03]
            let ex1 = find_skill("203401410")?; // params=[0.5, 1, 1.5]
            let steadfast_break_delay_bp = u16::try_from(param_bp(ex1, 2)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2034014 break delay overflow".into())
            })?;
            let p1_bloodthirst_threshold = u8::try_from(param_u32(sp1, 0)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2034014 p1 bloodthirst overflow".into())
            })?;
            let p2_bloodthirst_threshold = u8::try_from(param_u32(sp1, 2)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2034014 p2 bloodthirst overflow".into())
            })?;
            let max_fury = u8::try_from(param_u32(sp2, 0)?)
                .map_err(|_| BattleError::InvalidInput("enemy 2034014 max fury overflow".into()))?;
            let wolf_death_toughness_dmg = u16::try_from(param_u32(sp3, 3)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2034014 wolf toughness dmg overflow".into())
            })?;
            let duel_toughness_per_surge = u16::try_from(param_u32(s8, 2)?).map_err(|_| {
                BattleError::InvalidInput("enemy 2034014 duel toughness overflow".into())
            })?;
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Thunder,
                        main_multiplier_bp: param_bp(s2, 0)?,
                        adjacent_multiplier_bp: param_bp(s2, 1)?,
                        sp_hit_milli: sp_milli(s2)?,
                        adjacent_sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: sp_milli(s3)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::HoolayDevastation {
                        ally_delay_bp: param_bp(s4, 0)?,
                        enemy_delay_bp: param_bp(s4, 1)?,
                        ally_multiplier_bp: param_bp(s4, 2)?,
                        enemy_multiplier_bp: param_bp(s4, 3)?,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s8.id.clone(),
                    action: EnemySkillAction::AsHoolaySoloDuel {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s8, 0)?,
                    },
                },
            ];
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AsHoolayBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "2032010".into(),
                    "2032020".into(),
                    "2032010".into(),
                    "2032020".into(),
                ],
                passive: EnemyPassiveKind::AsHoolayAlpha {
                    steadfast_dr_bp: param_bp(ex1, 0)?,
                    steadfast_broken_vuln_bp: param_bp(ex1, 1)?,
                    steadfast_break_delay_bp,
                    p1_bloodthirst_threshold,
                    p2_bloodthirst_threshold,
                    max_fury,
                    rage_dr_bp: param_bp(sp2, 5)?,
                    wolf_death_toughness_dmg,
                    wolf_death_hp_bp: param_bp(sp3, 4)?,
                    duel_damage_bonus_bp: param_bp(s8, 1)?,
                    duel_toughness_per_surge,
                    duel_heal_bp_per_surge: param_bp(s8, 4)?,
                    fervor_dmg_bp_per_surge: param_bp(s8, 4)?,
                    fervor_be_bp_per_surge: param_bp(s8, 5)?,
                },
                skills,
            }))
        }
        "2035012" => {
            // 2035012 业火焚心的影将军 (Monster_W2_Feixiao_00_IF): 2-phase AS Boss with 3 shared-HP parts (2032042/2032052/2032062).
            let s1 = find_skill("203501201")?; // 枪刃•剑牙 params=[3], spHit=10
            let s2 = find_skill("203501202")?; // 巨钺•铁爪 params=[4, 0.2, 1, 2], spHit=10
            let s3 = find_skill("203501203")?; // 束身天除 delay=0.5
            let s7 = find_skill("203501204")?; // 风胄雷鞮 delay=2
            let s8 = find_skill("203501205")?; // 席卷乾圜，气吞坤矩 params=[3.5, 1.5, 1], spHit=20
            let s9 = find_skill("203501206")?; // 蚀心厉咒 params=[3], spHit=10
            let p1 = find_skill("203501207")?; // 心念合一 params=[120, 0.1]
            let p2 = find_skill("203501208")?; // StanceBreak_Action params=[0, 0, 0, 1.3, 1, 0.35]
            let ex1 = find_skill("203501211")?; // 坚防守备 params=[0.5, 1]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::AsFeixiaoSingleStrike {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        weaken_chance_bp: 0,
                        weaken_bp: 0,
                        weaken_turns: 0,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::AsFeixiaoSingleStrike {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        weaken_chance_bp: param_bp(s2, 2)?,
                        weaken_bp: param_bp(s2, 1)?,
                        weaken_turns: param_turns(s2, 3)?,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::AsFeixiaoEnhanceResonate {
                        delay_ratio_bp: ratio_to_bp(
                            s3.delay_ratio.unwrap_or(0.5),
                            "delayRatio",
                            &raw.id,
                        )?,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::AsFeixiaoChargeAllParts {
                        delay_ratio_bp: ratio_to_bp(
                            s7.delay_ratio.unwrap_or(2.0),
                            "delayRatio",
                            &raw.id,
                        )?,
                    },
                },
                EnemySkillPlan {
                    id: s8.id.clone(),
                    action: EnemySkillAction::AsFeixiaoTempestUltimate {
                        element: Element::Wind,
                        base_multiplier_bp: param_bp(s8, 0)?,
                        per_part_multiplier_bp: param_bp(s8, 1)?,
                        sp_hit_milli: sp_milli(s8)?,
                    },
                },
                EnemySkillPlan {
                    id: s9.id.clone(),
                    action: EnemySkillAction::AsFeixiaoWolfCurse {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s9, 0)?,
                        sp_hit_milli: sp_milli(s9)?,
                    },
                },
            ];
            let part_break_toughness = u16::try_from(scaled_u32(
                p1.params.first().copied().unwrap_or(120.0) / 3.0,
                "partBreakToughness",
                &raw.id,
            )?)
            .map_err(|_| BattleError::InvalidInput("enemy 2035012 toughness overflow".into()))?;
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AsFeixiaoBoss),
                actions_per_turn: 2,
                summon_specs: vec!["2032042".into(), "2032052".into(), "2032062".into()],
                passive: EnemyPassiveKind::AsFeixiaoShadowGeneral {
                    unbroken_dr_bp: param_bp(ex1, 0)?,
                    broken_vuln_bp: param_bp(ex1, 1)?,
                    break_delay_bp: param_bp(p2, 5)?,
                    part_break_toughness,
                    resonance_break_advance_bp: param_bp(p1, 1)?,
                    break_heal_bp: 4_000,
                },
                skills,
            }))
        }
        "8015022" => {
            // 8015022 乘间抵隙的煽动者 (Monster_W2_Huanlong_00_IF): 2-phase AS Boss summoning Lotuses (8012204/8012214/8012205).
            let s1 = find_skill("801502201")?; // 弹指•成风 params=[3], spHit=10
            let s2 = find_skill("801502202")?; // 扫尽尘云 params=[1.5], spHit=10, delay=1.3
            let s3 = find_skill("801502203")?; // 虬根•丰饶之势 params=[3, 0.1, 5]
            let s4 = find_skill("801502204")?; // 虬根•破灭之势 params=[3, 0.1, 0.25, 2, 1.5], spHit=15
            let s5 = find_skill("801502205")?; // 弹指•鸣雷 params=[3], spHit=10
            let s6 = find_skill("801502206")?; // 悬星碎月•丰饶之势 params=[3.5], spHit=15
            let s7 = find_skill("801502207")?; // 悬星碎月•毁灭之势 params=[4], spHit=15
            let s8 = find_skill("801502208")?; // 双生 P1
            let s9 = find_skill("801502209")?; // 盛怒 params=[2.5, 1.5], spHit=15
            let s10 = find_skill("801502210")?; // 玄根化生 params=[2.5], spHit=15
            let s11 = find_skill("801502211")?; // 双生 P2
            let s12 = find_skill("801502212")?; // 虬根•万曲 params=[2.5, 0.1, 5]
            let s13 = find_skill("801502213")?; // 空劫 params=[2]
            let s14 = find_skill("801502214")?; // 万劫不复 params=[5.5, 5.5, 6, 6], spHit=30
            let p2 = find_skill("801502216")?; // 毁灭增益 params=[0.25, 8]
            let p3 = find_skill("801502217")?; // 丰饶增益 params=[0.2, 8]
            let ex1 = find_skill("801502218")?; // 坚防守备 params=[0.5, 1, 1.5]
            let ex5 = find_skill("801502222")?; // params=[40, 20, 4, 0.1]
            let skills = vec![
                EnemySkillPlan {
                    id: s1.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s1, 0)?,
                        sp_hit_milli: sp_milli(s1)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s2.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s2, 0)?,
                        sp_hit_milli: sp_milli(s2)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s3.id.clone(),
                    action: EnemySkillAction::AsInstigatorSingleDelayTrigger {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s3, 0)?,
                        sp_hit_milli: 0,
                        delay_bp: u16::try_from(param_bp(s3, 1)?).unwrap_or(1_000),
                        trigger_destruction: false,
                    },
                },
                EnemySkillPlan {
                    id: s4.id.clone(),
                    action: EnemySkillAction::AsInstigatorSingleDelayTrigger {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s4, 0)?,
                        sp_hit_milli: sp_milli(s4)?,
                        delay_bp: u16::try_from(param_bp(s4, 1)?).unwrap_or(1_000),
                        trigger_destruction: true,
                    },
                },
                EnemySkillPlan {
                    id: s5.id.clone(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s5, 0)?,
                        sp_hit_milli: sp_milli(s5)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s6.id.clone(),
                    action: EnemySkillAction::AsInstigatorFormShiftAoe {
                        element: Element::Wind,
                        multiplier_bp: param_bp(s6, 0)?,
                        sp_hit_milli: sp_milli(s6)?,
                        next_form: 1,
                    },
                },
                EnemySkillPlan {
                    id: s7.id.clone(),
                    action: EnemySkillAction::AsInstigatorFormShiftAoe {
                        element: Element::Thunder,
                        multiplier_bp: param_bp(s7, 0)?,
                        sp_hit_milli: sp_milli(s7)?,
                        next_form: 2,
                    },
                },
                EnemySkillPlan {
                    id: s8.id.clone(),
                    action: EnemySkillAction::AsInstigatorSummonLotuses { phase2: false },
                },
                EnemySkillPlan {
                    id: s9.id.clone(),
                    action: EnemySkillAction::BlastAttack {
                        element: Element::Imaginary,
                        main_multiplier_bp: param_bp(s9, 0)?,
                        adjacent_multiplier_bp: param_bp(s9, 1)?,
                        sp_hit_milli: sp_milli(s9)?,
                        adjacent_sp_hit_milli: sp_milli(s9)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s10.id.clone(),
                    action: EnemySkillAction::AllAttack {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s10, 0)?,
                        sp_hit_milli: sp_milli(s10)?,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: s11.id.clone(),
                    action: EnemySkillAction::AsInstigatorSummonLotuses { phase2: true },
                },
                EnemySkillPlan {
                    id: s12.id.clone(),
                    action: EnemySkillAction::AsInstigatorPhase2AllDelayTrigger {
                        element: Element::Imaginary,
                        multiplier_bp: param_bp(s12, 0)?,
                        delay_bp: u16::try_from(param_bp(s12, 1)?).unwrap_or(1_000),
                    },
                },
                EnemySkillPlan {
                    id: s13.id.clone(),
                    action: EnemySkillAction::AsInstigatorLockAllies,
                },
                EnemySkillPlan {
                    id: s14.id.clone(),
                    action: EnemySkillAction::AsInstigatorCalamityUltimate {
                        element: Element::Imaginary,
                        low_mult_bp: param_bp(s14, 0)?,
                        high_mult_bp: param_bp(s14, 2)?,
                        sp_hit_milli: sp_milli(s14)?,
                    },
                },
            ];
            let max_lotus_dr_count = u8::try_from(param_turns(ex5, 2)?).unwrap_or(4);
            let abundance_max_stacks = u8::try_from(param_turns(p3, 1)?).unwrap_or(8);
            let destruction_max_stacks = u8::try_from(param_turns(p2, 1)?).unwrap_or(8);
            Ok(Some(EliteKitSpec {
                selector: EnemyActionSelector::Elite(EliteAiKind::AsInstigatorBoss),
                actions_per_turn: 2,
                summon_specs: vec![
                    "8012204".into(),
                    "8012204".into(),
                    "8012214".into(),
                    "8012214".into(),
                    "8012205".into(),
                    "8012205".into(),
                ],
                passive: EnemyPassiveKind::AsInstigatorPhantylia {
                    unbroken_dr_bp: param_bp(ex1, 0)?,
                    broken_vuln_bp: param_bp(ex1, 1)?,
                    break_delay_bp: 5_000,
                    lotus_dr_per_unit_bp: param_bp(ex5, 3)?,
                    max_lotus_dr_count,
                    break_heal_bp: 4_000,
                    abundance_max_stacks,
                    destruction_max_stacks,
                },
                skills,
            }))
        }
        _ => Ok(None),
    }
}

#[expect(clippy::too_many_lines)]
fn resolve_verified_skill(
    enemy_id: &str,
    skill: &RawSkill,
) -> Result<EnemySkillAction, BattleError> {
    let param = |idx: usize| -> Result<f64, BattleError> {
        skill.params.get(idx).copied().ok_or_else(|| {
            BattleError::InvalidInput(format!(
                "enemy {enemy_id} skill {} missing param[{idx}]",
                skill.id
            ))
        })
    };
    let sp_milli = || -> Result<u32, BattleError> {
        let base = skill.sp_hit_base.ok_or_else(|| {
            BattleError::InvalidInput(format!(
                "enemy {enemy_id} skill {} missing spHitBase",
                skill.id
            ))
        })?;
        scaled_u32(base * 1_000.0, "spHitBase", enemy_id)
    };
    let param_bp = |idx: usize| -> Result<u32, BattleError> {
        ratio_to_bp(param(idx)?, "skillParam", enemy_id)
    };
    let param_u16_bp = |idx: usize| -> Result<u16, BattleError> {
        u16::try_from(param_bp(idx)?).map_err(|_| {
            BattleError::InvalidInput(format!(
                "enemy {enemy_id} skill {} param[{idx}] overflow",
                skill.id
            ))
        })
    };
    let param_turns =
        |idx: usize| -> Result<u32, BattleError> { scaled_u32(param(idx)?, "turns", enemy_id) };

    match (enemy_id, skill.id.as_str()) {
        // 8001010 炎华造物: Fire Single 250%, SP 10
        ("8001010", "800101001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Fire,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: None,
        }),
        // 8001020 霜晶造物: Ice Single 250%, SP 10
        ("8001020", "800102001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Ice,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: None,
        }),
        // 1002040 银鬃近卫: Physical Single 300%, SP 10, 100% DefenseDown 50% 2 turns
        ("1002040", "100204001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Physical,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: Some(EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::DefenseDown,
                base_chance_bp: 10_000,
                magnitude_bp: param_bp(1)?,
                turns: param_turns(2)?,
            }),
        }),
        // 1002050 银鬃射手: Physical Single 300%, SP 10, 100% Bleed (15% target Max HP, 2 turns)
        ("1002050", "100205001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Physical,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: Some(EnemyOnHit::Dot {
                element: Element::Physical,
                scale: EnemyDotScale::TargetMaxHp(param_u16_bp(2)?),
                base_chance_bp: param_bp(1)?,
                turns: param_turns(3)?,
            }),
        }),
        // 1012010 自动机兵•战犬: Turn 1 Single 250% SP 15, Turn 2 Heal all enemies 25% Max HP
        ("1012010", "101201001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Physical,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: None,
        }),
        ("1012010", "101201002") => Ok(EnemySkillAction::HealAllEnemies {
            max_hp_ratio_bp: param_bp(0)?,
        }),
        // 1012030 自动机兵•甲虫: Self Barrier + Physical Single 300%, SP 15
        ("1012030", "101203001") => Ok(EnemySkillAction::SelfBarrierAndSingleAttack {
            element: Element::Physical,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
        }),
        // 1022010 永冬灾影: Ice Single 300%, SP 15, Action Delay 50% (100% base chance)
        ("1022010", "102201001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Ice,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: Some(EnemyOnHit::ActionDelay {
                base_chance_bp: 10_000,
                delay_bp: param_u16_bp(1)?,
            }),
        }),
        // 1022020 火焚灾影: Fire Single 300%, SP 15, 100% Burn (50% ATK, 3 turns)
        ("1022020", "102202001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Fire,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: Some(EnemyOnHit::Dot {
                element: Element::Fire,
                scale: EnemyDotScale::Attack(param_u16_bp(3)?),
                base_chance_bp: param_bp(1)?,
                turns: param_turns(2)?,
            }),
        }),
        // 2002030 幽府武弁: Physical Single 250%, SP 15, 35% Reverberation (2 turns)
        ("2002030", "200203001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Physical,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: Some(EnemyOnHit::Reverberation {
                base_chance_bp: param_bp(1)?,
                turns: param_turns(2)?,
                shake_delay_bp: 0,
            }),
        }),
        // 2011010 入魔机巧•率从狻猊: Fire Single 200%, SP 10, 100% Weaken 30% (2 turns)
        ("2011010", "201101001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Fire,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: Some(EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::Weaken,
                base_chance_bp: param_bp(1)?,
                magnitude_bp: param_bp(2)?,
                turns: param_turns(3)?,
            }),
        }),
        // 2011020 入魔机巧•浓云金蟾: Imaginary Single 200%, SP 10, 100% Slow 25% (2 turns)
        ("2011020", "201102001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Imaginary,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: Some(EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::Slow,
                base_chance_bp: param_bp(1)?,
                magnitude_bp: param_bp(2)?,
                turns: param_turns(3)?,
            }),
        }),
        // 2022060 「药王秘传」器元士: Thunder Bounce 1 primary (SP 15) + 5 random bounces (SP 3 each)
        ("2022060", "202206001") => {
            let total_hits = scaled_u32(param(1)?, "bounceHits", enemy_id)?;
            let bounce_count = u8::try_from(total_hits.saturating_sub(1)).map_err(|_| {
                BattleError::InvalidInput(format!("enemy {enemy_id} invalid bounce count"))
            })?;
            let primary_sp = sp_milli()?;
            let multiplier_bp = param_bp(0)?;
            Ok(EnemySkillAction::BounceAttack {
                element: Element::Thunder,
                primary_multiplier_bp: multiplier_bp,
                primary_sp_hit_milli: primary_sp,
                bounce_count,
                bounce_multiplier_bp: multiplier_bp,
                bounce_sp_hit_milli: primary_sp / 5,
                on_hit: None,
            })
        }
        // 8001040 鸣雷造物: Thunder Single 250%, SP 10, 100% Shock (80% ATK, 2 turns)
        ("8001040", "800104001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Thunder,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: Some(EnemyOnHit::Dot {
                element: Element::Thunder,
                scale: EnemyDotScale::Attack(param_u16_bp(3)?),
                base_chance_bp: param_bp(1)?,
                turns: param_turns(2)?,
            }),
        }),
        // 8001050 巽风造物: Wind Single 250%, SP 10, 100% WindShear (80% ATK, 2 turns)
        ("8001050", "800105001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Wind,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: Some(EnemyOnHit::Dot {
                element: Element::Wind,
                scale: EnemyDotScale::Attack(param_u16_bp(3)?),
                base_chance_bp: param_bp(1)?,
                turns: param_turns(2)?,
            }),
        }),
        // 3001010 惊梦剧团的弹簧荷官: Physical Single 250%, SP 10, 100% EffectResDown 20% (1 turn)
        ("3001010", "300101001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Physical,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: Some(EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::EffectResistanceDown,
                base_chance_bp: 10_000,
                magnitude_bp: param_bp(1)?,
                turns: param_turns(2)?,
            }),
        }),
        // 3011010 忆域迷因「视线无处不在」: Quantum Single 250%, SP 10, Action Delay 20%
        ("3011010", "301101001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Quantum,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: Some(EnemyOnHit::ActionDelay {
                base_chance_bp: 10_000,
                delay_bp: param_u16_bp(1)?,
            }),
        }),
        // 8011010 重子: Quantum Single 250%, SP 10 (prefers Distorter team target lock)
        ("8011010", "801101001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Quantum,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: None,
        }),
        // 8011020 反重子: Imaginary Single 250%, SP 10 (prefers Distorter team target lock)
        ("8011020", "801102001") => Ok(EnemySkillAction::SingleAttack {
            element: Element::Imaginary,
            multiplier_bp: param_bp(0)?,
            sp_hit_milli: sp_milli()?,
            on_hit: None,
        }),
        _ => Err(BattleError::UnsupportedData(format!(
            "enemy {enemy_id} skill {}",
            skill.id
        ))),
    }
}

fn scaled_u32(value: f64, field: &str, enemy_id: &str) -> Result<u32, BattleError> {
    if !value.is_finite() || value < 0.0 || value > f64::from(u32::MAX) {
        return Err(BattleError::InvalidInput(format!(
            "enemy {enemy_id} invalid {field}: {value}"
        )));
    }
    Ok(value.round() as u32)
}

fn scaled_u64(value: f64, field: &str, enemy_id: &str) -> Result<u64, BattleError> {
    if !value.is_finite() || value < 0.0 || value > u64::MAX as f64 {
        return Err(BattleError::InvalidInput(format!(
            "enemy {enemy_id} invalid {field}: {value}"
        )));
    }
    Ok(value.round() as u64)
}

fn ratio_to_bp(value: f64, field: &str, enemy_id: &str) -> Result<u32, BattleError> {
    scaled_u32(value * BP_SCALE, field, enemy_id)
}

fn signed_ratio_to_bp(value: f64, field: &str, enemy_id: &str) -> Result<i16, BattleError> {
    let scaled = value * BP_SCALE;
    if !scaled.is_finite() || scaled < f64::from(i16::MIN) || scaled > f64::from(i16::MAX) {
        return Err(BattleError::InvalidInput(format!(
            "enemy {enemy_id} invalid {field}: {value}"
        )));
    }
    Ok(scaled.round() as i16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooldown_weighted_selector_respects_initial_cd_cd_and_weight_priority() {
        let kit = OfficialEnemyKit {
            enemy_id: "test.cd".into(),
            rank_tier: 1,
            max_toughness: 20,
            weakness: [false; Element::COUNT],
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: false,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::None,
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::CooldownWeighted(vec![
                CooldownDecision {
                    skill_index: 0,
                    weight_bp: 8_000,
                    initial_cd: 0,
                    cd: 0,
                },
                CooldownDecision {
                    skill_index: 1,
                    weight_bp: 10_000,
                    initial_cd: 1,
                    cd: 2,
                },
            ]),
            skills: vec![
                EnemySkillPlan {
                    id: "s1".into(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Physical,
                        multiplier_bp: 10_000,
                        sp_hit_milli: 10_000,
                        on_hit: None,
                    },
                },
                EnemySkillPlan {
                    id: "s2".into(),
                    action: EnemySkillAction::HealAllEnemies {
                        max_hp_ratio_bp: 2_500,
                    },
                },
            ],
        };
        let ctx = EnemySelectContext {
            living_teammates: 0,
            living_allies: 4,
            living_own_summons: 0,
            has_more_actions: false,
            skill_points: 3,
            has_active_edict: false,
            any_ally_has_dot: false,
            has_vagrant_inspire_target: false,
            has_unsupported_teammate: false,
            has_unmarked_party_target: false,
            any_ally_team_locked: false,
            has_vanity_possess_target: false,
            has_loyal_guard_target: false,
            living_dark_team_count: 1,
            living_dark_team_stealth_count: 0,
            living_mirage_children: 0,
            any_mirage_command_active: false,
            any_mirage_command_cd: false,
            has_scholar_preach_target: false,
            has_harpy_fast_action_target: false,
            any_ally_corroded: false,
            any_enemy_deadlock: false,
            any_rock_rebel_charging: false,
            has_eater_devour_target: false,
            has_left_three_ally: true,
            has_right_three_ally: true,
            any_ally_captured_by_svarog: false,
            svarog_summoner_disabled: false,
            xuanlu_twig_counts: [0; 4],
            xuanlu_boss_has_atk_buff: false,
            living_swarm_teammates: 0,
            sunday_active_echoes: 0,
            has_unsoulfreed_statue: false,
            aventurine_has_gamble_losers: false,
            evil_lotus_any_ally_happy_or_puppet: false,
            as_cocolia_any_ally_frozen: false,
            as_cocolia_living_ice_edges: 0,
        };
        let mut rng = Rng::new(1);
        let mut state = kit.init_runtime_state();
        assert_eq!(state.skill_cooldowns, vec![0, 1]);
        // Turn 1: skill 1 on initial_cd=1 -> selects skill 0, decrements skill 1 cd to 0.
        assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(0));
        // Turn 2: both ready, skill 1 has higher weight -> selects skill 1, sets its cd to 2.
        assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(1));
        // Turn 3: skill 1 cd=2 -> selects skill 0, decrements skill 1 cd to 1.
        assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(0));
        // Turn 4: skill 1 cd=1 -> selects skill 0, decrements skill 1 cd to 0.
        assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(0));
        // Turn 5: skill 1 ready again -> selects skill 1.
        assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(1));
    }

    #[test]
    fn sequence_selector_cycles_deterministically() {
        let kit = OfficialEnemyKit {
            enemy_id: "test.seq".into(),
            rank_tier: 1,
            max_toughness: 10,
            weakness: [false; Element::COUNT],
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: false,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::None,
            debuff_resist_bp: vec![("STAT_DOT_Burn".into(), 10_000)],
            selector: EnemyActionSelector::Sequence(vec![0, 1]),
            skills: Vec::new(),
        };
        let ctx = EnemySelectContext {
            living_teammates: 0,
            living_allies: 4,
            living_own_summons: 0,
            has_more_actions: false,
            skill_points: 3,
            has_active_edict: false,
            any_ally_has_dot: false,
            has_vagrant_inspire_target: false,
            has_unsupported_teammate: false,
            has_unmarked_party_target: false,
            any_ally_team_locked: false,
            has_vanity_possess_target: false,
            has_loyal_guard_target: false,
            living_dark_team_count: 1,
            living_dark_team_stealth_count: 0,
            living_mirage_children: 0,
            any_mirage_command_active: false,
            any_mirage_command_cd: false,
            has_scholar_preach_target: false,
            has_harpy_fast_action_target: false,
            any_ally_corroded: false,
            any_enemy_deadlock: false,
            any_rock_rebel_charging: false,
            has_eater_devour_target: false,
            has_left_three_ally: true,
            has_right_three_ally: true,
            any_ally_captured_by_svarog: false,
            svarog_summoner_disabled: false,
            xuanlu_twig_counts: [0; 4],
            xuanlu_boss_has_atk_buff: false,
            living_swarm_teammates: 0,
            sunday_active_echoes: 0,
            has_unsoulfreed_statue: false,
            aventurine_has_gamble_losers: false,
            evil_lotus_any_ally_happy_or_puppet: false,
            as_cocolia_any_ally_frozen: false,
            as_cocolia_living_ice_edges: 0,
        };
        let mut rng = Rng::new(1);
        let mut state = kit.init_runtime_state();
        assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(0));
        assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(1));
        assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(0));
        assert_eq!(kit.debuff_resist_for("STAT_DOT_Burn"), 10_000);
        assert_eq!(kit.debuff_resist_for("STAT_DOT_Bleed"), 0);
    }
}
