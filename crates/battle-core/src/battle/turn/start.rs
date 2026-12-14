//! Battle initialization and wave-start passive hooks for [`super::super::Battle`].

use crate::{EventKind, LogMode, Outcome, StatusKind, fixture::GAUGE_FULL, rng::Rng};

use super::super::{
    Battle, ExtraTurns, UnitState, enemy,
    periodic::DotTiming,
    setup::{Kit, PreparedBattle, UnitPlan},
};

impl UnitState {
    fn from_prepared(unit: &UnitPlan) -> Self {
        Self {
            hp: if matches!(unit.kit, Kit::Memosprite { .. }) || unit.kit.starts_dormant() {
                0
            } else {
                unit.stats.hp
            },
            energy_milli: unit.starting_energy_milli,
            toughness: unit.kit.max_toughness(),
            gauge_quanta: u64::try_from(
                u128::from(GAUGE_FULL) * u128::from(unit.kit.initial_delay_ratio_bp()) / 10_000,
            )
            .unwrap_or(GAUGE_FULL),
            departed: unit.kit.starts_dormant(),
            evil_lotus_happiness_threshold: 6,
            evil_lotus_happiness_turn_gain: 2,
            evil_lotus_severance_crit_dmg_bp: 8_000,
            evil_lotus_severance_duration: 2,
            evil_lotus_puppet_duration: 2,
            evil_lotus_crit_punchline_chance_bp: 2_500,
            enemy_state: match &unit.kit {
                Kit::OfficialEnemy(kit) => kit.init_runtime_state(),
                _ => enemy::EnemyRuntimeState::default(),
            },
            ..Self::default()
        }
    }
}

impl<'a> Battle<'a> {
    /// Advance automatic play to the first player decision or a terminal outcome.
    pub fn start(plan: &'a PreparedBattle, mode: LogMode) -> Self {
        let allies = &plan.units[..plan.ally_count];
        let any_ally_mech = |pred: fn(&dyn super::super::Mechanics) -> bool| {
            allies
                .iter()
                .any(|unit| matches!(&unit.kit, Kit::Official(kit) if pred(&*kit.mechanics)))
        };
        let mut battle = Self {
            plan,
            units: plan.units.iter().map(UnitState::from_prepared).collect(),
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
            tracks_attack_damage: any_ally_mech(|m| m.tracks_attack_damage()),
            tracks_ally_damage: any_ally_mech(|m| m.tracks_ally_damage()),
            tracks_active_abilities: any_ally_mech(|m| m.tracks_active_abilities()),
            tracks_action_end_reactions: any_ally_mech(|m| m.tracks_action_end_reactions()),
            tracks_skill_copies: any_ally_mech(|m| m.tracks_skill_copies()),
            super_break_targets: Vec::new(),
            tracks_super_break: any_ally_mech(|m| m.provides_super_break()),
            observes_weakness_implants: any_ally_mech(|m| m.observes_weakness_implants()),
            tracks_fixed_attack_toughness: any_ally_mech(|m| m.provides_fixed_attack_toughness()),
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
            battle.equipment_on_battle_start(actor);
        }
        battle.notify_wave_start();
        battle.refresh_bronya_weakness_lock();
        if battle.plan.enable_endgame_techniques {
            for actor in battle.allies() {
                if let Some(mechanics) = battle.mechanics(actor) {
                    mechanics.on_endgame_technique(&mut battle, actor);
                }
            }
            battle.resolve_aha_extra_turn();
            battle.resolve_wave_or_end();
        }
        battle.advance_to_decision();
        battle
    }

    pub(in crate::battle) fn notify_wave_start(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for &enemy in &enemies {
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
            self.init_enemy_wave_passive(enemy);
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

    fn init_enemy_wave_passive(&mut self, enemy: usize) {
        if self.units[enemy].hp == 0 {
            return;
        }
        let Kit::OfficialEnemy(kit) = &self.plan.units[enemy].kit else {
            return;
        };
        use enemy::EnemyPassiveKind as Passive;
        match &kit.passive {
            Passive::SupportingFire { .. } => self.link_supporting_fire(enemy),
            Passive::SundayChoir { .. } => self.init_sunday_choir_wave(enemy),
            Passive::AquilaBoss { .. } => self.aquila_init_wave(enemy),
            Passive::AntiCreatorCore { .. } => self.init_anti_creator_wave(enemy),
            Passive::IrontombPhantom if self.units[enemy].enemy_state.summon_owner.is_none() => {
                self.init_irontomb_standalone_wave(enemy);
            }
            Passive::PolluxBoss { .. } => self.init_pollux_wave(enemy),
            Passive::ZandarEntelechy { .. } => self.init_zandar_wave(enemy),
            Passive::PomPomKingBoss { .. } => self.init_pom_pom_king_wave(enemy),
            Passive::EvilLotusLaughStop { .. } => self.evil_lotus_init_wave(enemy),
            Passive::ApoliFallenBlood { .. } => self.init_apoli_wave(enemy),
            Passive::GuijiAsatPramad { .. } => self.init_guiji_wave(enemy),
            Passive::AsDoomsdayCore { .. } => self.as_doomsday_init_wave(enemy),
            Passive::AsStarcrusherBoss { .. } => self.as_starcrusher_init_wave(enemy),
            Passive::AsCocoliaBoss { .. } => self.as_cocolia_init_wave(enemy),
            Passive::AsKafkaDominator { .. } => self.as_kafka_init_wave(enemy),
            Passive::AsImmortalDeer { .. } => self.as_immortal_init_wave(enemy),
            Passive::AsHoolayAlpha { .. } => self.as_hoolay_init_wave(enemy),
            Passive::AsFeixiaoShadowGeneral { .. } => self.init_as_feixiao_wave(enemy),
            Passive::AsInstigatorPhantylia { .. } => self.init_as_instigator_wave(enemy),
            Passive::AsPenacony(p) => self.init_as_penacony_wave(enemy, *p),
            Passive::AsAmphoreus(p) => self.init_as_amphoreus_wave(enemy, *p),
            Passive::AsErxiang(p) => self.init_as_erxiang_wave(enemy, *p),
            _ => {}
        }
    }
}
