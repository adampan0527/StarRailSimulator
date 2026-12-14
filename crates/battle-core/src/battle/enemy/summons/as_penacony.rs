//! Apocalyptic Shadow Penacony boss summon builders.
//! Covers Banacademic staff (3002022/3002012/3003015/3002042), Argenti AS statues
//! (3021022/3021032/3021042), Sunday AS echoes (3022011), and Aventurine AS dice (8032033/8032034).

use crate::{
    BattleError, OfficialEnemy,
    fixture::{Element, Stats},
};

use super::super::{
    EnemyActionSelector, EnemyPassiveKind, EnemySkillAction, EnemySkillPlan, OfficialEnemyKit,
    apocalyptic_shadow::penacony::{Passive, Skill, skill_action},
    catalog::{catalog, ratio_to_bp, scaled_u32, scaled_u64},
};

struct SummonRow {
    hp_base: f64,
    atk_base: f64,
    spd_base: f64,
    stance_base: f64,
    res_bp: i16,
    weaknesses: &'static [Element],
    rank_tier: u8,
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
        rank_tier: row.rank_tier,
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
        "3002022" => SummonRow {
            hp_base: 1395.0,
            atk_base: 18.0,
            spd_base: 160.0,
            stance_base: 360.0,
            res_bp: 4_000,
            weaknesses: &[Fire, Thunder, Imaginary],
            rank_tier: 1,
        },
        "3002012" => SummonRow {
            hp_base: 1395.0,
            atk_base: 18.0,
            spd_base: 110.0,
            stance_base: 450.0,
            res_bp: 4_000,
            weaknesses: &[Ice, Thunder, Imaginary],
            rank_tier: 1,
        },
        "3003015" => SummonRow {
            hp_base: 13950.0,
            atk_base: 18.0,
            spd_base: 120.0,
            stance_base: 900.0,
            res_bp: 4_000,
            weaknesses: &[Fire, Ice, Thunder, Imaginary],
            rank_tier: 2,
        },
        "3002042" => SummonRow {
            hp_base: 1395.0,
            atk_base: 18.0,
            spd_base: 100.0,
            stance_base: 270.0,
            res_bp: 4_000,
            weaknesses: &[Fire, Ice, Thunder, Imaginary],
            rank_tier: 1,
        },
        "3021022" => SummonRow {
            hp_base: 372.0,
            atk_base: 18.0,
            spd_base: 90.0,
            stance_base: 90.0,
            res_bp: 2_000,
            weaknesses: &[Physical, Fire, Ice, Imaginary],
            rank_tier: 1,
        },
        "3021032" => SummonRow {
            hp_base: 348.75,
            atk_base: 18.0,
            spd_base: 100.0,
            stance_base: 90.0,
            res_bp: 2_000,
            weaknesses: &[Physical, Fire, Imaginary],
            rank_tier: 1,
        },
        "3021042" => SummonRow {
            hp_base: 418.5,
            atk_base: 18.0,
            spd_base: 90.0,
            stance_base: 90.0,
            res_bp: 2_000,
            weaknesses: &[],
            rank_tier: 1,
        },
        "3022011" => SummonRow {
            hp_base: 465.0,
            atk_base: 18.0,
            spd_base: 120.0,
            stance_base: 90.0,
            res_bp: 4_000,
            weaknesses: &[Fire, Thunder, Quantum, Imaginary],
            rank_tier: 1,
        },
        "8032033" => SummonRow {
            hp_base: 232.5,
            atk_base: 18.0,
            spd_base: 100.0,
            stance_base: 90.0,
            res_bp: 2_000,
            weaknesses: &[Physical, Ice, Thunder, Wind],
            rank_tier: 1,
        },
        "8032034" => SummonRow {
            hp_base: 232.5,
            atk_base: 18.0,
            spd_base: 60.0,
            stance_base: 90.0,
            res_bp: 2_000,
            weaknesses: &[Physical, Ice, Thunder, Wind],
            rank_tier: 1,
        },
        _ => return None,
    })
}

fn summon_kit(id: &str) -> (EnemyPassiveKind, Vec<EnemySkillPlan>) {
    if let Some(kit) = banacademic_kit(id) {
        return kit;
    }
    argenti_sunday_aven_kit(id)
}

fn banacademic_kit(id: &str) -> Option<(EnemyPassiveKind, Vec<EnemySkillPlan>)> {
    let (kind, threshold, reward, skill_id, mult, adj, sp, param) = match id {
        "3002022" => (0, 4, 2, "300202202", 20_000, 0, 10_000, 1),
        "3002012" => (1, 5, 2_000, "300201202", 10_000, 0, 0, 5_000),
        "3003015" => (2, 8, 1_000, "300301501", 15_000, 10_000, 10_000, 8_000),
        "3002042" => (3, 3, 2_000, "300204202", 30_000, 0, 10_000, 5_000),
        _ => return None,
    };
    Some((
        EnemyPassiveKind::AsPenacony(Passive::BanacademicStaff {
            staff_kind: kind,
            hit_threshold: threshold,
            reward_param_bp: reward,
        }),
        vec![EnemySkillPlan {
            id: skill_id.into(),
            action: skill_action(Skill::BanacademicStaffAction {
                staff_kind: kind,
                multiplier_bp: mult,
                adjacent_bp: adj,
                sp_hit_milli: sp,
                param_bp: param,
            }),
        }],
    ))
}

fn argenti_sunday_aven_kit(id: &str) -> (EnemyPassiveKind, Vec<EnemySkillPlan>) {
    match id {
        "3021022" => (
            EnemyPassiveKind::AsPenacony(Passive::ArgentiStatue {
                statue_kind: 3,
                death_param_bp: 2_500,
                death_toughness: 0,
            }),
            vec![EnemySkillPlan {
                id: "302102201".into(),
                action: skill_action(Skill::ArgentiStatueAction {
                    statue_kind: 3,
                    normal_bp: 600,
                    soulfreed_bp: 1_200,
                    sp_hit_milli: 0,
                }),
            }],
        ),
        "3021032" => (
            EnemyPassiveKind::AsPenacony(Passive::ArgentiStatue {
                statue_kind: 1,
                death_param_bp: 4_000,
                death_toughness: 60,
            }),
            vec![EnemySkillPlan {
                id: "302103201".into(),
                action: skill_action(Skill::ArgentiStatueAction {
                    statue_kind: 1,
                    normal_bp: 12_000,
                    soulfreed_bp: 25_000,
                    sp_hit_milli: 10_000,
                }),
            }],
        ),
        "3021042" => (
            EnemyPassiveKind::AsPenacony(Passive::ArgentiStatue {
                statue_kind: 2,
                death_param_bp: 1_000,
                death_toughness: 0,
            }),
            vec![EnemySkillPlan {
                id: "302104201".into(),
                action: skill_action(Skill::ArgentiStatueAction {
                    statue_kind: 2,
                    normal_bp: 1_500,
                    soulfreed_bp: 2_500,
                    sp_hit_milli: 0,
                }),
            }],
        ),
        "3022011" => (
            EnemyPassiveKind::AsPenacony(Passive::SundayEcho {
                break_boss_toughness: 120,
            }),
            vec![EnemySkillPlan {
                id: "302201101".into(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Imaginary,
                    multiplier_bp: 25_000,
                    sp_hit_milli: 10_000,
                    on_hit: Some(super::super::EnemyOnHit::ActionDelay {
                        base_chance_bp: 10_000,
                        delay_bp: 500,
                    }),
                },
            }],
        ),
        "8032033" => (
            EnemyPassiveKind::AsPenacony(Passive::AventurineDice {
                double_luck: false,
                death_boss_toughness: 60,
                death_boss_hp_bp: 300,
            }),
            Vec::new(),
        ),
        _ => (
            EnemyPassiveKind::AsPenacony(Passive::AventurineDice {
                double_luck: true,
                death_boss_toughness: 60,
                death_boss_hp_bp: 300,
            }),
            vec![EnemySkillPlan {
                id: "803203401".into(),
                action: skill_action(Skill::AventurineDoubleLuckDepart),
            }],
        ),
    }
}
