//! Amphoreus summon builders (Anti-Creator, Aquila, Flame Reaver, Pollux).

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
    if let Some(built) = build_summon_7(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_9(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_10(enemy)? {
        return Ok(Some(built));
    }
    Ok(None)
}

fn build_summon_7(enemy: &OfficialEnemy) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if matches!(enemy.enemy_id.as_str(), "4032060" | "4032070") {
        // Summon-only parts of 4035010 反造物主，流溢之恨 verified against 4.7.0 MonsterTemplateConfig,
        // MonsterConfig, and MonsterSkillConfig:
        // - 4032060 被囚禁的秘所思 (IronTombCorePart_00): HPBase 1488, AttackBase 18, DefenceBase 210,
        //   SpeedBase 132, no toughness bar, no elemental res/weakness, STAT_CTRL=100%.
        // - 4032070 被操弄的逻各斯 (IronTombCorePart_01): HPBase 1488, AttackBase 18, DefenceBase 210,
        //   SpeedBase 132, no toughness bar, no elemental res/weakness, STAT_CTRL=100%.
        let catalog = catalog()?;
        let curves = catalog
            .level_curves
            .get(&1)
            .ok_or_else(|| BattleError::UnsupportedData("missing hardLevelGroup 1".into()))?;
        let curve = curves
            .get(usize::from(enemy.level.saturating_sub(1)))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} missing level curve {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let hp = scaled_u32(1488.0 * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = u64::from(scaled_u32(
            132.0 * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?);
        let ehr_bp = ratio_to_bp(curve.status_probability, "ehr", &enemy.enemy_id)?;
        let eres_bp = ratio_to_bp(curve.status_resistance, "eres", &enemy.enemy_id)?;
        let (selector, passive, skills) = build_summon_7_kit(&enemy.enemy_id);
        let kit = OfficialEnemyKit {
            enemy_id: enemy.enemy_id.clone(),
            rank_tier: 1,
            max_toughness: 0,
            weakness: [false; Element::COUNT],
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive,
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
            resist_bp: [0; Element::COUNT],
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

fn build_summon_9(enemy: &OfficialEnemy) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if matches!(
        enemy.enemy_id.as_str(),
        "4012090" | "4012091" | "4012080" | "4032020"
    ) {
        // Batch 26 synthetic summons verified against 4.7.0 MonsterTemplateConfig / MonsterConfig / MonsterSkillConfig:
        // - 4012090 百眼之梢 (Right Part): HPBase=1116, ATK=18, DEF=210, SPD=144, Stance=300 (100), Weak=[Physical, Ice, Quantum]
        // - 4012091 百眼之末 (Left Part):  HPBase=1116, ATK=18, DEF=210, SPD=144, Stance=300 (100), Weak=[Physical, Ice, Quantum]
        // - 4012080 阳雷之鸦 (Crow):       HPBase=697.5, ATK=18, DEF=210, SPD=120, Stance=180 (60), Weak=[Physical, Wind, Quantum]
        // - 4032020 残破容器 (Vessel):     HPBase=465, ATK=18, DEF=210, SPD=100, Stance=180 (60), Weak=[Ice, Thunder, Quantum]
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
        let (hp_base, spd_base, stance_base, weaknesses, passive, selector, skills) =
            build_summon_9_spec(&enemy.enemy_id);
        let hp = scaled_u32(hp_base * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = u64::from(scaled_u32(
            spd_base * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?);
        let toughness = u16::try_from(scaled_u32(
            stance_base * curve.stance_ratio / 3.0,
            "toughness",
            &enemy.enemy_id,
        )?)
        .map_err(|_| {
            BattleError::InvalidInput(format!("enemy {} toughness overflow", enemy.enemy_id))
        })?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "ehr", &enemy.enemy_id)?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "eres", &enemy.enemy_id)?;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        for (idx, is_weak) in weaknesses.iter().enumerate() {
            if *is_weak {
                resist_bp[idx] = 0;
            }
        }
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
            debuff_resist_bp: if enemy.enemy_id == "4032020" {
                vec![("STAT_CTRL".into(), 10_000)]
            } else {
                Vec::new()
            },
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

fn build_summon_10(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if enemy.enemy_id == "4012070" || enemy.enemy_id == "4012071" {
        // 4012070 / 4012071 哀悯长臂 (Monster_W4_PolluxPart_00 / 01), summoned by 4014030 玻吕刻斯.
        // Verified against MonsterTemplateConfig (4012070/4012071), MonsterConfig, MonsterSkillConfig:
        // Rank=MinionLv2, HPBase=4.65 (shared HP with Pollux), AttackBase=18, DefenceBase=210,
        // SpeedBase=144, StanceBase=90 (30 toughness), StatusResistanceBase=0.3, DebuffResist=[STAT_CTRL=50%].
        // 4012070 Weaknesses=[Thunder, Quantum, Imaginary]; 4012071 Weaknesses=[Thunder, Wind, Quantum].
        // Skill01 生者不应逃离 params=[1.5], spHit=5; Skill02 死者不应躲避 params=[1, 0.05, 0.5, 0.5], spHit=5.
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
        let hp = scaled_u32(4.65 * curve.hp_ratio, "hp", &enemy.enemy_id)?.max(1);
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
            0.3 + curve.status_resistance,
            "statusResistance",
            &enemy.enemy_id,
        )?;
        let mut weaknesses = [false; Element::COUNT];
        let mut resist_bp = [2_000_i16; Element::COUNT];
        weaknesses[Element::Thunder.index()] = true;
        weaknesses[Element::Quantum.index()] = true;
        resist_bp[Element::Thunder.index()] = 0;
        resist_bp[Element::Quantum.index()] = 0;
        if enemy.enemy_id == "4012070" {
            weaknesses[Element::Imaginary.index()] = true;
            resist_bp[Element::Imaginary.index()] = 0;
        } else {
            weaknesses[Element::Wind.index()] = true;
            resist_bp[Element::Wind.index()] = 0;
        }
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
            passive: EnemyPassiveKind::PolluxArmSharedHp { init_dr_bp: 9_000 },
            debuff_resist_bp: vec![("STAT_CTRL".into(), 5_000)],
            selector: EnemyActionSelector::Elite(EliteAiKind::PolluxArm),
            skills: build_summon_10_skills(&enemy.enemy_id),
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

fn build_summon_7_kit(
    enemy_id: &str,
) -> (EnemyActionSelector, EnemyPassiveKind, Vec<EnemySkillPlan>) {
    if enemy_id == "4032060" {
        (
            EnemyActionSelector::Elite(EliteAiKind::AntiCreatorPartMythos),
            EnemyPassiveKind::AntiCreatorPartMythos {
                ally_advance_bp: 2_000, // 403206006 param[0]=0.2
            },
            vec![
                EnemySkillPlan {
                    id: "403206001".into(), // 致狂乱: params=[3, 0.25, 0.05], spHit=10
                    action: EnemySkillAction::AntiCreatorPartAttack {
                        element: Element::Imaginary,
                        mode: 0,
                        main_multiplier_bp: 30_000,
                        adjacent_multiplier_bp: 0,
                        sp_hit_milli: 10_000,
                        hate_gain_bp: 500,
                        delay_bp: 2_500,
                        sp_drain: 0,
                    },
                },
                EnemySkillPlan {
                    id: "403206002".into(), // 亵渎的咒诅 (P1 charge, lock 1)
                    action: EnemySkillAction::AntiCreatorPartCharge {
                        is_logos: false,
                        lock_count: 1,
                    },
                },
                EnemySkillPlan {
                    id: "403206003".into(), // 徒留悲剧残响: params=[3, 0.25, 0.05], spHit=10
                    action: EnemySkillAction::AntiCreatorPartAttack {
                        element: Element::Imaginary,
                        mode: 0,
                        main_multiplier_bp: 30_000,
                        adjacent_multiplier_bp: 0,
                        sp_hit_milli: 10_000,
                        hate_gain_bp: 500,
                        delay_bp: 2_500,
                        sp_drain: 0,
                    },
                },
                EnemySkillPlan {
                    id: "403206004".into(), // 亿年苦厄燃放 (P2/3 charge, lock 2)
                    action: EnemySkillAction::AntiCreatorPartCharge {
                        is_logos: false,
                        lock_count: 2,
                    },
                },
                EnemySkillPlan {
                    id: "403206005".into(), // 永劫回归 (P2/3 recover from 重创)
                    action: EnemySkillAction::AntiCreatorPartRecover,
                },
            ],
        )
    } else {
        (
            EnemyActionSelector::Elite(EliteAiKind::AntiCreatorPartLogos),
            EnemyPassiveKind::AntiCreatorPartLogos {
                ally_energy_ratio_bp: 1_500, // 403207007 param[0]=0.15
            },
            vec![
                EnemySkillPlan {
                    id: "403207001".into(), // 敬混沌: params=[2.5, 2, 0.05], spHit=10
                    action: EnemySkillAction::AntiCreatorPartAttack {
                        element: Element::Quantum,
                        mode: 1,
                        main_multiplier_bp: 25_000,
                        adjacent_multiplier_bp: 20_000,
                        sp_hit_milli: 10_000,
                        hate_gain_bp: 500,
                        delay_bp: 0,
                        sp_drain: 0,
                    },
                },
                EnemySkillPlan {
                    id: "403207002".into(), // 痴愚的求索 (P1 charge, lock 1)
                    action: EnemySkillAction::AntiCreatorPartCharge {
                        is_logos: true,
                        lock_count: 1,
                    },
                },
                EnemySkillPlan {
                    id: "403207003".into(), // 抹除谬误虚妄: params=[2.5, 2, 0.05], spHit=10
                    action: EnemySkillAction::AntiCreatorPartAttack {
                        element: Element::Quantum,
                        mode: 1,
                        main_multiplier_bp: 25_000,
                        adjacent_multiplier_bp: 20_000,
                        sp_hit_milli: 10_000,
                        hate_gain_bp: 500,
                        delay_bp: 0,
                        sp_drain: 0,
                    },
                },
                EnemySkillPlan {
                    id: "403207004".into(), // 大破大立: params=[1, 4, 0.08], spHit=10
                    action: EnemySkillAction::AntiCreatorPartAttack {
                        element: Element::Quantum,
                        mode: 2,
                        main_multiplier_bp: 40_000,
                        adjacent_multiplier_bp: 40_000,
                        sp_hit_milli: 10_000,
                        hate_gain_bp: 800,
                        delay_bp: 0,
                        sp_drain: 1,
                    },
                },
                EnemySkillPlan {
                    id: "403207005".into(), // 一场愚者的忤逆 (P2/3 charge)
                    action: EnemySkillAction::AntiCreatorPartCharge {
                        is_logos: true,
                        lock_count: 0,
                    },
                },
                EnemySkillPlan {
                    id: "403207006".into(), // 永劫回归 (P2/3 recover from 重创)
                    action: EnemySkillAction::AntiCreatorPartRecover,
                },
            ],
        )
    }
}

fn build_summon_9_spec(
    enemy_id: &str,
) -> (
    f64,
    f64,
    f64,
    [bool; Element::COUNT],
    EnemyPassiveKind,
    EnemyActionSelector,
    Vec<EnemySkillPlan>,
) {
    match enemy_id {
        "4012090" | "4012091" => {
            let mut w = [false; Element::COUNT];
            w[Element::Physical.index()] = true;
            w[Element::Ice.index()] = true;
            w[Element::Quantum.index()] = true;
            (
                1116.0_f64,
                144.0_f64,
                300.0_f64,
                w,
                EnemyPassiveKind::AquilaPart {
                    is_right: enemy_id == "4012090",
                },
                EnemyActionSelector::Elite(EliteAiKind::AquilaPart),
                vec![EnemySkillPlan {
                    id: format!("{}01", enemy_id),
                    action: EnemySkillAction::AquilaPartIdle,
                }],
            )
        }
        "4012080" => {
            let mut w = [false; Element::COUNT];
            w[Element::Physical.index()] = true;
            w[Element::Wind.index()] = true;
            w[Element::Quantum.index()] = true;
            (
                697.5_f64,
                120.0_f64,
                180.0_f64,
                w,
                EnemyPassiveKind::AquilaSunThunderCrow {
                    temp_shift: 10,    // 401208002 param[0]=10
                    thunder_shift: 10, // 401208003
                },
                EnemyActionSelector::Elite(EliteAiKind::AquilaCrow),
                vec![EnemySkillPlan {
                    id: "401208001".into(),
                    action: EnemySkillAction::AquilaCrowAction {
                        single_bp: 25_000,    // 401208001 param[0]=2.5
                        sp_hit_milli: 10_000, // spHitBase=10
                        temp_add: 10,         // 401208002 param[0]=10
                        thunder_add: 10,      // 401208003
                    },
                }],
            )
        }
        _ => {
            // 4032020 残破容器
            let mut w = [false; Element::COUNT];
            w[Element::Ice.index()] = true;
            w[Element::Thunder.index()] = true;
            w[Element::Quantum.index()] = true;
            (
                465.0_f64,
                100.0_f64,
                180.0_f64,
                w,
                EnemyPassiveKind::FlameReaverVessel {
                    p1_death_dmg_bp: 600, // 403202003 param[1]=0.06
                    p2_death_dmg_bp: 200, // 403202004 param[1]=0.02
                },
                EnemyActionSelector::Elite(EliteAiKind::FlameReaverVessel),
                vec![EnemySkillPlan {
                    id: "403202001".into(),
                    action: EnemySkillAction::FlameReaverVesselIdle,
                }],
            )
        }
    }
}
fn build_summon_10_skills(enemy_id: &str) -> Vec<EnemySkillPlan> {
    let (s1_id, s2_id) = if enemy_id == "4012070" {
        ("401207001", "401207002")
    } else {
        ("401207101", "401207102")
    };
    vec![
        EnemySkillPlan {
            id: s1_id.into(),
            action: EnemySkillAction::PolluxArmBasic {
                multiplier_bp: 15_000,
                sp_hit_milli: 5_000,
            },
        },
        EnemySkillPlan {
            id: s2_id.into(),
            action: EnemySkillAction::PolluxArmEmpoweredBlast {
                main_multiplier_bp: 10_000,
                adjacent_multiplier_bp: 5_000,
                decay_max_hp_bp: 500,
                hp_threshold_bp: 5_000,
                sp_hit_milli: 5_000,
            },
        },
    ]
}
