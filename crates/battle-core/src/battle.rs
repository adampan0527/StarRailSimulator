mod ability;
mod analysis;
mod attack;
mod combat_status;
mod defeat;
mod elation;
mod enemy;
mod equipment;
mod extra_turn;
mod official;
mod periodic;
mod protection;
mod queries;
mod resolve;
mod setup;
mod shock;
mod stage_buff;
mod support;
mod turn;

use crate::{
    Action, ActionOrderEntry, BattleError, Command, Event, EventKind, LogMode, Outcome, Snapshot,
    StatusKind, UnitSnapshot,
    fixture::{Ability, GAUGE_FULL, SKILL_POINT_CAP},
    rng::Rng,
};
use analysis::DummyDamage;
pub use analysis::{
    DprCharacter, DprCredit, DprHit, DprResult, DprScenario, DprTarget, STANDARD_DPR_SCENARIO,
    VictorySearch, VictorySolution, calculate_dpr, plan_smart_rotation, search_fastest_victory,
};
use combat_status::{BreakDot, Debuff, DebuffKind, Entanglement, HealOverTime};
use elation::{AHA_ACTION_ORDER_ID, AhaState};
pub use enemy::{OfficialEnemy, OfficialEnemyStats, official_enemy_stats, supports_official_enemy};
pub use equipment::{OfficialEquipment, OfficialLightCone};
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
use periodic::{ActiveSkillDot, DotTiming, LukaState};
use protection::{CounterState, Freeze, Shield};
pub use setup::EnemyStatOverride;
use setup::Kit;
pub use setup::PreparedBattle;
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

#[derive(Clone, Copy)]
struct StatusSlots([Option<Status>; StatusKind::COUNT]);

impl Default for StatusSlots {
    fn default() -> Self {
        Self([None; StatusKind::COUNT])
    }
}

impl std::ops::Deref for StatusSlots {
    type Target = [Option<Status>; StatusKind::COUNT];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for StatusSlots {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Clone, Default)]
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
    statuses: StatusSlots,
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
    equipment_state: equipment::EquipmentState,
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
                    let max_boss_phases = match &self.plan.units[unit].kit {
                        Kit::OfficialEnemy(kit) => kit.max_boss_phases(),
                        _ => 1,
                    };
                    let boss_phase = if max_boss_phases > 1 {
                        state.enemy_state.boss_phase.max(1)
                    } else {
                        0
                    };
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
                        boss_phase,
                        max_boss_phases,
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
}
