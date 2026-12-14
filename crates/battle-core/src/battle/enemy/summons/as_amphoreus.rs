//! Apocalyptic Shadow Amphoreus boss summon builders.
//! Covers Nikador AS Conquered (4012061), Pollux AS Arms (4012076/4012077),
//! Flame Reaver AS Vessels (403202111), and Judge AS Pheasants (406201002).

use crate::{
    BattleError, OfficialEnemy,
    fixture::{Element, Stats},
};

use super::super::{
    EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan, OfficialEnemyKit,
    apocalyptic_shadow::amphoreus::{Passive, Skill, skill_action},
    catalog::{catalog, ratio_to_bp, scaled_u32, scaled_u64},
};

struct SummonRow {
    hp_base: f64,
    atk_base: f64,
    spd_base: f64,
    stance_base: f64,
    res_bp: i16,
    weaknesses: &'static [Element],
}

pub(super) fn try_build(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    let Some(row) = summon_row(&enemy.enemy_id) else {
        return Ok(None);
    };
    let catalog = catalog()?;
    let curves = catalog.level_curves.get(&1).ok_or_else(|| {
        BattleError::UnsupportedData(format!("enemy {} missing hardLevelGroup 1", enemy.enemy_id))
    })?;
    let curve = curves
        .get(usize::from(enemy.level - 1))
        .filter(|c| c.level == enemy.level)
        .ok_or_else(|| {
            BattleError::InvalidInput(format!(
                "enemy {} missing curve {}",
                enemy.enemy_id, enemy.level
            ))
        })?;
    let hp = scaled_u32(row.hp_base * curve.hp_ratio, "hp", &enemy.enemy_id)?;
    let attack = scaled_u32(row.atk_base * curve.attack_ratio, "attack", &enemy.enemy_id)?;
    let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
    let speed_micros = scaled_u64(
        row.spd_base * curve.speed_ratio * 1_000_000.0,
        "speed",
        &enemy.enemy_id,
    )?;
    let toughness = u16::try_from(scaled_u32(
        row.stance_base * curve.stance_ratio / 3.0,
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
    let mut weakness = [false; Element::COUNT];
    let mut resist_bp = [row.res_bp; Element::COUNT];
    for &elem in row.weaknesses {
        weakness[elem.index()] = true;
        resist_bp[elem.index()] = 0;
    }
    let (passive, skills) = summon_kit(&enemy.enemy_id);
    let seq = if skills.is_empty() {
        Vec::new()
    } else {
        vec![0]
    };
    let kit = OfficialEnemyKit {
        enemy_id: enemy.enemy_id.clone(),
        rank_tier: 1,
        max_toughness: toughness,
        weakness,
        initial_delay_ratio_bp: 10_000,
        actions_per_turn: 1,
        starts_dormant: false,
        prefers_team_target_lock: false,
        summon_specs: Vec::new(),
        passive,
        debuff_resist_bp: Vec::new(),
        selector: EnemyActionSelector::Sequence(seq),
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
    Ok(Some((kit, stats)))
}

fn summon_row(id: &str) -> Option<SummonRow> {
    use Element::*;
    Some(match id {
        "4012061" => SummonRow {
            hp_base: 1860.0,
            atk_base: 18.0,
            spd_base: 100.0,
            stance_base: 240.0,
            res_bp: 2_000,
            weaknesses: &[Fire, Thunder, Quantum, Imaginary],
        },
        "4012076" => SummonRow {
            hp_base: 930.0,
            atk_base: 18.0,
            spd_base: 120.0,
            stance_base: 180.0,
            res_bp: 2_000,
            weaknesses: &[Wind, Imaginary],
        },
        "4012077" => SummonRow {
            hp_base: 930.0,
            atk_base: 18.0,
            spd_base: 120.0,
            stance_base: 180.0,
            res_bp: 2_000,
            weaknesses: &[Ice, Quantum],
        },
        "403202111" => SummonRow {
            hp_base: 186.0,
            atk_base: 9.0,
            spd_base: 100.0,
            stance_base: 360.0,
            res_bp: 4_000,
            weaknesses: &[Physical, Ice, Thunder, Quantum],
        },
        "406201002" => SummonRow {
            hp_base: 930.0,
            atk_base: 18.0,
            spd_base: 100.0,
            stance_base: 90.0,
            res_bp: 2_000,
            weaknesses: &[Physical, Fire],
        },
        _ => return None,
    })
}

fn summon_kit(id: &str) -> (EnemyPassiveKind, Vec<EnemySkillPlan>) {
    match id {
        "4012061" => (
            EnemyPassiveKind::AsAmphoreus(Passive::NikadorConquered {
                death_boss_hp_bp: 500,
                death_boss_toughness: 180,
            }),
            Vec::new(),
        ),
        "4012076" | "4012077" => (
            EnemyPassiveKind::AsAmphoreus(Passive::PolluxArm {
                break_boss_toughness: 210,
                break_boss_hp_bp: 300,
                fragrance_heal_bp: 1_500,
            }),
            vec![EnemySkillPlan {
                id: format!("{id}01"),
                action: skill_action(Skill::PolluxArmStrike {
                    single_bp: 30_000,
                    blast_main_bp: 30_000,
                    blast_adj_bp: 15_000,
                    sp_hit_milli: 5_000,
                }),
            }],
        ),
        "403202111" => (
            EnemyPassiveKind::AsAmphoreus(Passive::FlameReaverVessel),
            vec![EnemySkillPlan {
                id: "403202105".into(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Physical,
                    multiplier_bp: 30_000,
                    sp_hit_milli: 10_000,
                    on_hit: None,
                },
            }],
        ),
        _ => (
            EnemyPassiveKind::AsAmphoreus(Passive::JudgePheasant),
            vec![EnemySkillPlan {
                id: "406201001".into(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Imaginary,
                    multiplier_bp: 28_000,
                    sp_hit_milli: 10_000,
                    on_hit: None,
                },
            }],
        ),
    }
}
