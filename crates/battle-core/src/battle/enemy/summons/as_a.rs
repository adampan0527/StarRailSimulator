//! Apocalyptic Shadow summon builders part A (Doomsday, Starcrusher).

use crate::{
    BattleError, OfficialEnemy,
    fixture::{Element, Stats},
};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan,
    OfficialEnemyKit,
    catalog::{catalog, ratio_to_bp, scaled_u32, scaled_u64},
};

pub(super) fn try_build(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if let Some(built) = build_summon_16(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_17(enemy)? {
        return Ok(Some(built));
    }
    Ok(None)
}

fn build_summon_16(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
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
        let (weaknesses, resist_bp) = build_summon_16_affinities(is_right, is_engine);
        let (selector, skills) = build_summon_16_kit(is_right, is_engine);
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
        return Ok(Some((kit, stats)));
    }
    Ok(None)
}

fn build_summon_17(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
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
        let (passive, debuff_resist_bp, selector, skills) = build_summon_17_kit(is_gnaw);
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
        return Ok(Some((kit, stats)));
    }
    Ok(None)
}

fn build_summon_16_kit(
    is_right: bool,
    is_engine: bool,
) -> (EnemyActionSelector, Vec<EnemySkillPlan>) {
    if is_right {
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
    }
}

fn build_summon_17_kit(
    is_gnaw: bool,
) -> (
    EnemyPassiveKind,
    Vec<(String, u32)>,
    EnemyActionSelector,
    Vec<EnemySkillPlan>,
) {
    if is_gnaw {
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
    }
}

fn build_summon_16_affinities(
    is_right: bool,
    is_engine: bool,
) -> ([bool; Element::COUNT], [i16; Element::COUNT]) {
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
    (weaknesses, resist_bp)
}
