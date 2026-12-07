//! Official enemy registry, shared enums, and dispatch entry points.
//! Generic catalog, runtime state, and kit builders live in submodules.

pub(super) mod amphoreus;
pub(super) mod apocalyptic_shadow;
mod catalog;
pub(super) mod erxiang;
pub(super) mod herta_station;
mod hooks;
pub(super) mod jarilo;
mod kit;
pub(super) mod luofu;
mod on_hit;
pub(super) mod penacony;
mod runtime;

use crate::{
    BattleError,
    fixture::{Element, Stats},
    rng::Rng,
};

use super::combat_status::EdictRule;

pub use catalog::{OfficialEnemyStats, official_enemy_stats, supports_official_enemy};
pub use kit::OfficialEnemy;
pub(super) use kit::{
    EnemyActionSelector, EnemyCounterSpec, EnemyDebuffKind, EnemyDotScale, EnemyDotSpec,
    EnemyOnHit, EnemySkillPlan, OfficialEnemyKit, build_official_enemy,
};
pub(super) use runtime::{
    EnemyBuffKind, EnemyRuntimeState, EnemySelectContext, EnemyTurnFlow, VanityCrownState,
};

use catalog::{
    RawEnemy, catalog, rank_tier_for, ratio_to_bp, resolve_enemy_stats, scaled_u32, scaled_u64,
};
use kit::EliteKitSpec;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EnemyPassiveKind {
    None,
    MirrorMemeCopy,
    ArgentiBoss,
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
    Xuanlu,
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
pub(super) enum EnemySkillAction {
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
    SummonAllies {
        count: u8,
        grant_extra_action: bool,
        inherit_current_hp: bool,
        delay_ratios_bp: [u32; 2],
    },
    HertaStation(herta_station::Skill),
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
    SingleAttackMaxHpRatio {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
        restore_extra_action: bool,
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
    SelfTempDamageBuff {
        damage_bonus_bp: u32,
        max_stacks: u8,
        turns: u32,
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
    SingleAttackScaledByAuxStacks {
        element: Element,
        base_multiplier_bp: u32,
        per_stack_multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    ApplyEdict {
        rule: EdictRule,
    },
    ChargeSkill,
    BlastAttackBonusVsFear {
        element: Element,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        fear_bonus_multiplier_bp: u32,
        main_sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
    },
    AllAttackExitEnhanced {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
        restore_extra_action: bool,
    },
    InflictRandomDot {
        single_target: bool,
        dot_a: EnemyDotSpec,
        dot_b: EnemyDotSpec,
        apply_both: bool,
        enter_dot_charge: bool,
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
    NoOp,
    AllTaunt {
        base_chance_bp: u32,
        turns: u32,
    },
    SplitSingleTailAttack {
        element: Element,
        hit_count: u8,
        per_hit_split_bp: u16,
        final_hit_split_bp: u16,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    W5GuardianStrike {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    },
    Jarilo(jarilo::Skill),
    Luofu(luofu::Skill),
    Amphoreus(amphoreus::Skill),
    ApocalypticShadow(apocalyptic_shadow::Skill),
    Erxiang(erxiang::Skill),
    Penacony(penacony::Skill),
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
    XuanluYellowTwigBuff {
        attack_bp: u32,
        turns: u32,
    },
    XuanluYellowTwigCounter,
    XuanluFruitTwigGrow {
        is_final: bool,
    },
    SamStingAttack {
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        wind_shear_bp: u16,
        wind_shear_turns: u32,
    },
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
    GuijiComedianStrike {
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
    DeathTombIdle,
    AquilaPartIdle,
    AquilaCrowAction {
        single_bp: u32,
        sp_hit_milli: u32,
        temp_add: u32,
        thunder_add: u8,
    },
    FlameReaverVesselIdle,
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
    SparkleConOutputNodeAct {
        is_ally_node: bool,
    },
    EvilLotusBudBloom,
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
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EliteAiKind {
    HertaStation(herta_station::Ai),

    W5Guardian,
    Jarilo(jarilo::Ai),
    Luofu(luofu::Ai),
    Amphoreus(amphoreus::Ai),
    ApocalypticShadow(apocalyptic_shadow::Ai),
    Erxiang(erxiang::Ai),
    Penacony(penacony::Ai),
    SvarogArm,
    XuanluYellowTwig,
    XuanluFruitTwig,
    DeathTomb,
    AquilaPart,
    AquilaCrow,
    FlameReaverVessel,
    AntiCreatorPartMythos,
    AntiCreatorPartLogos,
    PolluxArm,
    SparkleConOutputNode,
    SparkleConAssistant,
    PomPomKingEnemyNanny,
    EvilLotusBud,
    AsDoomsdayRightHand,
    AsDoomsdayEngine,
    AsDoomsdayLeftHand,
    AsStarcrusherGnawSting,
    AsStarcrusherLesserSting,
    AsCocoliaGepard,
    AsCocoliaIceEdge,
}

impl OfficialEnemyKit {
    #[expect(clippy::too_many_lines)]
    pub fn init_runtime_state(&self) -> EnemyRuntimeState {
        let skill_cooldowns = match &self.selector {
            EnemyActionSelector::Sequence(_) => Vec::new(),
            EnemyActionSelector::Elite(EliteAiKind::Jarilo(jarilo::Ai::Silvermane(
                jarilo::silvermane::Ai::Vagrant,
            ))) => vec![0],
            EnemyActionSelector::Elite(EliteAiKind::Jarilo(jarilo::Ai::Silvermane(
                jarilo::silvermane::Ai::SilvermaneCannoneer,
            ))) => vec![1],
            EnemyActionSelector::Elite(_) => Vec::new(),
            EnemyActionSelector::CooldownWeighted(decisions) => decisions
                .iter()
                .map(|decision| decision.initial_cd)
                .collect(),
        };
        let initial_phase = if matches!(
            self.selector,
            EnemyActionSelector::Elite(EliteAiKind::Jarilo(jarilo::Ai::Fragmentum(
                jarilo::fragmentum::Ai::Stormbringer
            )))
        ) {
            3
        } else {
            1
        };
        let initial_flag = match self.selector {
            EnemyActionSelector::Elite(
                EliteAiKind::Penacony(penacony::Ai::Troupe(penacony::troupe::Ai::MrDomescreen))
                | EliteAiKind::Amphoreus(amphoreus::Ai::Titans(amphoreus::titans::Ai::Pollux))
                | EliteAiKind::ApocalypticShadow(apocalyptic_shadow::Ai::BossesB(
                    apocalyptic_shadow::bosses_b::Ai::Instigator,
                )),
            ) => 0,
            EnemyActionSelector::Elite(
                EliteAiKind::Luofu(luofu::Ai::Abundance(luofu::abundance::Ai::WoodenLupus))
                | EliteAiKind::Jarilo(jarilo::Ai::Boss(jarilo::bosses::Ai::Bronya)),
            ) => 2,
            _ => 1,
        };
        let initial_aux_counter = match self.selector {
            EnemyActionSelector::Elite(EliteAiKind::Jarilo(jarilo::Ai::Boss(
                jarilo::bosses::Ai::Gepard,
            ))) => 1,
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
                    EliteAiKind::Penacony(penacony::Ai::Troupe(penacony::troupe::Ai::WinderGoon))
                        | EliteAiKind::Luofu(luofu::Ai::Aurumaton(
                            luofu::aurumaton::Ai::AurumatonGatekeeper
                        ))
                        | EliteAiKind::Erxiang(erxiang::Ai::ElitesA(
                            erxiang::elites_a::Ai::PalettePeacock
                        ))
                        | EliteAiKind::Penacony(penacony::Ai::BossesB(penacony::bosses_b::Ai::Sam))
                        | EliteAiKind::Erxiang(erxiang::Ai::BossesB(erxiang::bosses_b::Ai::Apoli))
                        | EliteAiKind::ApocalypticShadow(apocalyptic_shadow::Ai::BossesB(
                            apocalyptic_shadow::bosses_b::Ai::Feixiao
                        ))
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
}

#[expect(clippy::too_many_lines)]
fn select_elite_skill(
    kind: EliteAiKind,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match kind {
        EliteAiKind::HertaStation(ai) => herta_station::select_skill(ai, state, ctx),
        // 1013010 自动机兵•灰熊: AIFlag 1:Skill01->2, 2:Skill05(summon)->3, 3:Skill04(Taunt)->4 (disable OneMorePerTurn),
        // 4:Skill02(Overload, ends turn)->5, 5:Skill03(Annihilation, ends turn)->1 (restore OneMorePerTurn)
        // 2023010 「药王秘传」炼形者: Action 1 (OneMore) always Skill01 (震击); Action 2 advances W2_Abomi04_00_AICounter:
        // 1->2 Skill04(召遣), 2->3 Skill03(劫雷), 3->4 Skill02(霆罚), 4->5 Skill03, 5->6 Skill04, 6->7 Skill02, 7->6 Skill03
        // 8033010 资深员工•组长: 2 actions/turn. AIFlag 1:S1->2; 2:(OneMore? S1: (teammates<=3? S5:S6)->3);
        // 3:S4->4; 4:(OneMore? S1: S2->5); 5:S3->6; 6:(OneMore? S1: (teammates<=3? S5:S6)->7);
        // 7:S4->8; 8:(OneMore? S1: S6->1); break<=5 -> 9:(teammates<=3? S5:S6)->4; break>5 -> 10:S1->6
        // 1013020 自动机兵•齿狼: InsertFlag -> Skill11; else 1:Skill09 -> 2:Skill07(if !OneMore else Skill09) -> 3:Skill06
        // 1023010 炽燃徘徊者: 1:Skill06 -> 2:Skill07 -> 3:(if !Burning && !CD: Skill01; else if Burning: Skill02->4; else Skill07->4) -> 4:(if !Burning && !CD: Skill01; else Skill06->3)
        // 8003050 兴风者: (ai_phase=Counter1, ai_flag=Counter2), starts at (3,1)
        // 2013020 金人勾魂使: armed Skill04 (score 0.75) > normal 1:Skill01 -> 2:Skill02 -> 3:Skill02 -> 4:Skill03
        // 2023020 丰饶灵兽•长右: 1:Skill04(end) -> 2:Skill03 -> 3:Skill01(end) -> 4:Skill03 -> 5:Skill01(end) -> 6:Skill03 -> 7:Skill02(end+Weak) -> 8:Skill05
        // 8003040 蚕食者之影: 1/2:Skill02 -> 3:Skill03 -> 4:Skill05(9 layers) -> 5:Skill04/06(liberation) -> 6:Skill03 -> 1
        // 8003030 守护者之影: 1:Skill01 -> 2:(Edict or Blast) -> 3:(Edict or Single) -> 4/5:(HP<=35% upgrades) -> 6:Skill06(8-hit Bounce)
        // 2023030 承露天人: 1:Skill03 -> 2:Skill02 -> 3:Skill01(5-hit Bounce) -> 4:(if OneMore: Skill03 else Skill04 Charge) -> 5:Skill05(Prana Siphon) -> 6:Skill03
        // 2033010 咆哮灵柩: Phase 1 (Normal, 2 actions): 1:Skill01 <-> 2:Skill02; Phase 2 (Moon Rage, 1 action): 4:Skill04 <-> 5:Skill05
        // 3003010 惊梦剧团的十七分熟: 1:Skill01 -> 2:Skill02 -> 3:Skill02 -> 4:Skill01; 6:Skill05(Mishap)->1, 7:Skill06(Ignite)->8, 8:Skill04(AoE)->1
        // 3003030 「身陷樊笼的往昔」: 1:Skill01 -> 2:Skill03 -> 3:Skill03 -> 4:(OneMore? Skill03: Skill04->5) -> 5:Skill05 -> 6:Skill01->1; 7(break):Skill03->6
        // 3003050 「醉于盛会的此刻」: 1:Skill02 -> 2:(OneMore? Skill02 : any_dot? Skill04->3 : Skill01->1) -> 3:Skill05->4 -> 4:Skill01->1; 7:Skill02->6 -> 6:Skill01->1
        // 3013010 忆域迷因「狂怒褪去之壳」: Action 1 (OneMore): 1:Skill01->2, 2:Skill06->3, 3:Skill04->1; Action 2 (!OneMore): Skill07
        // 1002020 流浪者: Skill02 (鼓舞, InitialCD=1 -> 0, CD=2 -> 1) when an eligible non-1002020 unbuffed teammate exists; else Skill01 (铲击)
        // 1002030 银鬃炮手: if self is supported -> Skill01 (0.5); else Skill02 (InitialCD=2 -> 1, CD=2 -> 1) when unsupported teammate exists (0.2 > 0.1); else Skill01
        // 8001030 无想面具: flag 1 -> (alone ? Skill01 : Skill02) & flag=2; flag 2 -> Skill01 & flag=1
        // 2022010 魔阴身士卒: if has Rebirth -> Skill01 (梢杀), else Skill02 (梢杀)
        // 2022020 「药王秘传」内丹士: if AttackCount < 2 && unmarked living party target exists -> Skill01 (种丹); else Skill02 (役雷)
        // 2022110 魔阴武弁: if has 嗔恚 -> Skill02 (锯恶•斩), else Skill01 (锯恶•斫)
        // 1023020 深寒徘徊者: AICounter 1:(<=4 enemies & 0 summons? Skill05 : Skill01)->2 -> 2:Skill06->3
        // -> 3:Skill01->(SummonFlag? 4 : 8) -> 4:(OneMore? Skill06->8 : summons<1? Skill08->9 : Skill07->7)
        // -> 7:Skill09->8 | 9:Skill01->8 -> 8:(<=4 enemies & 0 summons? Skill05 : Skill06)->3
        // 2013010 金人司阍: AICounter 1:Skill01(儆惧); AICounter 2 (罚恶模式): OneMore? Skill02(戒退) : Skill03(缚束)
        // 3003020 惊梦剧团的甜猿泰山: 1:Skill01->2 -> 2:(<=3 teammates? Skill03 : Skill01)->3 -> 3:Skill01->4
        // -> 4:Skill04(酬宾喷泉)->5 -> 5:Skill02(无限畅饮)->1; 6(break during charge): (<=3? Skill03 : Skill01)->4
        // 3003040 「同音共律的来日」: 1:Skill01->2 -> 2:Skill02->3 -> 3:Skill03->4 -> 4:Skill04->5 -> 5:Skill05->6 -> 6:Skill01->1
        // 3002010 惊梦剧团的圆幕先生: Fright (enhanced_state=false) -> Skill02 (惊吓播报);
        // Surprise (enhanced_state=true): ai_flag != 1 -> Skill01 (惊喜综艺, sets ai_flag=1); ai_flag == 1 -> Skill03 (频道切换 -> Fright)
        // 3002040 惊梦剧团的发条暴徒: 1:(usage<12 ? Skill01->2 : Skill03) -> 2:Skill02->3 -> 3:Skill03->1
        // 3012040 忆域迷因「虚荣永无餍足」: if eligible non-ghost unpossessed teammate exists -> Skill01 (浮名加封), else Skill02 (NoOp)
        // 2022050 丰饶灵兽•奎木: starts at AIFlag=2 -> (living_teammates >= 4 ? Skill01 : Skill02) & set 1; AIFlag=1 -> Skill01 & set 2
        // 5012020 治安忠犬: if not guarding and a valid unguarded teammate (rank <= 3) exists -> Skill02 护卫; else Skill01 缉拿
        // 4062010 金血忆灵•雉形: Monster_W4_Turkey_00_AI.json
        // Has MMonster_W4_Turkey_00_Skill02_Power (enhanced_state) -> Skill01 (罪血啄食), else Skill02 (罪血共鸣).
        // 5012090 SD民用机铠: Monster_W3_Clock_03_AI.json
        // Starts at AIFlag=1 -> set 2 & Skill01 (力量强化中); AIFlag=2 -> set 1 & Skill02 (风车破颜拳).
        // 4032030 黑潮蚀斧: AIFlag=1 -> Skill01 (怒潮炽斧); AIFlag=2 (set by 仇隙 on ally death) -> set AIFlag=1, Skill02 (仇心忿火)
        // 4032040 黑潮参议: AIFlag=1 -> if floor(DarkTeamCount/2) - DarkTeamStealthCount >= 1 then AIFlag=2 + Skill01 (潜伏) else Skill02;
        // AIFlag=2 -> AIFlag=1 + (has Stealth ? Skill03 (阴谋的躁动) : Skill02 (破灭的理性))
        // 4052020 泡影稚子: if !CommandMarkLevel && !CommandMarkLevelCD && !CommandMarkDarkTeam && living MirageChild >= 2 -> Skill02 (向蜃楼冲锋),
        // else Skill01 (反刍腐烂的梦)
        // 4012020 天谴哲人: prefers Skill01 「斗争即正义」 if any living enemy teammate lacks BookTarget; otherwise Skill02 「战是万物父」.
        // 4012040 天谴歌队: uses Skill03 礼赞尼卡多利 if not in Halo state, not enhanced by another Choir, and has >=1 teammate; else Skill02 投进柔软的火焰.
        // 4022010 流星铁鹰: uses Skill02 如流星闪耀 once _ListenSkillUsed == 1 and >=1 teammate lacks FastAction; else Skill01 划破夜空.
        // 4033010 黑潮蚀魔: AIFlag 1->Skill01(->2), 2->Skill02(->3), 3->(any_ally_corroded ? Skill03 : Skill06)(->4),
        // 4->if Charge_Complete (enhanced_state): (OneMore ? Skill01 : Skill04(->5)), else Skill02(->3),
        // 5->Skill05(->3).
        // 4033020 黑潮斗将: AIFlag 1->Skill01(->2), 2->(!any_enemy_deadlock ? Skill02(->3) : Skill01(->2)),
        // 3/4/5->Skill03(+=1), 6->Skill04(->1).
        // 4033030 黑日狮鹫: AIFlag 1->Skill01(->2),
        // 2->if OneMore: Skill01 (keep 2), else (->3, living_teammates >= 4 ? Skill01 : Skill02),
        // 3->Skill01(->4),
        // 4->if OneMore: Skill01 (keep 4), else (->5, Skill03),
        // 5->Skill04(->1).
        // 4053020 飓风大母: AIFlag 1->Skill01(->2), 2->Skill02(->3), 3->Skill01(->4),
        // 4->if OneMore: Skill01(->4), else Skill03(->5),
        // 5->Skill05(->5), 6->Skill04(->6).
        // 5013010 摇滚狂徒: Monster_W4_Claymore_02_AI.json
        // AIFlag 1 -> set 3, Skill01 (左扫弦！);
        // AIFlag 3 -> if OneMore (has_more_actions) or another RockRebel is charging: (if another charging set 5) Skill02 (右扫弦！); else set 4, Skill03 (演出彩排);
        // AIFlag 4 -> set 2, Skill04 (摇滚时刻！);
        // AIFlag 2 -> set 5, Skill02 (右扫弦！);
        // AIFlag 5 -> set 1, Skill05 (燥起来吧！).
        // 5013030 画板孔雀: Monster_W5_Peacock_00_AI.json
        // Colorless -> Skill01 (妙手);
        // Colorful + OneMore (has_more_actions) -> Skill03 (扫色);
        // Colorful + !OneMore -> AIFlag 1 sets 2 & Skill04 (挥舞斑斓), AIFlag 2 sets 1 & Skill05 (调色盘溃流).
        // 5013040-5013070 破晓战队 (苍翼/赤焰/曙光/灰烬): Monster_W5_Ranger_00_AI.json
        // AIFlag 1->2 Skill01 (破晓战刃); 2->3 Skill02 (破晓飞轮); 3->4 Skill02;
        // 4->5 Skill03 (破晓意志/开盾); 5->5 Skill04 (破晓剑影舞); 6->1 Skill05 (破晓退散).
        // 5023010 乐变化天人 (and split clones 5023011 / 5023012): 2 actions/turn (OneMorePerTurn).
        // Skill indices: 0 = Skill01 狂喜吐息, 1 = Skill02 欢乐笑语, 2 = Skill03 笑蕾, 3 = Skill04 极乐螺旋.
        // AIFlag 1: S1->2; 2: (OneMore? S1->2 : S2->3); 3: S2->4; 4: (OneMore? S1->4 : S3->5);
        // 5: S4->6; 6: (OneMore? S2->8 : S1->7); 7: S2->8; 8: (OneMore? S2->8 : S3->5).
        // 5023020 吞神子嗣: 2 actions/turn (OneMorePerTurn).
        // Skill indices: 0 = Skill01 暴食祭, 1 = Skill02 生贽的饱食, 2 = Skill04 群兽的飨宴.
        // AIFlag 1: S1->2; 2: ->1, if Eater active -> S4, else if valid un-devoured non-servant ally -> S2, else S4.
        // 5033010 渊兽原体: 2 actions/turn (OneMorePerTurn).
        // Skill indices: 0 = Skill01 截击捕食行为, 1 = Skill02 饥饿的吐息, 2 = Skill03 拟态发光诱饵, 3 = Skill04 原初的圣餐.
        // AIFlag 1: S2->2; 2: S3->3; 3: S4->4; 4: S1->1. OnBeingBreak resets AIFlag=1.
        // 8033020 「灯塔」: 2 actions/turn (OneMorePerTurn).
        // Skill indices: 0 = Skill01 光辉扫击, 1 = Skill02 正道战线, 2 = Skill03 不屈正义, 3 = Skill04 除恶务尽.
        // AIFlag 1: (living_dark_team_count < 5 ? S2 : S1)->5; 5: (OneMore? S1->5 : S3->6); 6: S4->7; 7: S1->1.
        // 8032040 千星戍卫: always casts Skill01 何物从天而降？ (SkillP01 toggles 正义执行 and follows up with Skill02).
        EliteAiKind::W5Guardian => Some(0),
        // 4013010 天谴先锋: 2 actions/turn. AIFlag 1: Skill01(or 02)->5; 5: Skill05(Summon)->2;
        // 2: Skill02(or 01)->3; 3: if OneMore: Skill01(or 02) else Skill03(Charge, disables OneMore)->4;
        // 4: Skill04(Shared Bloodbath, restores OneMore)->1.
        // 4023010 正阳狮鹫: 2 actions/turn. AIFlag 1: Skill01->2; 2: Skill02(Summon+Sweep)->3;
        // 3: Skill01->4; 4: Skill03(Lock+Charge, disables OneMore)->5; 5: Skill04(Praise Aquila, restores OneMore)->1.
        // 4023020 月夜天马: 2 actions/turn. AIFlag 1: Skill01->2; 2: Skill03(Lock2+Charge, disables OneMore)->3;
        // 3: Skill04(Sixfold Full Moon, restores OneMore)->4; 4: Skill01->5; 5: Skill02(Sweep)->1.
        // 4053010 波涛夫人: 2 actions/turn. AIFlag 1: Skill01->2; 2: Skill02->3;
        // 3: (dark<5? Skill03: Skill01)->4; 4: (OneMore? Skill01: Skill04+disable OneMore->5);
        // 5: (OneMore? Skill02: Skill05, stays 5 until BattleEvent 20020 or Break resets to 1).
        // 4063010 金血忆灵•翼蛇形: 2 actions/turn.
        // 1: Skill02->2; 2: (OneMore? Skill01: Skill03 Charge->3); 3: Skill04->4;
        // 4: Skill01->5; 5: (OneMore? Skill02: Skill03 Charge->6); 6: Skill04->1.
        // 3012010 忆域迷因「何物藏于镜中」: AIFlag 1 -> Skill01 镜像认同 (-> 2); AIFlag 2 -> Skill02 (mimic attack).
        // 1004010 可可利亚: 2 actions/turn (OneMorePerTurn).
        // AIFlag 1->2: Skill06; 2->3: Skill06; 3->4: (living_teammates<1? Skill02 : Skill06);
        // 4->5: Skill04 (Freeze); 5->6: Skill05 (Charge, ends turn); 6->1: Skill03 (Punishment AoE, ends turn).
        EliteAiKind::Jarilo(ai) => jarilo::select_skill(ai, state, ctx, rng),
        EliteAiKind::Luofu(ai) => luofu::select_skill(ai, state, ctx),
        EliteAiKind::Amphoreus(ai) => amphoreus::select_skill(ai, state, ctx, rng),
        EliteAiKind::ApocalypticShadow(ai) => apocalyptic_shadow::select_skill(ai, state, ctx, rng),
        EliteAiKind::Erxiang(ai) => erxiang::select_skill(ai, state, ctx, rng),
        EliteAiKind::Penacony(ai) => penacony::select_skill(ai, state, ctx, rng),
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
        // 2004020 云骑骁卫•彦卿: 2 actions/turn (OneMorePerTurn).
        // Counter 1,4,7: Skill01; 2: (>=3 enemies? Skill03 : Skill02 Summon Swords);
        // 3,5: Skill04; 6: Skill03; 8: Skill05 Charge; 9: Skill06 AoE -> reset 1.
        // 2024010 丰饶玄鹿: 2 actions/turn, 2 phases + CanUseUltra override -> Skill08 斑龙触.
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
        // 3024030 示死祸源：深魇蝗灾 (Monster_W3_Sam_01_AI): 1 phase, 2 actions/turn.
        // AIFlag 1:Skill01Pre->2; 2:Skill04 变身->3; 3:Skill03 超单攻->4; 4:Skill06 提速->5;
        // 5:Skill01 单攻->6; 6:Skill02 扩散->3; 7:Skill05 群攻(死灭本能满)->5.
        // 3025010 「齐响诗班」神主日 (Monster_W3_Sunday_00_AI): 3 phases, 2 actions/turn (P1-2), 1/turn (P3).
        // P1: 1:Skill01->2; 2:Skill04 渐快->3; 3:(active_echoes>=1 ? Skill05 : Skill052)->4;
        //     4:Skill02->5; 5:Skill01->6; 6:Skill03 在梦中的->1.
        // P2: 1|8:Skill01->+1; 2:Skill07 渐宽广->3; 9:Skill07->5; 3|5:Skill02->+1; 4:Skill03->5;
        //     6:(OneMore ? Skill02 keep 6 : Skill042 渐强->7); 7:Skill06 暴风骤雨的->1.
        // P3: (!time_pause || counter>=1) -> Skill09 太初有道; else -> Skill10 太初有为 (AIFlag=1).
        // 3024010 银枝: 2 actions/turn, 2 phases (Monster_W2_Argenti_00_AI).
        // Skills: 0=Skill01 虔诚, 1=Skill02 渐臻虔诚, 2=Skill03 枪与盾(P1), 3=Skill04 坚韧灵魂,
        //         4=Skill05 纯美的勇气赞歌, 5=Skill07 枪与盾(P2).
        // 8034010 「石心十人」诡弈砂金: 2 actions/turn, 2 phases (Monster_W3_Aventurine_00_AI).
        // Skills: 0=Skill01 押以重注, 1=Skill02 分散投资, 2=Skill03 点数喷泉,
        //         3=Skill04 对赌时刻(P1), 4=Skill05 豪赌盛宴(P2), 5=Skill07 胜者通杀(P2).
        // 3014020 忆域迷因「何物朝向死亡」: 2-phase Boss, 2 actions/turn (Monster_W3_Death_00_AI).
        // Skills: [0]=Skill01 葬仪之吻, [1]=Skill02 沦没黑雨, [2]=Skill03 锋锐悼词,
        //         [3]=Skill04 光明消歇, [4]=Skill06 步入良夜, [5]=Skill07 如水逝于水中.
        // 3012030 永眠墓碣: never acts (301203002 一切逝去的时间).
        EliteAiKind::DeathTomb => Some(0),
        // 3024020 「星核猎手」萨姆: 1-phase Boss, Monster_W3_Sam_00_AI.
        // Skills: [0]=Skill01 轰炎推进, [1]=Skill02 天火, [2]=Skill03 焦土作战,
        //         [3]=Skill04 次级燃烧, [4]=Skill05 超新星过载.
        // 4015011 至高，至阳，天空的化身 (Aquila): 3-phase BigBoss, Monster_W4_DawnsEye_00_AI.
        // Skills:
        //   P1: [0]=Skill01P1 击三千里之火, [1]=Skill02P1 抟九万里之炎, [2]=Skill03P1 止长昼月之息,
        //       [3]=Skill04P1 烜，若垂天之云, [4]=Skill05P1 怒，焚晨昏日星
        //   P2: [5]=Skill01P2 鸣三千里之雷, [6]=Skill02P2 策九万里之电, [7]=Skill03P2 落机缘月之光,
        //       [8]=Skill04P2 霆，如山摇海倾, [9]=Skill05P2 愤，破昼夜长空
        //   P3: [10]=Skill01P3 自灰烬彼岸, [11]=Skill02P3 落灭死残星, [12]=Skill03P3 张怖寂魔眼,
        //       [13]=Skill04P3 烬灰死寂•诸神屠灭
        EliteAiKind::AquilaPart => Some(0),
        EliteAiKind::AquilaCrow => Some(0),
        // 4034010 至黑之剑，盗火行者 (Flame Reaver): 2-phase LittleBoss, Monster_W4_FireProwler_00_AI.
        // Skills: [0]=Skill01 亡死的黑云, [1]=Skill02 将尽的命数, [2]=Skill03 相混的道途,
        //         [3]=Skill06 幽冥的悼念, [4]=Skill05 却是必要的苦难, [5]=Skill04 沉默的悲叹,
        //         [6]=Skill07 莫因舍弃而哭泣.
        EliteAiKind::FlameReaverVessel => Some(0),
        // 4035010 反造物主，流溢之恨: 3-phase Boss, 1 action/turn (Monster_W4_IronTombCore_00_AI).
        // Skills: 0=Skill01 掷下血与伤, 1=Skill02 编织受难与死亡, 2=Skill03 莫要臣服暴政,
        //         3=Skill04 莫要困毙洞中, 4=Skill05 神的冠冕将要粉碎, 5=Skill06 灵的囚笼必遭焚毁,
        //         6=Skill07 去反抗，去毁灭, 7=Skill08 烧尽神国，弃绝世界.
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
        // 4014010 蛮神，疯王，纷争的化身 (Monster_W4_Nikadory_00_AI):
        // 2-phase Boss, 2 actions/turn. Initial AIFlag = 1.
        // Phase 1: 1->Skill01(0)->2->Skill03(4)->3->Skill04(6)->4->Skill05(8)->5->Skill02(2)->2
        // Phase 2: 1->Skill12(3)->2->Skill13(5)->3->Skill14(7)->4->(OneMore? Skill12(3) keep 4 : Skill05(8)->5)->5->Skill06(9)->6->Skill11(1)->1
        // 4014030 冥魂渡者，死龙残躯，玻吕刻斯 (Monster_W4_Pollux_00_AI):
        // 2-phase Boss, 1 action/turn. Initial AIFlag = 0.
        // Phase 1: 100->Skill05(4)->255(-1); 0->Skill01(0)->1->Skill03(2)->2->Skill02(1)
        //          ->3->(no PartStrong && pool>10% && living arm ? Skill04(3) : Skill01(0))->4->Skill03(2)->5->Skill02(1)->0
        // Phase 2: 100->Skill05(4)->7; 7->(pool>0 ? Skill06(5)->255(-1) : Skill02(1)->0);
        //          0->(no PartStrong && pool>10% && living arm ? Skill04(3) : Skill01(0))->1->Skill03(2)->2->Skill02(1)
        //          ->3->(no PartStrong && pool>10% && living arm ? Skill04(3) : Skill01(0))->4->Skill03(2)->5->Skill02(1)->0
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
        // 4064010 金血忆灵•裁定忘却之形 (Monster_W4_Serpent_01_AI):
        // 2-phase Boss, 2 actions/turn (OneMorePerTurn), 4 toughness layers (StanceCount=4).
        // Priority: P2 AIFlag=4 (score 1.5) -> Skill07->5;
        // Charge01 + AttackFlag=1 (score 1.0) -> Skill01;
        // Charge01 + AttackFlag=2 (score 1.0) -> Skill04;
        // P1: 1:Skill03->2; 2:(all_enemies<5? Skill02 : Skill05)->3; 3:(all_enemies<5? Skill02 : Skill05)->4; 4:Skill05->1.
        // P2: 1:Skill05->2; 2:Skill02->3; 3:(OneMore? Skill06->4 : Skill05->3);
        // 4:Skill07->5; 5:Skill03->6; 6:(all_enemies<5? Skill02 : Skill05)->7;
        // 7:(all_enemies<5? Skill02 : Skill05)->8; 8:(OneMore? Skill06->4 : Skill05->3).
        // 5014010 火花大会@Official (Monster_W5_Vtuber_00_AI):
        // skills: 0=Skill01(网络对线！), 1=Skill02(节奏带起来！), 2=Skill03(抬你上麦！), 3=Skill04(推流)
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
        // 5012120 「合金保姆」: alternates Skill01 (扫除) and Skill02 (泼脏水)
        EliteAiKind::PomPomKingEnemyNanny => {
            let idx = usize::from(state.ai_flag % 2);
            state.ai_flag = state.ai_flag.wrapping_add(1);
            Some(idx)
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
        // 8015030 万色返空主，归寂 (Monster_W5_AsatPramad_00_AI):
        // Phase 1: 1->2 Skill01; 2->3 Skill03; 3->4 Skill04; 4->1 Skill02.
        // Phase 2: 1->2 Skill02; 2->3 Skill03; 3->4 Skill02; 4->5 Skill05;
        //          5->6 Skill04; 6->7 Skill01; 7->8 Skill01; 8->1 Skill05.
        // Phase 3: 1->2 Skill01P3; 2->3 Skill06; 3->4 Skill02P3; 4->1 Skill06.
        // 2035012 业火焚心的影将军 (Monster_W2_Feixiao_00_AI_IF):
        // skills: 0=Skill01(枪刃•剑牙), 1=Skill02(巨钺•铁爪), 2=Skill03(束身天除),
        //         3=Skill07(风胄雷鞮), 4=Skill08(席卷乾圜，气吞坤矩), 5=Skill09(蚀心厉咒).
        // Phase 1: 1->2 Skill09/Skill01; 2->3 Skill03; 3->4 Skill09/Skill01; 4->1 Skill02.
        // Phase 2: 1->2 Skill09/Skill02; 2->3 Skill03; 3->4 Skill09/Skill01;
        //          4: if extra action -> stay 4 & Skill01, else -> 5 & Skill07;
        //          5->1 Skill08.
        // 8015022 乘间抵隙的煽动者 (Monster_W2_Huanlong_00_AI_IF):
        // skills: 0=Skill01(弹指•成风), 1=Skill02(扫尽尘云), 2=Skill03(虬根•丰饶之势),
        //         3=Skill04(虬根•破灭之势), 4=Skill05(弹指•鸣雷), 5=Skill06(悬星碎月•丰饶之势),
        //         6=Skill07(悬星碎月•毁灭之势), 7=Skill08(双生P1), 8=Skill09(盛怒),
        //         9=Skill10(玄根化生), 10=Skill11(双生P2), 11=Skill12(虬根•万曲),
        //         12=Skill13(空劫), 13=Skill14(万劫不复).
        // 8015012 诛尽杀绝的灭星兽: when exposed (all 3 parts down), recovers & revives parts on turn.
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
        // 2024016 弗有垂暮的不老仙 (Monster_W2_Xuanlu_00_AI_IF.json):
        // Phase 2 Ultra override: as_immortal_can_use_ultra -> Skill08 (3).
        // Standard rotation (Phase 1 & Phase 2): 1->Skill05(0), 2->Skill06(1), 3->Skill05(0),
        // 4->Skill07(2), 5->Skill06(1), 6->Skill09(4) -> 1.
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
    }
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

fn build_verified_elite_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    if let Some(spec) = herta_station::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = jarilo::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = luofu::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = penacony::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = amphoreus::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = erxiang::build_kit(raw)? {
        return Ok(Some(spec));
    }
    apocalyptic_shadow::build_kit(raw)
}
