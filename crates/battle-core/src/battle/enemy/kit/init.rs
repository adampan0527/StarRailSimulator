//! Runtime state initialization for official enemy kits.
//! Computes selector defaults and passive-specific initial state without boilerplate.

use crate::battle::enemy::{
    EliteAiKind, EnemyActionSelector, EnemyBuffKind, EnemyPassiveKind, OfficialEnemyKit, amphoreus,
    apocalyptic_shadow, erxiang, jarilo, luofu, penacony, runtime::EnemyRuntimeState,
};

struct SelectorDefaults {
    skill_cooldowns: Vec<u16>,
    ai_phase: u8,
    ai_flag: u8,
    aux_counter: u8,
    aux_flag: bool,
    extra_action_enabled: bool,
}

impl OfficialEnemyKit {
    pub fn init_runtime_state(&self) -> EnemyRuntimeState {
        let sel = self.init_selector_defaults();
        let (enhanced_state, enhanced_damage_bonus_bp, damage_reduction_bp) =
            self.init_passive_defense();
        let mut state = EnemyRuntimeState {
            skill_cooldowns: sel.skill_cooldowns,
            ai_phase: sel.ai_phase,
            ai_flag: sel.ai_flag,
            boss_phase: 1,
            enhanced_damage_bonus_bp,
            damage_reduction_bp,
            enhanced_state,
            extra_action_enabled: sel.extra_action_enabled,
            aux_counter: sel.aux_counter,
            aux_flag: sel.aux_flag,
            dormant_summon: self.starts_dormant,
            xuanlu_turn_flag: 1,
            flame_reaver_skill_flag: 1,
            zandar_skill16_count: 1,
            judge_of_oblivion_next_attack_flag: 1,
            as_kafka_ai_flag_wait: 1,
            as_instigator_form: 1,
            ..EnemyRuntimeState::default()
        };
        self.apply_passive_init(&mut state);
        state
    }

    fn init_selector_defaults(&self) -> SelectorDefaults {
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
        let ai_phase = if matches!(
            self.selector,
            EnemyActionSelector::Elite(EliteAiKind::Jarilo(jarilo::Ai::Fragmentum(
                jarilo::fragmentum::Ai::Stormbringer
            )))
        ) {
            3
        } else {
            1
        };
        let ai_flag = match self.selector {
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
        let aux_counter = match self.selector {
            EnemyActionSelector::Elite(EliteAiKind::Jarilo(jarilo::Ai::Boss(
                jarilo::bosses::Ai::Gepard,
            ))) => 1,
            _ => 0,
        };
        let aux_flag = matches!(
            self.selector,
            EnemyActionSelector::Elite(EliteAiKind::SvarogArm)
        );
        let extra_action_enabled = self.actions_per_turn >= 2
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
        SelectorDefaults {
            skill_cooldowns,
            ai_phase,
            ai_flag,
            aux_counter,
            aux_flag,
            extra_action_enabled,
        }
    }

    fn init_passive_defense(&self) -> (bool, u32, u32) {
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
            | EnemyPassiveKind::AsInstigatorDestructionLotus { unbroken_dr_bp, .. }
            | EnemyPassiveKind::AsDoomsdayCore { unbroken_dr_bp, .. }
            | EnemyPassiveKind::AsStarcrusherBoss { unbroken_dr_bp, .. }
            | EnemyPassiveKind::AsCocoliaBoss { unbroken_dr_bp, .. }
            | EnemyPassiveKind::AsDoomsdayPart {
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
            }
            | EnemyPassiveKind::AsPenacony(
                apocalyptic_shadow::penacony::Passive::BanacademicBoss {
                    steadfast_dr_bp, ..
                }
                | apocalyptic_shadow::penacony::Passive::ArgentiBoss {
                    steadfast_dr_bp, ..
                }
                | apocalyptic_shadow::penacony::Passive::SundayBoss {
                    steadfast_dr_bp, ..
                }
                | apocalyptic_shadow::penacony::Passive::AventurineBoss {
                    steadfast_dr_bp, ..
                },
            )
            | EnemyPassiveKind::AsAmphoreus(
                apocalyptic_shadow::amphoreus::Passive::NikadorBoss {
                    steadfast_dr_bp, ..
                }
                | apocalyptic_shadow::amphoreus::Passive::PolluxBoss {
                    steadfast_dr_bp, ..
                }
                | apocalyptic_shadow::amphoreus::Passive::FlameReaverBoss {
                    steadfast_dr_bp, ..
                }
                | apocalyptic_shadow::amphoreus::Passive::JudgeBoss {
                    steadfast_dr_bp, ..
                },
            )
            | EnemyPassiveKind::AsErxiang(
                apocalyptic_shadow::erxiang::Passive::SparkleConBoss {
                    steadfast_dr_bp, ..
                }
                | apocalyptic_shadow::erxiang::Passive::PomPomKingBoss {
                    steadfast_dr_bp, ..
                },
            ) => (false, 0, steadfast_dr_bp),
            EnemyPassiveKind::AsPenacony(
                apocalyptic_shadow::penacony::Passive::BanacademicStaff { .. },
            ) => (true, 0, 0),
            _ => (false, 0, 0),
        }
    }

    fn apply_passive_init(&self, state: &mut EnemyRuntimeState) {
        match self.passive {
            EnemyPassiveKind::WarArmor { max_layers, .. }
            | EnemyPassiveKind::NikadorBoss { max_layers, .. } => {
                state.war_armor_layers = max_layers;
                state.war_armor_base_max = max_layers;
            }
            EnemyPassiveKind::DecayingShadowVeil {
                direct_damage_reduction_bp,
            } => state.incoming_direct_reduction_bp = direct_damage_reduction_bp,
            EnemyPassiveKind::MaraRebirth { .. } => {
                state.dispellable_buffs.push(EnemyBuffKind::Rebirth);
            }
            EnemyPassiveKind::MaraWrath => {
                state.dispellable_buffs.push(EnemyBuffKind::ValkyrieWrath);
            }
            EnemyPassiveKind::GoldenBloodHound { dot_ratio_bp } => {
                state.gold_blood_dot_ratio_bp = dot_ratio_bp;
            }
            EnemyPassiveKind::PalettePeacock {
                all_res_bonus_bp, ..
            } => {
                state.all_res_bonus_bp = all_res_bonus_bp;
                state.min_toughness_one = true;
            }
            EnemyPassiveKind::AntiCreatorCore {
                phase1_hp_ratio_bp, ..
            } => state.max_hp_scale_bp = phase1_hp_ratio_bp,
            EnemyPassiveKind::KafkaPursuit {
                max_triggers_per_turn,
                ..
            } => state.kafka_pursuit_charges = max_triggers_per_turn,
            EnemyPassiveKind::AsKafkaDominator { .. } => state.kafka_pursuit_charges = 1,
            EnemyPassiveKind::SundayChoir { p12_layers, .. } => {
                state.toughness_layers_remaining = p12_layers;
                state.layer_max_toughness = self.max_toughness;
            }
            EnemyPassiveKind::JudgeOfOblivionPassive { stance_layers, .. }
            | EnemyPassiveKind::AsImmortalDeer { stance_layers, .. }
            | EnemyPassiveKind::AsStarcrusherBoss { stance_layers, .. } => {
                state.toughness_layers_remaining = stance_layers;
                state.layer_max_toughness = self.max_toughness;
            }
            EnemyPassiveKind::DeathTomb { max_pips, .. } => state.death_tomb_pips = max_pips,
            EnemyPassiveKind::FlameReaverBoss {
                initial_dr_stacks, ..
            } => state.flame_reaver_dr_stacks = initial_dr_stacks,
            EnemyPassiveKind::AsPenacony(apocalyptic_shadow::penacony::Passive::SundayBoss {
                stance_layers,
                ..
            }) => {
                state.toughness_layers_remaining = stance_layers;
                state.layer_max_toughness = self.max_toughness;
            }
            _ => {}
        }
        state.toughness_locked = matches!(
            self.passive,
            EnemyPassiveKind::AventurineDice
                | EnemyPassiveKind::SamSecondaryCombustion { .. }
                | EnemyPassiveKind::AsHoolayAlpha { .. }
                | EnemyPassiveKind::AsPenacony(
                    apocalyptic_shadow::penacony::Passive::AventurineBoss { .. }
                )
        );
        state.action_suspended = matches!(
            self.passive,
            EnemyPassiveKind::AventurineDice
                | EnemyPassiveKind::AquilaPart { .. }
                | EnemyPassiveKind::FlameReaverVessel { .. }
        );
        state.control_immune = matches!(
            self.passive,
            EnemyPassiveKind::AquilaBoss { .. }
                | EnemyPassiveKind::AquilaPart { .. }
                | EnemyPassiveKind::FlameReaverVessel { .. }
                | EnemyPassiveKind::AsFeixiaoShadowGeneral { .. }
                | EnemyPassiveKind::AsFeixiaoPart { .. }
                | EnemyPassiveKind::AsInstigatorPhantylia { .. }
                | EnemyPassiveKind::AsInstigatorAbundanceLotus { .. }
                | EnemyPassiveKind::AsInstigatorDestructionLotus { .. }
        );
        state.as_feixiao_skill09_prepare = matches!(
            self.passive,
            EnemyPassiveKind::AsFeixiaoShadowGeneral { .. }
        );
    }
}
