//! Official enemy registry, shared enums, and dispatch entry points.
//! Generic catalog, runtime state, and kit builders live in submodules.

pub(super) mod amphoreus;
pub(super) mod apocalyptic_shadow;
mod attack;
mod boss;
mod catalog;
pub(super) mod erxiang;
pub(super) mod herta_station;
mod hooks;
pub(super) mod jarilo;
mod kit;
pub(super) mod luofu;
mod on_hit;
mod passive;
pub(super) mod penacony;
mod resolve;
mod runtime;
mod summons;

use crate::{BattleError, fixture::Element, rng::Rng};

use super::combat_status::EdictRule;

pub use catalog::{OfficialEnemyStats, official_enemy_stats, supports_official_enemy};
pub use kit::OfficialEnemy;
pub(super) use kit::{
    EnemyActionSelector, EnemyCounterSpec, EnemyDebuffKind, EnemyDotScale, EnemyDotSpec,
    EnemyOnHit, EnemySkillPlan, OfficialEnemyKit, build_official_enemy,
};
pub(super) use passive::EnemyPassiveKind;
pub(super) use runtime::{
    EnemyBuffKind, EnemyRuntimeState, EnemySelectContext, EnemyTurnFlow, VanityCrownState,
};
pub(super) use summons::build_official_enemy_summon;

use catalog::RawEnemy;
use kit::EliteKitSpec;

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

fn select_elite_skill(
    kind: EliteAiKind,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match kind {
        EliteAiKind::HertaStation(ai) => herta_station::select_skill(ai, state, ctx),
        EliteAiKind::Jarilo(ai) => jarilo::select_skill(ai, state, ctx, rng),
        EliteAiKind::Luofu(ai) => luofu::select_skill(ai, state, ctx),
        EliteAiKind::Penacony(ai) => penacony::select_skill(ai, state, ctx, rng),
        EliteAiKind::Amphoreus(ai) => amphoreus::select_skill(ai, state, ctx, rng),
        EliteAiKind::Erxiang(ai) => erxiang::select_skill(ai, state, ctx, rng),
        EliteAiKind::ApocalypticShadow(ai) => apocalyptic_shadow::select_skill(ai, state, ctx, rng),
        other => summons::select::select_summon_skill(other, state, ctx, rng),
    }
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
