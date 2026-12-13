mod ability;
mod analysis;
mod attack;
mod combat_status;
mod defeat;
mod elation;
mod enemy;
mod extra_turn;
mod official;
mod periodic;
mod protection;
mod resolve;
mod setup;
mod shock;
mod support;

use std::ops::Range;

use crate::{
    Action, ActionOrderEntry, BattleError, Command, Event, EventKind, LogMode, Outcome, Snapshot,
    StatusKind, UnitSnapshot,
    fixture::{Ability, GAUGE_FULL, SKILL_POINT_CAP, TURN_LIMIT, Target},
    rng::Rng,
};
use analysis::DummyDamage;
pub use analysis::{
    DprCharacter, DprCredit, DprHit, DprResult, DprScenario, DprTarget, STANDARD_DPR_SCENARIO,
    VictorySearch, VictorySolution, calculate_dpr, search_fastest_victory,
};
use combat_status::{BreakDot, Debuff, DebuffKind, Entanglement, HealOverTime};
use elation::{AHA_ACTION_ORDER_ID, AhaState};
pub use enemy::{OfficialEnemy, OfficialEnemyStats, official_enemy_stats, supports_official_enemy};
use extra_turn::ExtraTurns;
use official::{
    AcheronState, AventurineState, BailuState, BlackSwanTarget, DrRatioState, FeixiaoState,
    FuXuanState, FugueState, GallagherState, HanyaState, HuohuoState, Invigoration, JingYuanState,
    LuochaState, LynxResponse, MarchHuntState, Mechanics, MishaState, MozeState, SeeleState,
    SkillPoints, SushangState, TopazState, WeltState, XueyiState, YanqingState, YukongState,
};
pub use official::{
    CombatPath, CombatType, OfficialCharacter, OfficialStats, supports_official_dpr,
    supports_official_dpr_variant,
};
use periodic::{ActiveSkillDot, DotTiming, LukaState, SpecialDotTrigger};
use protection::{CounterState, Freeze, Shield};
use setup::Kit;
pub use setup::PreparedBattle;
use std::sync::Arc;
use support::{AllyBuff, AstaState, BronyaState, TingyunState};

#[derive(Clone, Copy)]
struct Status {
    source: usize,
    magnitude: u32,
    expires_after_turn: u32,
}

#[derive(Clone, Copy)]
struct SummonTurn {
    name: &'static str,
    speed_micros: u64,
    gauge_quanta: u64,
    advanced_to_front: bool,
    can_advance: bool,
}

impl SummonTurn {
    fn new(name: &'static str, speed_micros: u64) -> Self {
        Self::with_action_advance(name, speed_micros, true)
    }

    fn with_action_advance(name: &'static str, speed_micros: u64, can_advance: bool) -> Self {
        Self {
            name,
            speed_micros,
            gauge_quanta: GAUGE_FULL,
            advanced_to_front: false,
            can_advance,
        }
    }

    fn advance(&mut self, bp: u16) {
        if self.can_advance {
            self.gauge_quanta = self.gauge_quanta.saturating_sub(resolve::gauge_for(bp));
            self.advanced_to_front = self.gauge_quanta == 0;
        }
    }
}

// Equal AV and advance priority preserve unit, summon, countdown, enemy countdown, and Aha order.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum TurnSlot {
    Unit(usize),
    Summon(usize),
    Countdown(usize),
    EnemyCountdown,
    EnemyMantaCountdown,
    EnemyZandarCountdown,
    EnemySparkleConCountdown,
    EnemyPomPomKingCountdown,
    EnemyApoliMitosisCountdown,
    EnemyApoliInstabilityCountdown,
    EnemyGuijiGuestCountdown,
    EnemyGuijiShowtimeCountdown,
    EnemyAsKafkaRevealCountdown,
    Aha,
}

#[derive(Clone, Copy)]
struct ExtraToughness {
    source: usize,
    remaining: u16,
    maximum: u16,
}

#[derive(Clone, Copy)]
struct NestedSkill {
    actor: usize,
    copied_by: Option<usize>,
}

#[derive(Clone)]
struct UnitState {
    hp: u32,
    energy_milli: u32,
    toughness: u16,
    toughness_reduction_remainder: u8,
    extra_toughness: Option<ExtraToughness>,
    gauge_quanta: u64,
    summon_turn: Option<SummonTurn>,
    countdown: Option<SummonTurn>,
    memosprite_max_hp: Option<u32>,
    memosprite_generation: u32,
    normal_turns: u32,
    departed: bool,
    advanced_to_front: bool,
    statuses: [Option<Status>; StatusKind::COUNT],
    attack_bonus: Option<(u32, u32)>,
    crit_rate_bonus_bp: u32,
    frozen: Option<Freeze>,
    shocks: Vec<shock::Shock>,
    shields: Vec<Shield>,
    counter_state: CounterState,
    debuffs: Vec<Debuff>,
    heals_over_time: Vec<HealOverTime>,
    invigoration: Option<Invigoration>,
    bailu_state: BailuState,
    break_dots: Vec<BreakDot>,
    entanglement: Option<Entanglement>,
    lynx_response: Option<LynxResponse>,
    skill_dots: Vec<ActiveSkillDot>,
    charged_skill: bool,
    burning_targets_at_action_start: Vec<usize>,
    kafka_follow_up_charges: u8,
    black_swan: BlackSwanTarget,
    luka_state: LukaState,
    himeko_charge: u8,
    himeko_departure: official::HimekoDepartureState,
    hysilens_state: official::HysilensState,
    cipher_state: official::CipherState,
    cerydra_state: official::CerydraState,
    the_herta_state: official::TheHertaState,
    anaxa_state: official::AnaxaState,
    the_herta_interpretation: u8,
    march_hunt_state: MarchHuntState,
    moze_state: MozeState,
    ashveil_state: official::AshveilState,
    topaz_state: TopazState,
    jing_yuan_state: JingYuanState,
    jingliu_state: official::JingliuState,
    xueyi_state: XueyiState,
    sushang_state: SushangState,
    yanqing_state: YanqingState,
    ally_buffs: Vec<AllyBuff>,
    asta_state: AstaState,
    bronya_state: BronyaState,
    tingyun_state: TingyunState,
    sparkle_state: official::SparkleState,
    sunday_state: official::SundayState,
    qingque_state: official::QingqueState,
    dan_heng_il_state: official::DanHengIlState,
    permansor_state: official::PermansorState,
    ruan_mei_state: official::RuanMeiState,
    fugue_state: FugueState,
    dahlia_state: official::DahliaState,
    preservation_trailblazer_state: official::PreservationTrailblazerState,
    rappa_state: official::RappaState,
    destruction_trailblazer_state: official::DestructionTrailblazerState,
    harmony_trailblazer_state: official::HarmonyTrailblazerState,
    remembrance_trailblazer_state: official::RemembranceTrailblazerState,
    aglaea_state: official::AglaeaState,
    castorice_state: official::CastoriceState,
    phainon_state: official::PhainonState,
    hyacine_state: official::HyacineState,
    evernight_state: official::EvernightState,
    cyrene_state: official::CyreneState,
    robin_state: official::RobinState,
    robin_sunny_state: official::RobinSunnyState,
    firefly_state: official::FireflyState,
    boothill_state: official::BoothillState,
    yunli_state: official::YunliState,
    jade_state: official::JadeState,
    tribbie_state: official::TribbieState,
    blade_state: official::BladeState,
    blade_recast_state: official::BladeRecastState,
    mydei_state: official::MydeiState,
    aeon_aha_state: official::AeonAhaState,
    elation_trailblazer_state: official::ElationTrailblazerState,
    evanescia_state: official::EvanesciaState,
    pearl_state: official::PearlState,
    silver_wolf_999_state: official::SilverWolf999State,
    elation_debt: u32,
    sparxie_state: official::SparxieState,
    gallagher_state: GallagherState,
    hanya_state: HanyaState,
    misha_state: MishaState,
    welt_state: WeltState,
    seele_state: SeeleState,
    yukong_state: YukongState,
    luocha_state: LuochaState,
    lingsha_state: official::LingshaState,
    jiaoqiu_field: official::JiaoqiuField,
    dr_ratio_state: DrRatioState,
    feixiao_state: FeixiaoState,
    fu_xuan_state: FuXuanState,
    acheron_state: AcheronState,
    huohuo_state: HuohuoState,
    argenti_apotheosis: u8,
    saber_state: official::SaberState,
    gilgamesh_state: official::GilgameshState,
    archer_state: official::ArcherState,
    rin_state: official::RinState,
    crimson_knots: u8,
    rebloom_spent: bool,
    aventurine_state: AventurineState,
    aventurine_surf_state: official::AventurineSurfState,
    survival_triggered: bool,
    finished_turns: u32,
    next_attack_bonus_bp: u32,
    active_attack_bonus_bp: u32,
    pending_penetration: Option<(u32, u32)>,
    active_penetration_bp: u32,
    penetration_ready_after_turn: u32,
    ipc_performance_points: u8,
    ipc_performance_point_bp: u32,
    ipc_performance_points_gained_in_attack: u8,
    gold_blood_attack_damage: u32,
    corrosion_rally_bp: u32,
    corrosion_heal_per_target_bp: u32,
    corrosion_strongth_bonus_bp: u32,
    corrosion_strongth_active: bool,
    corrosion_strongth_triggered_in_attack: bool,
    corrosion_attack_hit_targets: Vec<usize>,
    outrage_target: Option<usize>,
    scholar_fire_damage_bp: u32,
    scholar_fire_expires_after_turn: u32,
    deadlock_owner: Option<usize>,
    deadlock_speed_bp: u32,
    deadlock_powerup_stacks: u8,
    deadlock_powerup_bp: u32,
    deadlock_win_bonus_bp: u32,
    deadlock_win_expires_after_turn: u32,
    sun_mark_owner: Option<usize>,
    moon_mark_owner: Option<usize>,
    manta_virus_pool: u32,
    manta_virus_turns: u32,
    manta_virus_trigger_bp: u32,
    manta_virus_source: usize,
    sam_predator_break_bp: u32,
    sam_predator_expires_after_turn: u32,
    aquila_corruption: u32,
    aquila_black_erosion: bool,
    anti_creator_time_lock_value: u8,
    anti_creator_time_lock_advance_step: u8,
    anti_creator_black_blood_hp_cap_reduction_bp: u32,
    nikador_glory_stacks: u8,
    pollux_thirst_blood: bool,
    pollux_slumber_active: bool,
    zandar_antinomy_turns: u8,
    zandar_antinomy_hp_loss_bp: u32,
    zandar_antinomy_saved_energy_milli: u32,
    sparkle_con_reward_stacks: u8,
    pom_pom_king_labor_joy_turns: u8,
    murata_painter_inferno_turns: u8,
    murata_painter_inferno_source: usize,
    evil_lotus_happiness_stacks: u8,
    evil_lotus_happiness_threshold: u8,
    evil_lotus_happiness_turn_gain: u8,
    evil_lotus_puppet_turns: u8,
    evil_lotus_severance_turns: u8,
    evil_lotus_severance_crit_dmg_bp: u32,
    evil_lotus_severance_duration: u32,
    evil_lotus_puppet_duration: u8,
    evil_lotus_crit_punchline_chance_bp: u32,
    apoli_decay_stacks: u8,
    apoli_phantom_turns: u8,
    guiji_punchline_bomb_stacks: u8,
    guiji_tragedy_core_turns: u8,
    as_doomsday_quantum_enchant: bool,
    as_doomsday_imaginary_enchant: bool,
    as_cocolia_locked_by: Option<usize>,
    as_kafka_suggestion: bool,
    as_immortal_nourish_stacks: u8,
    as_hoolay_blood_surge_stacks: u8,
    as_hoolay_battle_fervor_stacks: u8,
    as_hoolay_duel_hp_bonus: u32,
    as_hoolay_duel_atk_bonus: u32,
    as_feixiao_cursed_turns: u8,
    as_feixiao_wolf_bloodlust: u8,
    enemy_state: enemy::EnemyRuntimeState,
}

impl UnitState {
    fn magnitude(&self, status: StatusKind) -> u32 {
        self.statuses[status.index()].map_or(0, |status| status.magnitude)
    }
}

struct CheckedAction<'a> {
    ability: Ability<'a>,
    skill_points: SkillPoints,
    ultimate_cost_milli: Option<u32>,
}

/// A deterministic state machine advanced only by accepted commands and automatic actions.
#[derive(Clone)]
pub struct Battle<'a> {
    plan: &'a PreparedBattle,
    units: Vec<UnitState>,
    outcome: Outcome,
    av_micros: u64,
    wave_index: usize,
    territory_owner: Option<usize>,
    ordinary_actor: Option<usize>,
    extra_turns: ExtraTurns,
    normal_turns: u32,
    turn_sequence: u64,
    decision_index: u32,
    skill_points: u8,
    enemy_hp_lost: u32,
    rng: Rng,
    log: Option<Vec<Event>>,
    dummy_damage: Vec<DummyDamage>,
    crossed_half: Vec<usize>,
    action: Option<Action>,
    action_target: Option<usize>,
    nested_skill: Option<NestedSkill>,
    aha: Option<AhaState>,
    standalone_punchline: u32,
    attack_spent_skill_points: bool,
    attack_sp_spent: u8,
    attack_targets: Vec<usize>,
    attack_implants: Vec<(usize, usize)>,
    attack_damage: Option<u64>,
    tracks_attack_damage: bool,
    tracks_ally_damage: bool,
    tracks_active_abilities: bool,
    tracks_action_end_reactions: bool,
    tracks_skill_copies: bool,
    super_break_targets: Vec<resolve::SuperBreakTarget>,
    tracks_super_break: bool,
    observes_weakness_implants: bool,
    tracks_fixed_attack_toughness: bool,
    attack_index: u32,
    enemy_turn: Option<usize>,
    enemy_action: Option<usize>,
    enemy_attacked_party_in_action: bool,
    dot_timing: DotTiming,
    pending_dot_batch: bool,
    resolving_dot_echoes: bool,
    pending_follow_ups: std::collections::VecDeque<resolve::PendingAttack>,
    resolving_follow_up: bool,
    observes_enemy_debuffs: bool,
    enemy_debuff_targets: Option<Vec<usize>>,
    enemy_bloodlust_stacks: u8,
    enemy_moon_rage_active: bool,
    enemy_moon_rage_countdown: Option<SummonTurn>,
    enemy_manta_countdown: Option<SummonTurn>,
    enemy_zandar_countdown: Option<SummonTurn>,
    enemy_sparkle_con_countdown: Option<SummonTurn>,
    enemy_pom_pom_king_countdown: Option<SummonTurn>,
    enemy_apoli_mitosis_countdown: Option<SummonTurn>,
    enemy_apoli_instability_countdown: Option<SummonTurn>,
    enemy_guiji_guest_countdown: Option<SummonTurn>,
    enemy_guiji_showtime_countdown: Option<SummonTurn>,
    enemy_as_kafka_reveal_countdown: Option<SummonTurn>,
    manta_passive_up_threshold_reduction: u8,
    manta_passive_up_transfer_bp: u32,
    manta_passive_up_virus_turns: u32,
    manta_passive_up_virus_trigger_bp: u32,
    active_manta_virus_transfer: Option<(u32, u32, u32)>,
    sunday_team_shield: u32,
    anti_creator_black_blood_sp_cap_reduction: u8,
    as_instigator_abundance_stacks: u8,
    as_instigator_destruction_stacks: u8,
}

impl<'a> Battle<'a> {
    /// Advance automatic play to the first player decision or a terminal outcome.
    #[expect(clippy::too_many_lines)]
    pub fn start(plan: &'a PreparedBattle, mode: LogMode) -> Self {
        let mut battle = Self {
            plan,
            units: plan
                .units
                .iter()
                .map(|unit| UnitState {
                    hp: if matches!(unit.kit, Kit::Memosprite { .. }) || unit.kit.starts_dormant() {
                        0
                    } else {
                        unit.stats.hp
                    },
                    energy_milli: unit.starting_energy_milli,
                    toughness: unit.kit.max_toughness(),
                    extra_toughness: None,
                    toughness_reduction_remainder: 0,
                    gauge_quanta: u64::try_from(
                        u128::from(GAUGE_FULL) * u128::from(unit.kit.initial_delay_ratio_bp())
                            / 10_000,
                    )
                    .unwrap_or(GAUGE_FULL),
                    summon_turn: None,
                    countdown: None,
                    memosprite_max_hp: None,
                    memosprite_generation: 0,
                    normal_turns: 0,
                    departed: unit.kit.starts_dormant(),
                    advanced_to_front: false,
                    statuses: [None; StatusKind::COUNT],
                    attack_bonus: None,
                    crit_rate_bonus_bp: 0,
                    frozen: None,
                    shocks: Vec::new(),
                    shields: Vec::new(),
                    counter_state: CounterState::default(),
                    debuffs: Vec::new(),
                    heals_over_time: Vec::new(),
                    invigoration: None,
                    bailu_state: BailuState::default(),
                    break_dots: Vec::new(),
                    entanglement: None,
                    lynx_response: None,
                    skill_dots: Vec::new(),
                    charged_skill: false,
                    burning_targets_at_action_start: Vec::new(),
                    kafka_follow_up_charges: 0,
                    black_swan: BlackSwanTarget::default(),
                    luka_state: LukaState::default(),
                    himeko_charge: 0,
                    himeko_departure: official::HimekoDepartureState::default(),
                    hysilens_state: official::HysilensState::default(),
                    cipher_state: official::CipherState::default(),
                    cerydra_state: official::CerydraState::default(),
                    the_herta_state: official::TheHertaState::default(),
                    anaxa_state: official::AnaxaState::default(),
                    the_herta_interpretation: 0,
                    march_hunt_state: MarchHuntState::default(),
                    moze_state: MozeState::default(),
                    ashveil_state: official::AshveilState::default(),
                    topaz_state: TopazState::default(),
                    jing_yuan_state: JingYuanState::default(),
                    jingliu_state: official::JingliuState::default(),
                    xueyi_state: XueyiState::default(),
                    sushang_state: SushangState::default(),
                    yanqing_state: YanqingState::default(),
                    ally_buffs: Vec::new(),
                    asta_state: AstaState::default(),
                    bronya_state: BronyaState::default(),
                    tingyun_state: TingyunState::default(),
                    sparkle_state: official::SparkleState::default(),
                    sunday_state: official::SundayState::default(),
                    qingque_state: official::QingqueState::default(),
                    dan_heng_il_state: official::DanHengIlState::default(),
                    permansor_state: official::PermansorState::default(),
                    ruan_mei_state: official::RuanMeiState::default(),
                    fugue_state: FugueState::default(),
                    dahlia_state: official::DahliaState::default(),
                    preservation_trailblazer_state: official::PreservationTrailblazerState::default(),
                    rappa_state: official::RappaState::default(),
                    destruction_trailblazer_state: official::DestructionTrailblazerState::default(),
                    harmony_trailblazer_state: official::HarmonyTrailblazerState::default(),
                    remembrance_trailblazer_state: official::RemembranceTrailblazerState::default(),
                    aglaea_state: official::AglaeaState::default(),
                    castorice_state: official::CastoriceState::default(),
                    phainon_state: official::PhainonState::default(),
                    hyacine_state: official::HyacineState::default(),
                    evernight_state: official::EvernightState::default(),
                    cyrene_state: official::CyreneState::default(),
                    robin_state: official::RobinState::default(),
                    robin_sunny_state: official::RobinSunnyState::default(),
                    firefly_state: official::FireflyState::default(),
                    boothill_state: official::BoothillState::default(),
                    yunli_state: official::YunliState::default(),
                    jade_state: official::JadeState::default(),
                    tribbie_state: official::TribbieState::default(),
                    blade_state: official::BladeState::default(),
                    blade_recast_state: official::BladeRecastState::default(),
                    mydei_state: official::MydeiState::default(),
                    aeon_aha_state: official::AeonAhaState::default(),
                    elation_trailblazer_state: official::ElationTrailblazerState::default(),
                    evanescia_state: official::EvanesciaState::default(),
                    pearl_state: official::PearlState::default(),
                    silver_wolf_999_state: official::SilverWolf999State::default(),
                    elation_debt: 0,
                    sparxie_state: official::SparxieState::default(),
                    gallagher_state: GallagherState::default(),
                    hanya_state: HanyaState::default(),
                    misha_state: MishaState::default(),
                    welt_state: WeltState::default(),
                    seele_state: SeeleState::default(),
                    yukong_state: YukongState::default(),
                    luocha_state: LuochaState::default(),
                    lingsha_state: official::LingshaState::default(),
                    jiaoqiu_field: official::JiaoqiuField::default(),
                    dr_ratio_state: DrRatioState::default(),
                    feixiao_state: FeixiaoState::default(),
                    fu_xuan_state: FuXuanState::default(),
                    acheron_state: AcheronState::default(),
                    huohuo_state: HuohuoState::default(),
                    argenti_apotheosis: 0,
                    saber_state: official::SaberState::default(),
                    gilgamesh_state: official::GilgameshState::default(),
                    archer_state: official::ArcherState::default(),
                    rin_state: official::RinState::default(),
                    crimson_knots: 0,
                    rebloom_spent: false,
                    aventurine_state: AventurineState::default(),
                    aventurine_surf_state: official::AventurineSurfState::default(),
                    survival_triggered: false,
                    finished_turns: 0,
                    next_attack_bonus_bp: 0,
                    active_attack_bonus_bp: 0,
                    pending_penetration: None,
                    active_penetration_bp: 0,
                    penetration_ready_after_turn: 0,
                    ipc_performance_points: 0,
                    ipc_performance_point_bp: 0,
                    ipc_performance_points_gained_in_attack: 0,
                    gold_blood_attack_damage: 0,
                    corrosion_rally_bp: 0,
                    corrosion_heal_per_target_bp: 0,
                    corrosion_strongth_bonus_bp: 0,
                    corrosion_strongth_active: false,
                    corrosion_strongth_triggered_in_attack: false,
                    corrosion_attack_hit_targets: Vec::new(),
                    outrage_target: None,
                    scholar_fire_damage_bp: 0,
                    scholar_fire_expires_after_turn: 0,
                    deadlock_owner: None,
                    deadlock_speed_bp: 0,
                    deadlock_powerup_stacks: 0,
                    deadlock_powerup_bp: 0,
                    deadlock_win_bonus_bp: 0,
                    deadlock_win_expires_after_turn: 0,
                    sun_mark_owner: None,
                    moon_mark_owner: None,
                    manta_virus_pool: 0,
                    manta_virus_turns: 0,
                    manta_virus_trigger_bp: 0,
                    manta_virus_source: 0,
                    sam_predator_break_bp: 0,
                    sam_predator_expires_after_turn: 0,
                    aquila_corruption: 0,
                    aquila_black_erosion: false,
                    anti_creator_time_lock_value: 0,
                    anti_creator_time_lock_advance_step: 0,
                    anti_creator_black_blood_hp_cap_reduction_bp: 0,
                    nikador_glory_stacks: 0,
                    pollux_thirst_blood: false,
                    pollux_slumber_active: false,
                    zandar_antinomy_turns: 0,
                    zandar_antinomy_hp_loss_bp: 0,
                    zandar_antinomy_saved_energy_milli: 0,
                    sparkle_con_reward_stacks: 0,
                    pom_pom_king_labor_joy_turns: 0,
                    murata_painter_inferno_turns: 0,
                    murata_painter_inferno_source: 0,
                    evil_lotus_happiness_stacks: 0,
                    evil_lotus_happiness_threshold: 6,
                    evil_lotus_happiness_turn_gain: 2,
                    evil_lotus_puppet_turns: 0,
                    evil_lotus_severance_turns: 0,
                    evil_lotus_severance_crit_dmg_bp: 8_000,
                    evil_lotus_severance_duration: 2,
                    evil_lotus_puppet_duration: 2,
                    evil_lotus_crit_punchline_chance_bp: 2_500,
                    apoli_decay_stacks: 0,
                    apoli_phantom_turns: 0,
                    guiji_punchline_bomb_stacks: 0,
                    guiji_tragedy_core_turns: 0,
                    as_doomsday_quantum_enchant: false,
                    as_doomsday_imaginary_enchant: false,
                    as_cocolia_locked_by: None,
                    as_kafka_suggestion: false,
                    as_immortal_nourish_stacks: 0,
                    as_hoolay_blood_surge_stacks: 0,
                    as_hoolay_battle_fervor_stacks: 0,
                    as_hoolay_duel_hp_bonus: 0,
                    as_hoolay_duel_atk_bonus: 0,
                    as_feixiao_cursed_turns: 0,
                    as_feixiao_wolf_bloodlust: 0,
                    enemy_state: match &unit.kit {
                        Kit::OfficialEnemy(kit) => kit.init_runtime_state(),
                        _ => enemy::EnemyRuntimeState::default(),
                    },
                })
                .collect(),
            outcome: Outcome::Ongoing,
            av_micros: 0,
            wave_index: 0,
            territory_owner: None,
            ordinary_actor: None,
            extra_turns: ExtraTurns::default(),
            normal_turns: 0,
            turn_sequence: 0,
            decision_index: 0,
            skill_points: plan.starting_skill_points,
            enemy_hp_lost: 0,
            rng: Rng::new(plan.seed),
            log: match mode {
                LogMode::Detailed => Some(Vec::new()),
                LogMode::Off => None,
            },
            dummy_damage: Vec::new(),
            crossed_half: Vec::new(),
            action: None,
            action_target: None,
            nested_skill: None,
            aha: None,
            standalone_punchline: 0,
            attack_spent_skill_points: false,
            attack_sp_spent: 0,
            attack_targets: Vec::new(),
            attack_implants: Vec::new(),
            attack_damage: None,
            tracks_attack_damage: plan.units[..plan.ally_count]
                .iter()
                .any(|unit| matches!(&unit.kit, Kit::Official(kit) if kit.mechanics.tracks_attack_damage())),
            tracks_ally_damage: plan.units[..plan.ally_count]
                .iter()
                .any(|unit| matches!(&unit.kit, Kit::Official(kit) if kit.mechanics.tracks_ally_damage())),
            tracks_active_abilities: plan.units[..plan.ally_count]
                .iter()
                .any(|unit| matches!(&unit.kit, Kit::Official(kit) if kit.mechanics.tracks_active_abilities())),
            tracks_action_end_reactions: plan.units[..plan.ally_count]
                .iter()
                .any(|unit| matches!(&unit.kit, Kit::Official(kit) if kit.mechanics.tracks_action_end_reactions())),
            tracks_skill_copies: plan.units[..plan.ally_count]
                .iter()
                .any(|unit| matches!(&unit.kit, Kit::Official(kit) if kit.mechanics.tracks_skill_copies())),
            super_break_targets: Vec::new(),
            tracks_super_break: plan.units[..plan.ally_count]
                .iter()
                .any(|unit| matches!(&unit.kit, Kit::Official(kit) if kit.mechanics.provides_super_break())),
            observes_weakness_implants: plan.units[..plan.ally_count]
                .iter()
                .any(|unit| matches!(&unit.kit, Kit::Official(kit) if kit.mechanics.observes_weakness_implants())),
            tracks_fixed_attack_toughness: plan.units[..plan.ally_count]
                .iter()
                .any(|unit| matches!(&unit.kit, Kit::Official(kit) if kit.mechanics.provides_fixed_attack_toughness())),
            attack_index: 0,
            enemy_turn: None,
            enemy_action: None,
            enemy_attacked_party_in_action: false,
            dot_timing: DotTiming::Other,
            pending_dot_batch: false,
            resolving_dot_echoes: false,
            pending_follow_ups: std::collections::VecDeque::new(),
            resolving_follow_up: false,
            observes_enemy_debuffs: plan.units.iter().any(|unit| {
                matches!(&unit.kit, Kit::Official(kit) if kit.mechanics.observes_enemy_debuffs())
            }),
            enemy_debuff_targets: None,
            enemy_bloodlust_stacks: 0,
            enemy_moon_rage_active: false,
            enemy_moon_rage_countdown: None,
            enemy_manta_countdown: None,
            enemy_zandar_countdown: None,
            enemy_sparkle_con_countdown: None,
            enemy_pom_pom_king_countdown: None,
            enemy_apoli_mitosis_countdown: None,
            enemy_apoli_instability_countdown: None,
            enemy_guiji_guest_countdown: None,
            enemy_guiji_showtime_countdown: None,
            enemy_as_kafka_reveal_countdown: None,
            manta_passive_up_threshold_reduction: 0,
            manta_passive_up_transfer_bp: 0,
            manta_passive_up_virus_turns: 0,
            manta_passive_up_virus_trigger_bp: 0,
            active_manta_virus_transfer: None,
            sunday_team_shield: 0,
            anti_creator_black_blood_sp_cap_reduction: 0,
            as_instigator_abundance_stacks: 0,
            as_instigator_destruction_stacks: 0,
        };
        battle.emit(EventKind::WaveStarted, None, None);
        battle.setup_aha();
        for actor in battle.allies() {
            if let Some(mechanics) = battle.mechanics(actor) {
                mechanics.on_battle_start(&mut battle, actor);
            }
        }
        battle.notify_wave_start();
        battle.refresh_bronya_weakness_lock();
        battle.advance_to_decision();
        battle
    }

    /// A valid prefix can stop at an ongoing decision. Only a completed run is terminal.
    pub fn replay(
        plan: &'a PreparedBattle,
        commands: &[Command],
        mode: LogMode,
    ) -> Result<Self, BattleError> {
        let mut battle = Self::start(plan, mode);
        for command in commands {
            battle.apply(command)?;
        }
        Ok(battle)
    }

    pub fn outcome(&self) -> Outcome {
        self.outcome
    }

    pub fn events(&self) -> &[Event] {
        self.log.as_deref().unwrap_or_default()
    }

    pub fn ordinary_actor(&self) -> Option<&str> {
        self.ordinary_actor
            .map(|unit| self.plan.units[unit].id.as_str())
    }

    /// Stable order: ordinary basic and skill, then ultimates in team order.
    pub fn legal_actions(&self) -> Vec<Command> {
        let mut actions = Vec::new();
        let Some(actor) = self.ordinary_actor else {
            return actions;
        };
        for action in [Action::Basic, Action::Skill, Action::EnhancedSkill] {
            self.list_actions(actor, action, &mut actions);
        }
        if self.assist_provider(actor).is_some() {
            actions.push(Command {
                decision_index: self.decision_index,
                actor_id: self.plan.units[actor].id.clone(),
                action: Action::AssistSkill,
                target_id: None,
            });
        }
        for actor in self.allies() {
            self.list_actions(actor, Action::Ultimate, &mut actions);
            self.list_actions(actor, Action::EnhancedUltimate, &mut actions);
        }
        actions
    }

    /// Validate the whole command before consuming resources, rolling randomness or advancing time.
    pub fn apply(&mut self, command: &Command) -> Result<(), BattleError> {
        self.resolve_command(command)?;
        self.advance_to_decision();
        Ok(())
    }

    #[expect(clippy::too_many_lines)]
    fn resolve_command(&mut self, command: &Command) -> Result<(), BattleError> {
        if self.outcome != Outcome::Ongoing {
            return Err(BattleError::BattleEnded);
        }
        if command.decision_index != self.decision_index {
            return Err(BattleError::StaleDecision);
        }
        let actor = self
            .allies()
            .find(|&unit| self.plan.units[unit].id == command.actor_id)
            .ok_or(BattleError::InvalidActor)?;
        if command.action == Action::AssistSkill {
            if command.target_id.is_some() {
                return Err(BattleError::InvalidTarget);
            }
            let (owner, rules, _) = self
                .assist_provider(actor)
                .ok_or(BattleError::IllegalTiming)?;
            let extra_turn = self.in_extra_turn(actor);
            self.decision_index += 1;
            if !extra_turn {
                self.reset_gauge(actor);
            }
            self.emit(EventKind::Action(Action::AssistSkill), Some(actor), None);
            rules.on_assist_skill(self, owner, actor);
            if extra_turn {
                self.finish_extra_turn();
            } else {
                self.finish_turn(actor);
                self.ordinary_actor = None;
            }
            self.notify_unit_action_finished(actor);
            self.resolve_aha_extra_turn();
            self.resolve_wave_or_end();
            return Ok(());
        }
        let CheckedAction {
            ability,
            skill_points,
            ultimate_cost_milli,
        } = self.check_action(actor, command.action)?;
        let mut target = match (ability.target, command.target_id.as_deref()) {
            (Target::Ally | Target::OtherAlly, Some(id)) => {
                let target = self.find_target(self.allies(), id)?;
                if matches!(ability.target, Target::OtherAlly) && target == Some(actor) {
                    return Err(BattleError::InvalidTarget);
                }
                target
            }
            (Target::Enemy, Some(id)) => {
                let target = self.find_target(self.enemies(), id)?;
                if target.is_some_and(|unit| {
                    self.units[unit].enemy_state.stealth
                        || self.units[unit].enemy_state.aventurine_gamble_active
                        || self.units[unit].enemy_state.anti_creator_skill07_charging
                        || self.units[unit].enemy_state.irontomb_linked_to_core
                }) {
                    return Err(BattleError::InvalidTarget);
                }
                target
            }
            (Target::SelfOnly | Target::AllAllies | Target::AllEnemies, None) => None,
            _ => return Err(BattleError::InvalidTarget),
        };

        let mechanics = self.mechanics(actor);
        if let Some(unit) = self.units[actor]
            .outrage_target
            .filter(|&unit| self.is_targetable(unit))
            .or_else(|| self.taunted_enemy_source(actor))
            .or_else(|| {
                matches!(ability.target, Target::Enemy)
                    .then(|| self.units[actor].deadlock_owner)
                    .flatten()
                    .filter(|&unit| self.is_targetable(unit))
            })
            .or_else(|| {
                mechanics
                    .as_ref()
                    .and_then(|rules| rules.forced_action_target(self, actor, command.action))
            })
            && target != Some(unit)
        {
            return Err(BattleError::InvalidTarget);
        }
        let attacking = ability.effects.iter().any(|effect| effect.deals_damage())
            || mechanics
                .as_ref()
                .is_some_and(|rules| rules.resolves_attack_without_effects(command.action));
        let keeps_turn = mechanics
            .as_ref()
            .is_some_and(|rules| rules.keeps_turn(command.action));
        let ends_turn = ultimate_cost_milli.is_none() && !keeps_turn;
        self.decision_index += 1;
        if ends_turn
            && mechanics
                .as_ref()
                .is_some_and(|rules| rules.ends_turn_without_ability(command.action))
        {
            self.emit(EventKind::Action(command.action), Some(actor), target);
            if command.action.is_ultimate() && self.units[actor].moon_mark_owner.take().is_some() {
                self.emit(
                    EventKind::StatusExpired(StatusKind::TargetLock),
                    Some(actor),
                    Some(actor),
                );
            }
            self.end_retained_turn(actor);
            self.resolve_aha_extra_turn();
            self.resolve_wave_or_end();
            return Ok(());
        }
        if keeps_turn
            && mechanics
                .as_ref()
                .is_some_and(|rules| rules.prepare_action(self, actor, command.action))
        {
            return Ok(());
        }
        self.action = Some(command.action);
        self.action_target = target;
        let parent_debuff_targets = self.begin_debuff_action();
        self.begin_attack();
        self.emit(EventKind::Action(command.action), Some(actor), target);
        if command.action.is_ultimate() && self.units[actor].moon_mark_owner.take().is_some() {
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(actor),
                Some(actor),
            );
        }
        match skill_points {
            SkillPoints::Generate => {
                self.restore_skill_points(actor, 1);
            }
            SkillPoints::Spend => self.spend_skill_points(actor, 1),
            SkillPoints::Unchanged => {}
        }
        let extra_turn = ends_turn && self.in_extra_turn(actor);
        if let Some(cost) = ultimate_cost_milli {
            self.set_energy(actor, actor, self.units[actor].energy_milli - cost);
            for owner in self.allies() {
                if self.is_targetable(owner)
                    && let Some(rules) = self.mechanics(owner)
                {
                    rules.on_ally_ultimate_started(self, owner, actor, cost);
                }
            }
        } else if ends_turn && !extra_turn {
            self.reset_gauge(actor);
        }
        self.notify_active_ability(actor);
        if self.is_party_unit(actor)
            && matches!(command.action, Action::Skill | Action::EnhancedSkill)
        {
            self.notify_enemies_ally_skill(actor);
        }
        if self.is_party_unit(actor) && command.action.is_ultimate() {
            self.trigger_zandar_antinomy_on_ultimate(actor);
        }
        if self.is_party_unit(actor) && self.units[actor].apoli_decay_stacks > 0 {
            self.units[actor].apoli_decay_stacks =
                self.units[actor].apoli_decay_stacks.saturating_sub(1);
        }
        if self.is_party_unit(actor)
            && self.units[actor].as_feixiao_cursed_turns > 0
            && matches!(
                command.action,
                Action::Basic | Action::Skill | Action::EnhancedSkill
            )
        {
            self.as_feixiao_on_cursed_ally_action(actor);
        }
        self.notify_ally_targets(actor, target, ability.target, command.action);
        if !keeps_turn || attacking {
            self.activate_attack_bonuses(actor, command.action);
        }
        if let Some(mechanics) = &mechanics {
            mechanics.before_action(self, actor, command.action, target);
        }
        let consumes_performance_points = attacking
            && matches!(
                command.action,
                Action::Basic
                    | Action::Skill
                    | Action::EnhancedSkill
                    | Action::Ultimate
                    | Action::EnhancedUltimate
            );
        if consumes_performance_points {
            self.units[actor].ipc_performance_points_gained_in_attack = 0;
        }
        if attacking && self.is_party_unit(actor) {
            self.begin_ally_corrosion_attack(actor);
        }
        self.prepare_skill_copy(actor, target, ability);
        target = self.action_target;
        self.notify_ally_action_started(actor, target, ability);
        self.resolve_ability(actor, target, ability);
        self.gain_energy(actor, actor, ability.energy_milli);
        if command.action == Action::Basic {
            self.trigger_elation_control_on_basic(actor);
        }
        if let Some(mechanics) = &mechanics {
            mechanics.after_action(self, actor, command.action, target);
        }
        if attacking {
            let source = mechanics.as_ref().map_or(actor, |rules| {
                rules.attack_source(self, actor, command.action, ability)
            });
            self.notify_attack(
                source,
                command.action,
                target.filter(|unit| self.enemies().contains(unit)),
            );
        }
        if attacking && self.is_party_unit(actor) {
            self.finish_ally_corrosion_attack(actor);
        }
        if consumes_performance_points {
            self.consume_ally_performance_points_after_attack(actor);
        }
        self.finish_debuff_action(actor, parent_debuff_targets);
        self.resolve_follow_ups();
        self.sync_zandar_memosprite_summons();
        self.notify_ally_action_finished(actor, command.action);
        if self.is_party_unit(actor) {
            self.trigger_enemy_action_edicts(actor, command.action);
            self.on_death_meme_ally_action(actor, command.action);
            self.on_nikador_ally_action(actor, command.action);
            self.trigger_pom_pom_king_labor_joy(actor, command.action, target);
            self.murata_painter_on_ally_action(actor, attacking);
            if attacking {
                self.evil_lotus_on_ally_attack(actor);
            }
        }
        self.units[actor].active_attack_bonus_bp = 0;
        self.units[actor].active_penetration_bp = 0;
        self.action = None;
        self.action_target = None;
        if extra_turn {
            self.finish_extra_turn();
        } else if ends_turn {
            self.finish_turn(actor);
            self.ordinary_actor = None;
        }
        if let Some(retained) = self.ordinary_actor
            && self
                .mechanics(retained)
                .is_some_and(|rules| rules.ends_retained_turn(self, retained))
        {
            self.end_retained_turn(retained);
        }
        self.notify_unit_action_finished(actor);
        self.resolve_aha_extra_turn();
        self.resolve_wave_or_end();
        Ok(())
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            outcome: self.outcome,
            av_micros: self.av_micros,
            wave_index: self.wave_index,
            decision_index: self.decision_index,
            ordinary_actor_id: self.ordinary_actor().map(str::to_owned),
            skill_points: self.skill_points,
            skill_point_cap: self.skill_point_cap(),
            random_draws: self.rng.draws,
            enemy_hp_lost: self.enemy_hp_lost,
            units: (0..self.enemies().end)
                .filter(|&unit| !(self.units[unit].departed && self.units[unit].hp == 0))
                .chain(
                    self.memosprites()
                        .filter(|&sprite| self.is_targetable(sprite)),
                )
                .map(|unit| {
                    let state = &self.units[unit];
                    UnitSnapshot {
                        unit_id: self.plan.units[unit].id.clone(),
                        is_ally: self.is_party_unit(unit),
                        hp: state.hp,
                        max_hp: self.effective_max_hp(unit),
                        energy_milli: state.energy_milli,
                        max_energy_milli: self.energy_capacity_milli(unit),
                        toughness: state.toughness,
                        max_toughness: self.plan.units[unit].kit.max_toughness(),
                        shield: self.shield_amount(unit),
                        vulnerability_bp: state
                            .debuffs
                            .iter()
                            .filter(|status| {
                                matches!(
                                    status.kind,
                                    DebuffKind::Vulnerability
                                        | DebuffKind::SeamStitch
                                        | DebuffKind::WoesWhisper
                                        | DebuffKind::AlienDream { .. }
                                )
                            })
                            .map(|status| status.bp)
                            .fold(
                                state
                                    .magnitude(StatusKind::Vulnerability)
                                    .saturating_add(state.enemy_state.incoming_vulnerability_bp),
                                u32::saturating_add,
                            ),
                        speed_micros: self.speed_micros(unit),
                        gauge_quanta: self.gauge_quanta(unit),
                        normal_turns: state.normal_turns,
                    }
                })
                .collect(),
        }
    }

    /// Shows the acting unit, an interrupted ordinary turn, then action-gauge order.
    pub fn action_order(&self) -> Vec<ActionOrderEntry> {
        if self.outcome != Outcome::Ongoing {
            return Vec::new();
        }
        let interrupted = self.interrupted_turn_actor();
        let current_scheduled = if self.extra_turn_active() {
            interrupted
        } else {
            self.ordinary_actor
        };
        let mut pending: Vec<_> = self
            .scheduled_turns()
            .filter(|(_, _, slot)| current_scheduled.map(TurnSlot::Unit).as_ref() != Some(slot))
            .collect();
        pending.sort_unstable();
        self.ordinary_actor
            .into_iter()
            .chain(interrupted)
            .map(|unit| (0, false, TurnSlot::Unit(unit)))
            .chain(pending)
            .filter_map(|(remaining_av_micros, _, slot)| {
                let unit_id = match slot {
                    TurnSlot::Unit(unit) => self.plan.units[unit].id.clone(),
                    TurnSlot::Aha => AHA_ACTION_ORDER_ID.to_owned(),
                    TurnSlot::Summon(owner) => {
                        let summon = self.units[owner].summon_turn?;
                        if let Some(sprite) = self.memosprite(owner) {
                            self.plan.units[sprite].id.clone()
                        } else {
                            format!("summon:{}:{}", self.plan.units[owner].id, summon.name)
                        }
                    }
                    TurnSlot::Countdown(owner) => {
                        let countdown = self.units[owner].countdown?;
                        format!("summon:{}:{}", self.plan.units[owner].id, countdown.name)
                    }
                    TurnSlot::EnemyCountdown => {
                        let countdown = self.enemy_moon_rage_countdown?;
                        format!("countdown:{}", countdown.name)
                    }
                    TurnSlot::EnemyMantaCountdown => {
                        let countdown = self.enemy_manta_countdown?;
                        format!("countdown:{}", countdown.name)
                    }
                    TurnSlot::EnemyZandarCountdown => {
                        let countdown = self.enemy_zandar_countdown?;
                        format!("countdown:{}", countdown.name)
                    }
                    TurnSlot::EnemySparkleConCountdown => {
                        let countdown = self.enemy_sparkle_con_countdown?;
                        format!("countdown:{}", countdown.name)
                    }
                    TurnSlot::EnemyPomPomKingCountdown => {
                        let countdown = self.enemy_pom_pom_king_countdown?;
                        format!("countdown:{}", countdown.name)
                    }
                    TurnSlot::EnemyApoliMitosisCountdown => {
                        let countdown = self.enemy_apoli_mitosis_countdown?;
                        format!("countdown:{}", countdown.name)
                    }
                    TurnSlot::EnemyApoliInstabilityCountdown => {
                        let countdown = self.enemy_apoli_instability_countdown?;
                        format!("countdown:{}", countdown.name)
                    }
                    TurnSlot::EnemyGuijiGuestCountdown => {
                        let countdown = self.enemy_guiji_guest_countdown?;
                        format!("countdown:{}", countdown.name)
                    }
                    TurnSlot::EnemyGuijiShowtimeCountdown => {
                        let countdown = self.enemy_guiji_showtime_countdown?;
                        format!("countdown:{}", countdown.name)
                    }
                    TurnSlot::EnemyAsKafkaRevealCountdown => {
                        let countdown = self.enemy_as_kafka_reveal_countdown?;
                        format!("countdown:{}", countdown.name)
                    }
                };
                Some(ActionOrderEntry {
                    unit_id,
                    remaining_av_micros,
                })
            })
            .collect()
    }

    fn check_action(&self, actor: usize, action: Action) -> Result<CheckedAction<'a>, BattleError> {
        if action == Action::ElationSkill {
            return Err(BattleError::IllegalTiming);
        }
        if self.units[actor].hp == 0 {
            return Err(BattleError::InvalidActor);
        }
        let suspended = self.turn_is_suspended(actor)
            && !(action.is_ultimate()
                && self
                    .mechanics(actor)
                    .is_some_and(|rules| rules.can_ult_while_suspended()));
        if suspended || !self.in_territory(actor) {
            return Err(BattleError::IllegalTiming);
        }
        let kit = &self.plan.units[actor].kit;
        let (ability, skill_points) = match kit {
            Kit::Ally(kit) => (
                kit.ability(action).ok_or(BattleError::IllegalTiming)?,
                match action {
                    Action::Basic => SkillPoints::Generate,
                    Action::Skill | Action::EnhancedSkill => SkillPoints::Spend,
                    Action::Ultimate
                    | Action::EnhancedUltimate
                    | Action::AssistSkill
                    | Action::ElationSkill => SkillPoints::Unchanged,
                },
            ),
            Kit::Official(kit) => kit
                .mechanics
                .ability_override(self, actor, action)
                .map(official::OfficialAbility::resolve)
                .or_else(|| kit.ability(action))
                .ok_or(BattleError::IllegalTiming)?,
            Kit::Enemy(_) | Kit::OfficialEnemy(_) | Kit::Dummy { .. } | Kit::Memosprite { .. } => {
                return Err(BattleError::InvalidActor);
            }
        };
        if (self.taunted_enemy_source(actor).is_some() || self.has_outrage(actor))
            && action != Action::Basic
        {
            return Err(BattleError::IllegalTiming);
        }
        let ultimate_cost_milli = if action.is_ultimate() {
            if self.is_ultimate_disabled_by_debuff(actor) {
                return Err(BattleError::IllegalTiming);
            }
            if self
                .mechanics(actor)
                .is_some_and(|rules| !rules.can_use_ultimate(self, actor))
            {
                return Err(BattleError::IllegalTiming);
            }
            match self
                .mechanics(actor)
                .and_then(|mechanics| mechanics.alternate_ultimate_resource_ready(self, actor))
            {
                Some(false) => return Err(BattleError::InsufficientUltimateResource),
                Some(true) => Some(0),
                None => {
                    let energy_range = self
                        .mechanics(actor)
                        .and_then(|mechanics| mechanics.ultimate_energy_range(action))
                        .unwrap_or_else(|| kit.max_energy_milli()..=kit.max_energy_milli());
                    let current_energy = self.units[actor].energy_milli;
                    let cost = *energy_range.start();
                    if current_energy < cost {
                        return Err(BattleError::InsufficientEnergy);
                    }
                    if current_energy > *energy_range.end() {
                        return Err(BattleError::IllegalTiming);
                    }
                    Some(cost)
                }
            }
        } else {
            if self.ordinary_actor != Some(actor)
                || self.mechanics(actor).is_some_and(|rules| match action {
                    Action::Basic => !rules.can_use_basic(self, actor),
                    Action::Skill | Action::EnhancedSkill => {
                        !rules.can_use_skill_action(self, actor, action)
                    }
                    Action::Ultimate
                    | Action::EnhancedUltimate
                    | Action::AssistSkill
                    | Action::ElationSkill => false,
                })
            {
                return Err(BattleError::IllegalTiming);
            }
            let shared_cost = self.mechanics(actor).map_or(0, |rules| {
                rules.shared_skill_point_cost(self, actor, action)
            });
            let cost = shared_cost.saturating_add(u8::from(skill_points == SkillPoints::Spend));
            if self.skill_points < cost {
                return Err(BattleError::InsufficientSkillPoints);
            }
            None
        };
        Ok(CheckedAction {
            ability,
            skill_points,
            ultimate_cost_milli,
        })
    }

    fn list_actions(&self, actor: usize, action: Action, actions: &mut Vec<Command>) {
        let Ok(CheckedAction { ability, .. }) = self.check_action(actor, action) else {
            return;
        };
        let forced_target = self.units[actor]
            .outrage_target
            .filter(|&unit| self.is_targetable(unit))
            .or_else(|| self.taunted_enemy_source(actor))
            .or_else(|| {
                matches!(ability.target, Target::Enemy)
                    .then(|| self.units[actor].deadlock_owner)
                    .flatten()
                    .filter(|&unit| self.is_targetable(unit))
            })
            .or_else(|| {
                self.mechanics(actor)
                    .and_then(|rules| rules.forced_action_target(self, actor, action))
            });
        let mut add = |target: Option<usize>| {
            actions.push(Command {
                decision_index: self.decision_index,
                actor_id: self.plan.units[actor].id.clone(),
                action,
                target_id: target.map(|unit| self.plan.units[unit].id.clone()),
            })
        };
        match ability.target {
            Target::SelfOnly | Target::AllAllies | Target::AllEnemies => add(None),
            Target::Ally | Target::OtherAlly | Target::Enemy => {
                let range = match ability.target {
                    Target::Ally | Target::OtherAlly => self.allies(),
                    _ => self.enemies(),
                };
                for unit in range.filter(|&unit| {
                    self.is_targetable(unit)
                        && (!matches!(ability.target, Target::Enemy)
                            || (!self.units[unit].enemy_state.stealth
                                && !self.units[unit].enemy_state.aventurine_gamble_active
                                && !self.units[unit].enemy_state.anti_creator_skill07_charging
                                && !self.units[unit].enemy_state.irontomb_linked_to_core))
                        && forced_target.is_none_or(|forced| forced == unit)
                        && (!matches!(ability.target, Target::OtherAlly) || unit != actor)
                }) {
                    add(Some(unit));
                }
            }
        }
    }

    fn assist_provider(&self, actor: usize) -> Option<(usize, Arc<dyn Mechanics>, u8)> {
        if self.ordinary_actor != Some(actor)
            || !self.available_for_ordinary_turn(actor)
            || self.is_crowd_controlled(actor)
            || self.taunted_enemy_source(actor).is_some()
        {
            return None;
        }
        self.allies()
            .filter(|&owner| self.is_targetable(owner) && self.in_territory(owner))
            .find_map(|owner| {
                let rules = self.mechanics(owner)?;
                let priority = rules.assist_skill_priority(self, owner, actor)?;
                Some((owner, rules, priority))
            })
    }

    fn find_target(&self, mut units: Range<usize>, id: &str) -> Result<Option<usize>, BattleError> {
        units
            .find(|&unit| self.is_targetable(unit) && self.plan.units[unit].id == id)
            .map(Some)
            .ok_or(BattleError::InvalidTarget)
    }

    fn allies(&self) -> Range<usize> {
        0..self.plan.ally_count
    }

    fn memosprites(&self) -> Range<usize> {
        self.plan
            .wave_ends
            .last()
            .copied()
            .unwrap_or(self.plan.ally_count)..self.units.len()
    }

    fn party_units(&self) -> impl Iterator<Item = usize> + use<> {
        self.allies().chain(self.memosprites())
    }

    fn is_party_unit(&self, unit: usize) -> bool {
        self.allies().contains(&unit) || self.memosprites().contains(&unit)
    }

    fn memosprite_owner(&self, unit: usize) -> Option<usize> {
        match self.plan.units[unit].kit {
            Kit::Memosprite { owner } => Some(owner),
            _ => None,
        }
    }

    fn memosprite(&self, owner: usize) -> Option<usize> {
        self.memosprites()
            .find(|&sprite| self.memosprite_owner(sprite) == Some(owner))
    }

    fn active_memosprite(&self, owner: usize) -> Option<usize> {
        self.memosprite(owner)
            .filter(|&sprite| self.is_targetable(sprite))
    }

    fn has_fixed_zero_speed(&self, unit: usize) -> bool {
        self.memosprite_owner(unit)
            .and_then(|owner| self.mechanics(owner))
            .is_some_and(|rules| rules.memosprite_has_fixed_zero_speed())
    }

    fn immune_to_debuffs(&self, unit: usize) -> bool {
        self.memosprite_owner(unit)
            .and_then(|owner| self.mechanics(owner))
            .is_some_and(|rules| rules.memosprite_immune_to_debuffs())
    }

    fn max_hp_damage_source(&self, actor: usize) -> usize {
        self.memosprite_owner(actor)
            .filter(|&owner| {
                self.mechanics(owner)
                    .is_some_and(|rules| rules.memosprite_uses_owner_max_hp())
            })
            .unwrap_or(actor)
    }

    fn remove_memosprite_of(&mut self, owner: usize) {
        if let Some(sprite) = self.active_memosprite(owner) {
            self.despawn_memosprite(owner, sprite);
        }
    }

    fn despawn_memosprite(&mut self, owner: usize, sprite: usize) {
        self.units[sprite].hp = 0;
        self.clear_defeated_effects(sprite);
        self.emit(EventKind::UnitDefeated, Some(owner), Some(sprite));
        self.notify_memosprite_departed(sprite);
    }

    fn notify_memosprite_departed(&mut self, sprite: usize) {
        if let Some(owner) = self.memosprite_owner(sprite) {
            self.units[owner].summon_turn = None;
            if let Some(rules) = self.mechanics(owner) {
                rules.on_memosprite_departed(self, owner, sprite);
            }
        }
        self.notify_zandar_phase2_defeat(1);
    }

    fn notify_memosprite_turn_finished(&mut self, sprite: usize) {
        for owner in self.allies() {
            if self.is_targetable(owner)
                && let Some(rules) = self.mechanics(owner)
            {
                rules.on_memosprite_turn_finished(self, owner, sprite);
            }
        }
    }

    fn is_targetable(&self, unit: usize) -> bool {
        let state = &self.units[unit];
        state.hp > 0 && !state.departed && self.in_territory(unit)
    }

    fn in_territory(&self, unit: usize) -> bool {
        self.territory_owner.is_none_or(|owner| {
            unit == owner || self.memosprite_owner(unit) == Some(owner) || !self.is_party_unit(unit)
        })
    }

    fn available_for_ordinary_turn(&self, unit: usize) -> bool {
        self.is_targetable(unit) && !self.turn_is_suspended(unit)
    }

    fn turn_is_suspended(&self, unit: usize) -> bool {
        self.units[unit].enemy_state.action_suspended
            || matches!(&self.plan.units[unit].kit, Kit::Official(kit)
                if kit.mechanics.suspends_turn(self, unit))
    }

    fn mechanics(&self, unit: usize) -> Option<Arc<dyn Mechanics>> {
        match &self.plan.units[unit].kit {
            Kit::Official(kit) => Some(Arc::clone(&kit.mechanics)),
            _ => None,
        }
    }

    fn hp(&self, unit: usize) -> (u32, u32) {
        (self.units[unit].hp, self.effective_max_hp(unit))
    }

    fn defense(&self, unit: usize) -> u32 {
        self.effective_defense(unit)
    }

    fn has_weakness(&self, unit: usize, element: crate::fixture::Element) -> bool {
        (self.territory_owner.is_some()
            && self.enemies().contains(&unit)
            && element == crate::fixture::Element::Physical)
            || (self.plan.units[unit].kit.matches_weakness(element)
                && !self.units[unit]
                    .enemy_state
                    .as_cocolia_suppressed_weaknesses[element.index()])
            || self.units[unit].enemy_state.vanity_crown.is_some_and(|_| {
                matches!(
                    element,
                    crate::fixture::Element::Physical | crate::fixture::Element::Fire
                )
            })
            || self.units[unit].enemy_state.dynamic_weaknesses[element.index()]
            || self.units[unit]
                .debuffs
                .iter()
                .any(|status| status.kind.grants_weakness(element))
    }

    pub(super) fn count_active_weaknesses(&self, unit: usize) -> u32 {
        crate::fixture::Element::ALL
            .iter()
            .filter(|&&element| self.has_weakness(unit, element))
            .count() as u32
    }

    fn is_elite(&self, unit: usize) -> bool {
        self.plan.units[unit].kit.max_toughness() >= 120
    }

    fn in_follow_up(&self) -> bool {
        self.resolving_follow_up
    }

    fn is_frozen(&self, unit: usize) -> bool {
        self.units[unit].frozen.is_some()
    }

    fn notify_ally_targets(
        &mut self,
        source: usize,
        target: Option<usize>,
        targeting: Target,
        action: Action,
    ) {
        let targets = match (targeting, target) {
            (Target::SelfOnly, None) => source..source + 1,
            (Target::Ally | Target::OtherAlly, Some(unit)) => unit..unit + 1,
            (Target::AllAllies, None) => self.allies(),
            _ => return,
        };
        for owner in targets {
            if self.is_targetable(owner)
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.on_ally_targeted(self, owner, source, action);
            }
        }
    }

    fn activate_attack_bonuses(&mut self, actor: usize, action: Action) {
        let state = &mut self.units[actor];
        state.active_attack_bonus_bp = std::mem::take(&mut state.next_attack_bonus_bp);
        if let Some((bp, cooldown)) = state.pending_penetration.take() {
            state.active_penetration_bp = bp;
            let after_this_turn = u32::from(!action.is_ultimate());
            state.penetration_ready_after_turn = state.finished_turns + after_this_turn + cooldown;
        }
    }

    fn arm_next_attack_bonus(&mut self, actor: usize, bp: u32) {
        self.units[actor].next_attack_bonus_bp = bp;
    }

    fn arm_resistance_penetration(&mut self, actor: usize, bp: u32, cooldown_turns: u32) {
        let state = &mut self.units[actor];
        if state.finished_turns >= state.penetration_ready_after_turn {
            state.pending_penetration = Some((bp, cooldown_turns));
        }
    }

    fn current_action(&self) -> Option<Action> {
        self.action
    }

    fn current_target(&self) -> Option<usize> {
        self.action_target
    }

    fn attack_targets(&self) -> &[usize] {
        &self.attack_targets
    }

    fn begin_attack(&mut self) {
        self.attack_spent_skill_points = false;
        self.attack_sp_spent = 0;
        self.attack_targets.clear();
        self.attack_implants.clear();
        self.attack_damage = self.tracks_attack_damage.then_some(0);
        self.super_break_targets.clear();
        self.attack_index += 1;
        for enemy in self.enemies() {
            self.units[enemy].enemy_state.vanity_attack_damage = 0;
            if matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, enemy::EnemyPassiveKind::DeathrattleLuckyDraw { .. })
            ) {
                self.units[enemy].enemy_state.aux_counter = 0;
            }
        }
    }

    fn take_once_per_battle(&mut self, actor: usize) -> bool {
        !std::mem::replace(&mut self.units[actor].survival_triggered, true)
    }

    fn enemies(&self) -> Range<usize> {
        let start = if self.wave_index == 0 {
            self.plan.ally_count
        } else {
            self.plan.wave_ends[self.wave_index - 1]
        };
        start..self.plan.wave_ends[self.wave_index]
    }

    fn speed_micros(&self, unit: usize) -> u64 {
        if self.has_fixed_zero_speed(unit) {
            return 0;
        }
        let stats = self.plan.units[unit].stats;
        let bonus_bp = u64::from(self.units[unit].magnitude(StatusKind::SpeedUp));
        let bonus_bp = bonus_bp
            + u64::from(
                self.mechanics(unit)
                    .map_or(0, |mechanics| mechanics.speed_bonus_bp(self, unit)),
            );
        let slow_bp: u64 = self.units[unit]
            .debuffs
            .iter()
            .filter(|status| status.kind.is_speed_down())
            .map(|status| u64::from(status.bp))
            .sum();
        let (flat_buff, ratio_buff) = self.support_speed(unit);
        let initial_speed = self
            .memosprite_owner(unit)
            .and_then(|owner| self.units[owner].summon_turn)
            .map_or(stats.base_speed_micros + stats.flat_speed_micros, |timer| {
                timer.speed_micros
            });
        let speed = initial_speed
            + stats.base_speed_micros
                * (bonus_bp
                    + ratio_buff
                    + u64::from(self.units[unit].enemy_state.total_speed_ratio_bonus_bp()))
                / 10_000
            + flat_buff
            + self.units[unit].enemy_state.speed_bonus_micros;
        speed
            .saturating_sub(stats.base_speed_micros * slow_bp / 10_000)
            .max(1_000_000)
    }

    fn turn_candidates(&self) -> impl Iterator<Item = usize> {
        self.allies()
            .chain(self.enemies())
            .filter(|&unit| self.available_for_ordinary_turn(unit))
    }

    fn gauge_quanta(&self, actor: usize) -> u64 {
        if self.territory_owner == Some(actor)
            && let Some(countdown) = self.units[actor].countdown
        {
            return countdown.gauge_quanta;
        }
        self.memosprite_owner(actor)
            .and_then(|owner| self.units[owner].summon_turn)
            .map_or(self.units[actor].gauge_quanta, |summon| summon.gauge_quanta)
    }

    fn has_advanceable_summon(&self, owner: usize, holder: usize) -> bool {
        self.units[owner]
            .summon_turn
            .is_some_and(|summon| summon.can_advance)
            && self.is_targetable(owner)
            && self
                .mechanics(owner)
                .map_or(owner, |rules| rules.summon_holder(self, owner))
                == holder
    }

    fn summon_speed_micros(&self, owner: usize, summon: SummonTurn) -> u64 {
        self.memosprite(owner)
            .map_or(summon.speed_micros, |sprite| self.speed_micros(sprite))
    }

    #[expect(clippy::too_many_lines)]
    fn scheduled_turns(&self) -> impl Iterator<Item = (u64, bool, TurnSlot)> {
        let units = self
            .turn_candidates()
            .filter(|&unit| {
                self.territory_owner != Some(unit)
                    && self.units[unit].anti_creator_time_lock_value == 0
            })
            .map(|unit| {
                let state = &self.units[unit];
                (
                    state.gauge_quanta.div_ceil(self.speed_micros(unit)),
                    !state.advanced_to_front,
                    TurnSlot::Unit(unit),
                )
            });
        let summons = self.allies().filter_map(|owner| {
            let state = &self.units[owner];
            let summon = state
                .summon_turn
                .filter(|_| state.hp > 0 && self.in_territory(owner))?;
            Some((
                summon
                    .gauge_quanta
                    .div_ceil(self.summon_speed_micros(owner, summon)),
                !summon.advanced_to_front,
                TurnSlot::Summon(owner),
            ))
        });
        let countdowns = self.allies().filter_map(|owner| {
            let countdown = self.units[owner]
                .countdown
                .filter(|_| self.in_territory(owner))?;
            Some((
                countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                !countdown.advanced_to_front,
                TurnSlot::Countdown(owner),
            ))
        });
        let enemy_countdown = self.enemy_moon_rage_countdown.map(|countdown| {
            (
                countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                !countdown.advanced_to_front,
                TurnSlot::EnemyCountdown,
            )
        });
        let enemy_manta_countdown = self.enemy_manta_countdown.map(|countdown| {
            (
                countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                !countdown.advanced_to_front,
                TurnSlot::EnemyMantaCountdown,
            )
        });
        let enemy_zandar_countdown = self.enemy_zandar_countdown.map(|countdown| {
            (
                countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                !countdown.advanced_to_front,
                TurnSlot::EnemyZandarCountdown,
            )
        });
        let enemy_sparkle_con_countdown = self.enemy_sparkle_con_countdown.map(|countdown| {
            (
                countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                !countdown.advanced_to_front,
                TurnSlot::EnemySparkleConCountdown,
            )
        });
        let enemy_pom_pom_king_countdown = self.enemy_pom_pom_king_countdown.map(|countdown| {
            (
                countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                !countdown.advanced_to_front,
                TurnSlot::EnemyPomPomKingCountdown,
            )
        });
        let enemy_apoli_mitosis_countdown = self.enemy_apoli_mitosis_countdown.map(|countdown| {
            (
                countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                !countdown.advanced_to_front,
                TurnSlot::EnemyApoliMitosisCountdown,
            )
        });
        let enemy_apoli_instability_countdown =
            self.enemy_apoli_instability_countdown.map(|countdown| {
                (
                    countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                    !countdown.advanced_to_front,
                    TurnSlot::EnemyApoliInstabilityCountdown,
                )
            });
        let enemy_guiji_guest_countdown = self.enemy_guiji_guest_countdown.map(|countdown| {
            (
                countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                !countdown.advanced_to_front,
                TurnSlot::EnemyGuijiGuestCountdown,
            )
        });
        let enemy_guiji_showtime_countdown = self.enemy_guiji_showtime_countdown.map(|countdown| {
            (
                countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                !countdown.advanced_to_front,
                TurnSlot::EnemyGuijiShowtimeCountdown,
            )
        });
        let enemy_as_kafka_reveal_countdown =
            self.enemy_as_kafka_reveal_countdown.map(|countdown| {
                (
                    countdown.gauge_quanta.div_ceil(countdown.speed_micros),
                    !countdown.advanced_to_front,
                    TurnSlot::EnemyAsKafkaRevealCountdown,
                )
            });
        let aha = self
            .aha
            .as_ref()
            .zip(self.aha_speed_micros())
            .map(|(aha, speed)| (aha.gauge_quanta.div_ceil(speed), true, TurnSlot::Aha));
        units
            .chain(summons)
            .chain(countdowns)
            .chain(enemy_countdown)
            .chain(enemy_manta_countdown)
            .chain(enemy_zandar_countdown)
            .chain(enemy_sparkle_con_countdown)
            .chain(enemy_pom_pom_king_countdown)
            .chain(enemy_apoli_mitosis_countdown)
            .chain(enemy_apoli_instability_countdown)
            .chain(enemy_guiji_guest_countdown)
            .chain(enemy_guiji_showtime_countdown)
            .chain(enemy_as_kafka_reveal_countdown)
            .chain(aha)
    }

    #[expect(clippy::too_many_lines)]
    fn advance_to_decision(&mut self) {
        while self.outcome == Outcome::Ongoing {
            self.start_extra_turn();
            if let Some(actor) = self.ordinary_actor {
                let Some(automatic_action) = self
                    .mechanics(actor)
                    .and_then(|rules| rules.prepare_automatic_action(self, actor))
                else {
                    return;
                };
                let actions = self.legal_actions();
                // Keep an ultimate window open if there is a choice to make.
                let [command] = actions.as_slice() else {
                    return;
                };
                if command.action != automatic_action || self.resolve_command(command).is_err() {
                    return;
                }
                continue;
            }
            if self.normal_turns == TURN_LIMIT {
                self.end(Outcome::TurnLimit);
                return;
            }
            let Some((delta, _, slot)) = self.scheduled_turns().min() else {
                self.end(Outcome::Defeat);
                return;
            };

            self.av_micros += delta;
            if let Some(speed) = self.aha_speed_micros()
                && let Some(aha) = &mut self.aha
            {
                aha.gauge_quanta = aha.gauge_quanta.saturating_sub(delta * speed);
            }
            if let Some(countdown) = &mut self.enemy_moon_rage_countdown {
                countdown.gauge_quanta = countdown
                    .gauge_quanta
                    .saturating_sub(delta * countdown.speed_micros);
            }
            if let Some(countdown) = &mut self.enemy_manta_countdown {
                countdown.gauge_quanta = countdown
                    .gauge_quanta
                    .saturating_sub(delta * countdown.speed_micros);
            }
            if let Some(countdown) = &mut self.enemy_zandar_countdown {
                countdown.gauge_quanta = countdown
                    .gauge_quanta
                    .saturating_sub(delta * countdown.speed_micros);
            }
            if let Some(countdown) = &mut self.enemy_sparkle_con_countdown {
                countdown.gauge_quanta = countdown
                    .gauge_quanta
                    .saturating_sub(delta * countdown.speed_micros);
            }
            if let Some(countdown) = &mut self.enemy_pom_pom_king_countdown {
                countdown.gauge_quanta = countdown
                    .gauge_quanta
                    .saturating_sub(delta * countdown.speed_micros);
            }
            if let Some(countdown) = &mut self.enemy_apoli_mitosis_countdown {
                countdown.gauge_quanta = countdown
                    .gauge_quanta
                    .saturating_sub(delta * countdown.speed_micros);
            }
            if let Some(countdown) = &mut self.enemy_apoli_instability_countdown {
                countdown.gauge_quanta = countdown
                    .gauge_quanta
                    .saturating_sub(delta * countdown.speed_micros);
            }
            if let Some(countdown) = &mut self.enemy_guiji_guest_countdown {
                countdown.gauge_quanta = countdown
                    .gauge_quanta
                    .saturating_sub(delta * countdown.speed_micros);
            }
            if let Some(countdown) = &mut self.enemy_guiji_showtime_countdown {
                countdown.gauge_quanta = countdown
                    .gauge_quanta
                    .saturating_sub(delta * countdown.speed_micros);
            }
            if let Some(countdown) = &mut self.enemy_as_kafka_reveal_countdown {
                countdown.gauge_quanta = countdown
                    .gauge_quanta
                    .saturating_sub(delta * countdown.speed_micros);
            }
            for unit in self.allies().chain(self.enemies()) {
                if self.available_for_ordinary_turn(unit)
                    && self.territory_owner != Some(unit)
                    && self.units[unit].anti_creator_time_lock_value == 0
                {
                    let consumed = delta * self.speed_micros(unit);
                    self.units[unit].gauge_quanta =
                        self.units[unit].gauge_quanta.saturating_sub(consumed);
                }
            }
            self.normal_turns += 1;
            self.turn_sequence += 1;
            for enemy in self.enemies() {
                self.units[enemy]
                    .enemy_state
                    .serpent_retaliated_this_turn
                    .clear();
            }
            for owner in self.allies() {
                if !self.in_territory(owner) {
                    continue;
                }
                let state = &self.units[owner];
                if state.hp > 0
                    && let Some(summon) = state.summon_turn
                {
                    let consumed = delta * self.summon_speed_micros(owner, summon);
                    if let Some(timer) = &mut self.units[owner].summon_turn {
                        timer.gauge_quanta = timer.gauge_quanta.saturating_sub(consumed);
                    }
                }
                if let Some(countdown) = &mut self.units[owner].countdown {
                    countdown.gauge_quanta = countdown
                        .gauge_quanta
                        .saturating_sub(delta * countdown.speed_micros);
                }
            }
            let actor = match slot {
                TurnSlot::Unit(actor) => actor,
                TurnSlot::Countdown(owner) => {
                    self.units[owner].countdown = None;
                    if let Some(mechanics) = self.mechanics(owner) {
                        mechanics.on_countdown_turn(self, owner);
                    }
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::EnemyCountdown => {
                    self.end_enemy_moon_rage();
                    self.resolve_moon_rage_countdown_end();
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::EnemyMantaCountdown => {
                    self.end_manta_passive_up_countdown();
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::EnemyZandarCountdown => {
                    self.resolve_zandar_event_turn();
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::EnemySparkleConCountdown => {
                    self.resolve_sparkle_con_countdown_turn();
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::EnemyPomPomKingCountdown => {
                    self.resolve_pom_pom_king_order_turn();
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::EnemyApoliMitosisCountdown => {
                    self.resolve_apoli_mitosis_turn();
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::EnemyApoliInstabilityCountdown => {
                    self.resolve_apoli_instability_turn();
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::EnemyGuijiGuestCountdown => {
                    self.resolve_guiji_guest_turn();
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::EnemyGuijiShowtimeCountdown => {
                    self.resolve_guiji_showtime_turn();
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::EnemyAsKafkaRevealCountdown => {
                    self.as_kafka_resolve_reveal_turn();
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::Aha => {
                    self.resolve_natural_aha_turn();
                    self.resolve_wave_or_end();
                    continue;
                }
                TurnSlot::Summon(owner) => {
                    if let Some(summon) = &mut self.units[owner].summon_turn {
                        summon.gauge_quanta = GAUGE_FULL;
                        summon.advanced_to_front = false;
                    }
                    let parent_debuff_targets = self.begin_debuff_action();
                    let mut action_actor = None;
                    if let Some(sprite) = self.memosprite(owner) {
                        self.units[sprite].normal_turns += 1;
                        self.emit(EventKind::TurnStarted, Some(sprite), None);
                        if !self.thaw(sprite) {
                            self.notify_active_ability(sprite);
                            if let Some(mechanics) = self.mechanics(owner) {
                                mechanics.on_summon_turn(self, owner);
                                action_actor = Some(sprite);
                            }
                            self.notify_memosprite_turn_finished(sprite);
                        }
                        self.finish_turn(sprite);
                    } else if let Some(mechanics) = self.mechanics(owner) {
                        mechanics.on_summon_turn(self, owner);
                        action_actor = Some(owner);
                    }
                    self.finish_debuff_action(owner, parent_debuff_targets);
                    if let Some(actor) = action_actor {
                        self.notify_unit_action_finished(actor);
                    }
                    self.resolve_wave_or_end();
                    continue;
                }
            };
            self.units[actor].normal_turns += 1;
            self.units[actor].advanced_to_front = false;
            self.emit(EventKind::TurnStarted, Some(actor), None);
            self.aquila_on_any_turn_started(actor);

            let kit = &self.plan.units[actor].kit;
            match kit {
                Kit::Ally(_) | Kit::Official(_) => {
                    self.tick_heals_over_time(actor);
                    self.dot_timing = DotTiming::TurnStart(actor);
                    self.tick_skill_dots(actor);
                    self.tick_pollux_thirst_blood(actor);
                    self.murata_painter_on_ally_turn_start(actor);
                    self.finish_dot_batch(DotTiming::TurnStart(actor));
                    self.dot_timing = DotTiming::Other;
                    self.check_enemy_dot_charge_monitors();
                    self.tick_entanglement(actor);
                    if self.units[actor].hp == 0 {
                        self.resolve_wave_or_end();
                        continue;
                    }
                    self.evil_lotus_on_ally_turn_start(actor);
                    self.notify_ally_turn_opening(actor, false);
                    if self.thaw(actor)
                        || self.consume_strong_reverberation(actor)
                        || self.consume_beast_paralyze(actor)
                        || self.process_ally_fear_turn_start(actor)
                        || self.process_ally_alien_dream_turn_start(actor)
                        || self.process_ally_dominated_turn_start(actor)
                    {
                        self.finish_turn(actor);
                        self.resolve_wave_or_end();
                        continue;
                    }
                    for owner in self.allies() {
                        if let Some(mechanics) = self.mechanics(owner) {
                            mechanics.on_turn_start(self, owner, actor);
                        }
                    }
                    self.units[actor].outrage_target = if self.has_outrage(actor) {
                        let living_enemies: Vec<_> = self
                            .enemies()
                            .filter(|&unit| self.is_targetable(unit))
                            .collect();
                        if living_enemies.is_empty() {
                            None
                        } else {
                            let idx = self.rng.below(living_enemies.len() as u64) as usize;
                            Some(living_enemies[idx])
                        }
                    } else {
                        None
                    };
                    self.ordinary_actor = Some(actor);
                }
                Kit::Memosprite { .. } => unreachable!("memosprites use their owner's summon slot"),
                Kit::Enemy(_) | Kit::OfficialEnemy(_) | Kit::Dummy { .. } => {
                    self.enemy_turn = Some(actor);
                    self.resolve_enemy_turn(actor);
                    self.enemy_turn = None;
                    self.resolve_wave_or_end();
                }
            }
        }
    }

    fn resolve_enemy_turn(&mut self, actor: usize) -> bool {
        let sublimation_blocks_action = self.expire_sublimation(actor);
        self.on_official_enemy_turn_start(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.on_enemy_turn_opening(self, owner, actor);
            }
        }
        self.dot_timing = DotTiming::TurnStart(actor);
        self.tick_shocks(actor);
        self.tick_skill_dots(actor);
        self.tick_break_dots(actor);
        self.trigger_special_dots(actor, SpecialDotTrigger::TurnStart);
        self.finish_dot_batch(DotTiming::TurnStart(actor));
        self.dot_timing = DotTiming::Other;
        self.tick_entanglement(actor);
        if self.units[actor].hp == 0 {
            return false;
        }
        let mut completed_action = false;
        let mut acted = false;
        if !self.thaw(actor) {
            let kit = &self.plan.units[actor].kit;
            if self.units[actor].toughness == 0 {
                let extends_break = self.allies().any(|owner| {
                    self.mechanics(owner)
                        .is_some_and(|rules| rules.prevent_toughness_recovery(self, owner, actor))
                });
                if extends_break {
                    if self.units[actor].hp > 0 {
                        self.finish_turn(actor);
                    }
                    return false;
                }
                let recover_toughness = if self.units[actor].enemy_state.layer_max_toughness > 0 {
                    self.units[actor].enemy_state.layer_max_toughness
                } else {
                    kit.max_toughness()
                };
                self.set_toughness(actor, actor, recover_toughness);
                self.on_enemy_toughness_recovered(actor);
                self.on_enemy_break_recovered(actor);
            }
            self.reset_gauge(actor);
            let strong_reverb_blocks_action = self.consume_strong_reverberation(actor);
            if sublimation_blocks_action || strong_reverb_blocks_action {
                self.expire_official_enemy_buffs(actor);
                self.finish_turn(actor);
                return false;
            }
            completed_action = true;
            let parent_debuff_targets = self.begin_debuff_action();
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.on_enemy_turn_start(self, owner, actor);
                }
            }
            match kit {
                Kit::Enemy(enemy) => {
                    self.resolve_enemy(actor, enemy);
                    acted = true;
                }
                Kit::OfficialEnemy(enemy) => {
                    let enemy = Arc::clone(enemy);
                    self.on_official_enemy_allow_action(actor, &enemy);
                    let mut remaining = if self.units[actor].enemy_state.extra_action_enabled {
                        enemy.actions_per_turn.max(1)
                    } else {
                        1
                    };
                    while remaining > 0
                        && self.units[actor].hp > 0
                        && self.units[actor].toughness > 0
                        && !self.is_crowd_controlled(actor)
                        && self.allies().any(|ally| self.units[ally].hp > 0)
                    {
                        remaining -= 1;
                        match self.resolve_official_enemy(actor, &enemy, remaining > 0) {
                            enemy::EnemyTurnFlow::Continue => {}
                            enemy::EnemyTurnFlow::GrantExtra(extra) => {
                                remaining = remaining.saturating_add(extra);
                            }
                            enemy::EnemyTurnFlow::EndTurn => {
                                remaining = 0;
                            }
                        }
                        acted = true;
                    }
                    self.expire_official_enemy_buffs(actor);
                }
                _ => {}
            }
            self.finish_debuff_action(actor, parent_debuff_targets);
        }
        self.finish_turn(actor);
        self.on_official_enemy_turn_end(actor);
        if acted {
            self.notify_unit_action_finished(actor);
        }
        completed_action
    }

    fn immediately_act_enemies(&mut self, territory_owner: usize) -> u8 {
        let mut turns = self.scheduled_turns()
            .filter(|&(_, _, slot)| matches!(slot, TurnSlot::Unit(unit) if self.enemies().contains(&unit)))
            .collect::<Vec<_>>();
        turns.sort_unstable();
        let mut resolved = 0;
        for (_, _, slot) in turns {
            let TurnSlot::Unit(enemy) = slot else {
                continue;
            };
            if self.territory_owner != Some(territory_owner) {
                break;
            }
            if !self.is_targetable(enemy) {
                continue;
            }
            self.turn_sequence += 1;
            self.units[enemy].normal_turns += 1;
            self.units[enemy].advanced_to_front = false;
            self.emit(EventKind::TurnStarted, Some(enemy), None);
            let previous = self.enemy_turn.replace(enemy);
            let completed_action = self.resolve_enemy_turn(enemy);
            self.enemy_turn = previous;
            resolved += u8::from(completed_action);
        }
        resolved
    }

    fn resolve_wave_or_end(&mut self) {
        if self.outcome != Outcome::Ongoing {
            return;
        }
        // Energy recovery and resource expiration can queue attacks without an attacking action.
        self.resolve_follow_ups();
        loop {
            if !self.allies().any(|unit| {
                self.units[unit].hp > 0
                    && !self.is_ally_in_morbid_dream(unit)
                    && !self.units[unit].aquila_black_erosion
                    && self.units[unit].apoli_phantom_turns == 0
            }) {
                self.end(Outcome::Defeat);
                return;
            }
            if self.enemies().any(|unit| self.units[unit].hp > 0) {
                return;
            }
            if self.wave_index + 1 == self.plan.wave_ends.len() {
                self.end(Outcome::Victory);
                return;
            }
            self.wave_index += 1;
            self.enemy_bloodlust_stacks = 0;
            self.enemy_moon_rage_active = false;
            self.enemy_moon_rage_countdown = None;
            self.enemy_manta_countdown = None;
            self.enemy_zandar_countdown = None;
            self.enemy_sparkle_con_countdown = None;
            self.enemy_pom_pom_king_countdown = None;
            self.enemy_apoli_mitosis_countdown = None;
            self.enemy_apoli_instability_countdown = None;
            self.enemy_guiji_guest_countdown = None;
            self.enemy_guiji_showtime_countdown = None;
            self.enemy_as_kafka_reveal_countdown = None;
            self.manta_passive_up_threshold_reduction = 0;
            self.manta_passive_up_transfer_bp = 0;
            self.manta_passive_up_virus_turns = 0;
            self.manta_passive_up_virus_trigger_bp = 0;
            self.active_manta_virus_transfer = None;
            self.as_instigator_abundance_stacks = 0;
            self.as_instigator_destruction_stacks = 0;
            self.emit(EventKind::WaveStarted, None, None);
            self.notify_wave_start();
        }
    }

    #[expect(clippy::too_many_lines)]
    fn notify_wave_start(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in &enemies {
            let enemy = *enemy;
            if self.units[enemy].hp > 0
                && (self.units[enemy].enemy_state.damage_reduction_bp > 0
                    || !self.units[enemy].enemy_state.dispellable_buffs.is_empty())
            {
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(enemy),
                    Some(enemy),
                );
            }
        }
        for enemy in enemies {
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::SupportingFire { .. })
                )
            {
                self.link_supporting_fire(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::SundayChoir { .. })
                )
            {
                self.init_sunday_choir_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::AquilaBoss { .. })
                )
            {
                self.aquila_init_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::AntiCreatorCore { .. })
                )
            {
                self.init_anti_creator_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && self.units[enemy].enemy_state.summon_owner.is_none()
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::IrontombPhantom)
                )
            {
                self.init_irontomb_standalone_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::PolluxBoss { .. })
                )
            {
                self.init_pollux_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::ZandarEntelechy { .. })
                )
            {
                self.init_zandar_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::PomPomKingBoss { .. })
                )
            {
                self.init_pom_pom_king_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::EvilLotusLaughStop { .. })
                )
            {
                self.evil_lotus_init_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::ApoliFallenBlood { .. })
                )
            {
                self.init_apoli_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::GuijiAsatPramad { .. })
                )
            {
                self.init_guiji_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::AsDoomsdayCore { .. })
                )
            {
                self.as_doomsday_init_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(
                            kit.passive,
                            enemy::EnemyPassiveKind::AsStarcrusherBoss { .. }
                        )
                )
            {
                self.as_starcrusher_init_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::AsCocoliaBoss { .. })
                )
            {
                self.as_cocolia_init_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(
                            kit.passive,
                            enemy::EnemyPassiveKind::AsKafkaDominator { .. }
                        )
                )
            {
                self.as_kafka_init_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::AsImmortalDeer { .. })
                )
            {
                self.as_immortal_init_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::AsHoolayAlpha { .. })
                )
            {
                self.as_hoolay_init_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::AsFeixiaoShadowGeneral { .. })
                )
            {
                self.init_as_feixiao_wave(enemy);
            }
            if self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, enemy::EnemyPassiveKind::AsInstigatorPhantylia { .. })
                )
            {
                self.init_as_instigator_wave(enemy);
            }
        }
        self.activate_initial_war_armor_halos();
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.on_wave_start(self, owner);
            }
        }
        self.resolve_follow_ups();
    }

    fn end(&mut self, outcome: Outcome) {
        self.finish_granted_extra_turn();
        self.outcome = outcome;
        self.ordinary_actor = None;
        self.emit(EventKind::BattleEnded(outcome), None, None);
    }

    fn reset_gauge(&mut self, actor: usize) {
        self.units[actor].gauge_quanta = GAUGE_FULL;
        self.units[actor].advanced_to_front = false;
    }

    fn skill_point_cap(&self) -> u8 {
        let base_cap = SKILL_POINT_CAP
            + self
                .allies()
                .filter(|&actor| self.is_targetable(actor))
                .map(|actor| self.plan.units[actor].kit.skill_point_cap_bonus())
                .sum::<u8>();
        base_cap
            .saturating_sub(self.anti_creator_black_blood_sp_cap_reduction)
            .max(1)
    }

    // Only the caller decides whether overflow is banked or discarded.
    fn restore_skill_points(&mut self, actor: usize, points: u8) -> u8 {
        let restored = points.min(self.skill_point_cap().saturating_sub(self.skill_points));
        self.set_skill_points(actor, self.skill_points + restored);
        if restored > 0 {
            for owner in self.allies() {
                if self.is_targetable(owner)
                    && let Some(rules) = self.mechanics(owner)
                {
                    rules.on_ally_skill_points_restored(self, owner, actor, restored);
                }
            }
        }
        restored
    }

    fn set_skill_points(&mut self, actor: usize, after: u8) {
        let before = std::mem::replace(&mut self.skill_points, after);
        if before != after {
            self.emit(EventKind::SkillPoints { before, after }, Some(actor), None);
        }
    }

    fn spend_skill_points(&mut self, actor: usize, points: u8) {
        self.spend_skill_points_with_substitute(actor, points, 0);
    }

    fn spend_skill_points_with_substitute(&mut self, actor: usize, shared: u8, substitute: u8) {
        if shared > 0 {
            self.attack_sp_spent = self.attack_sp_spent.saturating_add(shared);
            if self.aha.is_some() {
                self.attack_spent_skill_points = true;
            }
        }
        self.set_skill_points(actor, self.skill_points - shared);
        if shared > 0 && self.is_party_unit(actor) {
            self.apply_sam_burning_sp_hp_cost(actor, shared);
        }
        let points = shared + substitute;
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.on_ally_skill_points_spent(self, owner, actor, points);
                if shared > 0 {
                    mechanics.on_ally_shared_skill_points_spent(self, owner, shared);
                }
            }
        }
    }

    fn emit(&mut self, kind: EventKind, source: Option<usize>, target: Option<usize>) {
        if let Some(events) = &mut self.log {
            events.push(Event {
                av_micros: self.av_micros,
                wave_index: self.wave_index,
                source_id: source.map(|unit| self.plan.units[unit].id.clone()),
                target_id: target.map(|unit| self.plan.units[unit].id.clone()),
                kind,
            });
        }
    }
}
