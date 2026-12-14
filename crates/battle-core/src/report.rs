use serde::Serialize;

use crate::Action;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogMode {
    Off,
    Detailed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Ongoing,
    Victory,
    Defeat,
    TurnLimit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusKind {
    Shield,
    Vulnerability,
    SpeedUp,
    Slow,
    DefenseDown,
    ResistanceDown,
    Frozen,
    DotVulnerability,
    EffectResistanceDown,
    Besotted,
    AttackDown,
    Entangled,
    SurvivalResponse,
    WisemansFolly,
    Imprisoned,
    Weightless,
    Arcana,
    Epiphany,
    WeaknessImplanted,
    UltimateVulnerability,
    Unnerved,
    ThanatoplumRebloom,
    Standoff,
    Befog,
    Parry,
    Taunt,
    WitheredLeaf,
    Sublimation,
    Vendetta,
    Patron,
    Weaken,
    SeamStitch,
    SupremeStance,
    WealLots,
    WoesWhisper,
    Khaslana,
    AfterRain,
    SirenZone,
    MilitaryMerit,
    Peerage,
    DarkestRiddle,
    Bondmate,
    Ripples,
    DancePartner,
    DahliaZone,
    Wilt,
    FacesOfElation,
    EmanatorOfElation,
    DeepLearning,
    Fever,
    SpecialGuest,
    Bait,
    GodmodePlayer,
    RestrictedWeakness,
    InfiniteFury,
    BalefireBind,
    Barrier,
    Reverberation,
    StrongReverberation,
    CounterStance,
    TargetLock,
    EnemyEnhanced,
    Edict,
    PranaSiphon,
    Terrified,
    Fear,
    AlienDream,
}

impl StatusKind {
    pub(crate) const COUNT: usize = Self::AlienDream.index() + 1;
    pub(crate) const ALL: [Self; 3] = [Self::Shield, Self::Vulnerability, Self::SpeedUp];

    pub(crate) const fn index(self) -> usize {
        match self {
            Self::Shield => 0,
            Self::Vulnerability => 1,
            Self::SpeedUp => 2,
            Self::Slow => 3,
            Self::DefenseDown => 4,
            Self::ResistanceDown => 5,
            Self::Frozen => 6,
            Self::DotVulnerability => 7,
            Self::EffectResistanceDown => 8,
            Self::Besotted => 9,
            Self::AttackDown => 10,
            Self::Entangled => 11,
            Self::SurvivalResponse => 12,
            Self::WisemansFolly => 13,
            Self::Imprisoned => 14,
            Self::Weightless => 15,
            Self::Arcana => 16,
            Self::Epiphany => 17,
            Self::WeaknessImplanted => 18,
            Self::UltimateVulnerability => 19,
            Self::Unnerved => 20,
            Self::ThanatoplumRebloom => 21,
            Self::Standoff => 22,
            Self::Befog => 23,
            Self::Parry => 24,
            Self::Taunt => 25,
            Self::WitheredLeaf => 26,
            Self::Sublimation => 27,
            Self::Vendetta => 28,
            Self::Patron => 29,
            Self::Weaken => 30,
            Self::SeamStitch => 31,
            Self::SupremeStance => 32,
            Self::WealLots => 33,
            Self::WoesWhisper => 34,
            Self::Khaslana => 35,
            Self::AfterRain => 36,
            Self::SirenZone => 37,
            Self::MilitaryMerit => 38,
            Self::Peerage => 39,
            Self::DarkestRiddle => 40,
            Self::Bondmate => 41,
            Self::Ripples => 42,
            Self::DancePartner => 43,
            Self::DahliaZone => 44,
            Self::Wilt => 45,
            Self::FacesOfElation => 46,
            Self::EmanatorOfElation => 47,
            Self::DeepLearning => 48,
            Self::Fever => 49,
            Self::SpecialGuest => 50,
            Self::Bait => 51,
            Self::GodmodePlayer => 52,
            Self::RestrictedWeakness => 53,
            Self::InfiniteFury => 54,
            Self::BalefireBind => 55,
            Self::Barrier => 56,
            Self::Reverberation => 57,
            Self::StrongReverberation => 58,
            Self::CounterStance => 59,
            Self::TargetLock => 60,
            Self::EnemyEnhanced => 61,
            Self::Edict => 62,
            Self::PranaSiphon => 63,
            Self::Terrified => 64,
            Self::Fear => 65,
            Self::AlienDream => 66,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageKind {
    Direct,
    WeaknessBreak,
    SuperBreak,
    DamageOverTime,
    Additional,
    FollowUp,
    TrueDamage,
    Elation,
}

impl DamageKind {
    pub(crate) const fn is_break(self) -> bool {
        matches!(self, Self::WeaknessBreak | Self::SuperBreak)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "event", content = "detail", rename_all = "snake_case")]
pub enum EventKind {
    WaveStarted,
    TurnStarted,
    ExtraTurnStarted,
    TriggeredSkill,
    AhaInstant {
        punchline: u32,
        extra: bool,
    },
    Punchline {
        before: u32,
        after: u32,
    },
    CertifiedBanger {
        before: u32,
        after: u32,
    },
    Bliss {
        before: u32,
        after: u32,
    },
    PartyTrick {
        before: u32,
        after: u32,
    },
    AscendedAhaInstant {
        bliss: u32,
        extra: bool,
    },
    Wishpower {
        before: u8,
        after: u8,
    },
    HiddenMmr {
        before: u32,
        after: u32,
    },
    ElationDebt {
        before: u32,
        after: u32,
    },
    Action(Action),
    FollowUp,
    EnemyAttack,
    SkillPoints {
        before: u8,
        after: u8,
    },
    Energy {
        before_milli: u32,
        after_milli: u32,
    },
    /// Flying Aureus uses half-points so progress from individual attacks is exact.
    FlyingAureus {
        before_halves: u8,
        after_halves: u8,
    },
    SlashedDream {
        before: u8,
        after: u8,
        overflow_before: u8,
        overflow_after: u8,
    },
    CrimsonKnot {
        before: u8,
        after: u8,
    },
    MemospriteCharge {
        before: u8,
        after: u8,
    },
    Recollection {
        before: u8,
        after: u8,
    },
    Memoria {
        before: u32,
        after: u32,
    },
    Newbud {
        before: u32,
        after: u32,
    },
    Coreflame {
        before: u32,
        after: u32,
    },
    Scourge {
        before: u8,
        after: u8,
    },
    BlindBet {
        before: u8,
        after: u8,
    },
    AventurineSurfHeat {
        before: u8,
        after: u8,
    },
    AventurineSurfElation {
        enhanced: bool,
        heat: u8,
        punchline: u32,
    },
    JadeTiles {
        suits: [u8; 3],
        hidden_hand: bool,
    },
    Apotheosis {
        before: u8,
        after: u8,
    },
    SaberCoreResonance {
        before: u8,
        after: u8,
    },
    GilgameshInterest {
        before: u16,
        after: u16,
    },
    GilgameshGoldenRule {
        before: u8,
        after: u8,
    },
    HimekoAssistUses {
        before: u8,
        after: u8,
    },
    HimekoSourceEnergy {
        before: u8,
        after: u8,
    },
    ArcherCharge {
        before: u8,
        after: u8,
    },
    AshveilCharge {
        before: u8,
        after: u8,
    },
    BladeRecastCharge {
        before: u8,
        after: u8,
    },
    Gluttony {
        before: u8,
        after: u8,
    },
    RobinVibes {
        before: u32,
        after: u32,
    },
    RobinRhythm {
        before: u32,
        after: u32,
    },
    RinGemEnergy {
        before: u16,
        after: u16,
    },
    RinShadowGem {
        before: u16,
        after: u16,
    },
    MagmaWill {
        before: u8,
        after: u8,
    },
    Interpretation {
        before: u8,
        after: u8,
    },
    Inspiration {
        before: u8,
        after: u8,
    },
    HertaAnswer {
        before: u8,
        after: u8,
    },
    PocketTrickshot {
        before: u8,
        after: u8,
    },
    BladeCharge {
        before: u8,
        after: u8,
    },
    MydeiCharge {
        before_milli: u32,
        after_milli: u32,
    },
    MydeiEnhancedSkill {
        godslayer: bool,
    },
    Syzygy {
        before: u8,
        after: u8,
    },
    Moonlight {
        before: u8,
        after: u8,
    },
    BasicEnhancement {
        before: u8,
        after: u8,
    },
    Thrill {
        before: u32,
        after: u32,
    },
    CerydraCharge {
        before: u8,
        after: u8,
    },
    SquamaSacrosancta {
        before: u8,
        after: u8,
    },
    DebtCollector {
        active: bool,
    },
    JadeCharge {
        before: u8,
        after: u8,
    },
    RappaCharge {
        before: u8,
        after: u8,
    },
    ChromaInk {
        before: u8,
        after: u8,
    },
    PawnedAsset {
        before: u8,
        after: u8,
    },
    CompleteCombustion {
        active: bool,
    },
    Damage {
        kind: DamageKind,
        amount: u32,
        hp_loss: u32,
        absorbed: u32,
        critical: bool,
    },
    Heal {
        amount: u32,
    },
    HpSpent {
        amount: u32,
    },
    ShockApplied {
        origin: Action,
        from_break: bool,
        turns: u32,
    },
    ShockExtended {
        extra_turns: u32,
    },
    ShockExpired {
        origin: Action,
        from_break: bool,
    },
    Toughness {
        before: u16,
        after: u16,
    },
    CloudflameLuster {
        before: u16,
        after: u16,
    },
    WeaknessBroken,
    GaugeShifted {
        before_quanta: u64,
        after_quanta: u64,
    },
    StatusApplied(StatusKind),
    StatusExpired(StatusKind),
    StatusCleared,
    ShieldDepleted,
    UnitDefeated,
    BattleEnded(Outcome),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Event {
    pub av_micros: u64,
    pub wave_index: usize,
    pub source_id: Option<String>,
    pub target_id: Option<String>,
    pub kind: EventKind,
}

fn is_zero_u8(value: &u8) -> bool {
    *value == 0
}

fn is_single_phase(value: &u8) -> bool {
    *value <= 1
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct UnitSnapshot {
    pub unit_id: String,
    pub is_ally: bool,
    pub hp: u32,
    pub max_hp: u32,
    pub energy_milli: u32,
    pub max_energy_milli: u32,
    pub toughness: u16,
    pub max_toughness: u16,
    pub shield: u32,
    pub vulnerability_bp: u32,
    pub speed_micros: u64,
    /// Remaining gauge in trillionths of one gauge point.
    pub gauge_quanta: u64,
    pub normal_turns: u32,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub boss_phase: u8,
    #[serde(default, skip_serializing_if = "is_single_phase")]
    pub max_boss_phases: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ActionOrderEntry {
    pub unit_id: String,
    pub remaining_av_micros: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Snapshot {
    pub outcome: Outcome,
    /// Elapsed action value in millionths; this is not wall clock time.
    pub av_micros: u64,
    pub wave_index: usize,
    pub decision_index: u32,
    pub ordinary_actor_id: Option<String>,
    pub skill_points: u8,
    pub skill_point_cap: u8,
    pub random_draws: u32,
    /// Actual enemy HP removed; excludes overkill and damage to shields.
    pub enemy_hp_lost: u32,
    /// Allies, then enemies in order of appearance up through the current wave.
    pub units: Vec<UnitSnapshot>,
}
