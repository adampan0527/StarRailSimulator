//! Apocalyptic Shadow summon builders part B (Feixiao, Instigator, Cocolia).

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
    if let Some(built) = build_summon_18(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_19(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_20(enemy)? {
        return Ok(Some(built));
    }
    Ok(None)
}

fn build_summon_18(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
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
            build_summon_18_stats(&enemy.enemy_id);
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
        let (passive, skills) = build_summon_18_kit(&enemy.enemy_id);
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
        return Ok(Some((kit, stats)));
    }
    Ok(None)
}

fn build_summon_19(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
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
            skills: build_summon_19_skills(),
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

fn build_summon_20(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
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
        return Ok(Some((kit, stats)));
    }
    Ok(None)
}

fn build_summon_18_kit(enemy_id: &str) -> (EnemyPassiveKind, Vec<EnemySkillPlan>) {
    match enemy_id {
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
                unbroken_dr_bp: 5_000,           // PassiveSkill03 params[0]=0.5
                death_boss_hp_bp: 400,           // PassiveSkill01 params[0]=0.04
                death_boss_toughness: 55,        // PassiveSkill01 params[1]=165 -> 55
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
                unbroken_dr_bp: 5_000,           // PassiveSkill03 params[0]=0.5
                death_boss_hp_bp: 330,           // PassiveSkill01 params[0]=0.033
                death_boss_toughness: 45,        // PassiveSkill01 params[1]=135 -> 45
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
    }
}

fn build_summon_18_stats(enemy_id: &str) -> (f64, f64, f64, f64, f64, [Element; 4]) {
    match enemy_id {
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
    }
}
fn build_summon_19_skills() -> Vec<EnemySkillPlan> {
    vec![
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
    ]
}
