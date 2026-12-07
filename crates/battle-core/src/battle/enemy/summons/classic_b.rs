//! Classic summon builders part B (Luofu twigs, Penacony, Swarm).

use crate::{
    BattleError, OfficialEnemy,
    fixture::{Element, Stats},
};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyOnHit, EnemyPassiveKind, EnemySkillAction,
    EnemySkillPlan, OfficialEnemyKit,
    catalog::{catalog, ratio_to_bp, scaled_u32, scaled_u64},
};

pub(super) fn try_build(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if let Some(built) = build_summon_5(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_6(enemy)? {
        return Ok(Some(built));
    }
    Ok(None)
}

fn build_summon_5(enemy: &OfficialEnemy) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if matches!(
        enemy.enemy_id.as_str(),
        "2002020"
            | "2002021"
            | "2022070"
            | "2022080"
            | "2022090"
            | "2022100"
            | "3021020"
            | "3021030"
            | "3021040"
            | "8032030"
    ) {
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
        let (hp_base, speed_base, stance_base): (f64, f64, f64) = match enemy.enemy_id.as_str() {
            "2002020" | "2002021" => (139.5, 100.0, 30.0), // 飞剑 (Flying Sword)
            "2022070" => (148.8, 100.0, 90.0),             // 肃风之梢
            "2022080" => (186.0, 120.0, 90.0),             // 缃叶之梢
            "2022090" => (186.0, 100.0, 90.0),             // 繁花之梢
            "2022100" => (223.2, 66.0, 120.0),             // 嘉实之梢
            "3021020" => (255.75, 100.0, 90.0),            // 「授勋」
            "3021030" => (148.8, 100.0, 90.0),             // 「枪尖」
            "3021040" => (176.7, 100.0, 90.0),             // 「盾」
            "8032030" => (46.5, 100.0, 0.0),               // 「所有或一无所有」
            _ => unreachable!(),
        };
        let hp = scaled_u32(hp_base * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            speed_base * curve.speed_ratio * 1_000_000.0,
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
        let eres_bp = ratio_to_bp(curve.status_resistance, "statusResistance", &enemy.enemy_id)?;
        let mut weaknesses = [false; Element::COUNT];
        let mut resist_bp = [2_000_i16; Element::COUNT];
        let (passive, selector, skills) =
            build_summon_5_kit(&enemy.enemy_id, &mut weaknesses, &mut resist_bp);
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

fn build_summon_6(enemy: &OfficialEnemy) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if matches!(enemy.enemy_id.as_str(), "8022012" | "3022010") {
        // Summon-only templates verified against 4.7.0 MonsterTemplateConfig, MonsterConfig, and MonsterSkillConfig:
        // - 8022012 幼蛰虫 (SamMinion): HPBase 651, AttackBase 18, DefenceBase 210, SpeedBase 132,
        //   StanceBase 180 (60 toughness), StatusResistanceBase 0.2, Weaknesses Quantum/Imaginary.
        // - 3022010 旧梦的回声 (SundayPart): HPBase 279, AttackBase 18, DefenceBase 210, SpeedBase 144,
        //   StanceBase 90 (30 toughness), StatusResistanceBase 0.1, Weaknesses Fire/Thunder/Imaginary.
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
        let (
            hp_base,
            atk_base,
            def_base,
            spd_base,
            stance_base,
            sres_base,
            weaknesses,
            passive,
            skills,
        ) = build_summon_6_spec(&enemy.enemy_id);
        let hp = scaled_u32(hp_base * curve.hp_ratio, "hp", &enemy.enemy_id)?;
        let attack = scaled_u32(atk_base * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(def_base * curve.defense_ratio, "defense", &enemy.enemy_id)?;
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
        let eres_bp = ratio_to_bp(sres_base + curve.status_resistance, "eres", &enemy.enemy_id)?;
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

fn build_summon_5_kit(
    enemy_id: &str,
    weaknesses: &mut [bool; Element::COUNT],
    resist_bp: &mut [i16; Element::COUNT],
) -> (EnemyPassiveKind, EnemyActionSelector, Vec<EnemySkillPlan>) {
    match enemy_id {
        "2002020" | "2002021" | "2022070" | "2022080" | "2022090" | "2022100" => {
            build_summon_5_luofu_kit(enemy_id, weaknesses, resist_bp)
        }
        _ => build_summon_5_penacony_kit(enemy_id, weaknesses, resist_bp),
    }
}

fn build_summon_5_luofu_kit(
    enemy_id: &str,
    weaknesses: &mut [bool; Element::COUNT],
    resist_bp: &mut [i16; Element::COUNT],
) -> (EnemyPassiveKind, EnemyActionSelector, Vec<EnemySkillPlan>) {
    match enemy_id {
        "2002020" | "2002021" => {
            // Hidden single weakness (Wind/Thunder/Imaginary) is assigned dynamically on summon.
            // 40% Ice RES, 20% Physical/Fire/Quantum RES, 0% Thunder/Wind/Imaginary RES.
            resist_bp[Element::Ice.index()] = 4_000;
            resist_bp[Element::Thunder.index()] = 0;
            resist_bp[Element::Wind.index()] = 0;
            resist_bp[Element::Imaginary.index()] = 0;
            (
                EnemyPassiveKind::YanqingFlyingSword,
                EnemyActionSelector::Sequence(vec![0]),
                vec![EnemySkillPlan {
                    id: if enemy_id == "2002020" {
                        "200202001".into()
                    } else {
                        "200202101".into()
                    },
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Ice,
                        multiplier_bp: 24_000, // params=[2.4, 1, 1, 1.2]
                        sp_hit_milli: 10_000,  // spHitBase=10
                        on_hit: None,
                    },
                }],
            )
        }
        "2022070" => {
            // 肃风之梢: Weak=[Ice, Quantum, Imaginary], Skill01 200% Wind Single + 100% Outrage 2t, spHit=15.
            for elem in [Element::Ice, Element::Quantum, Element::Imaginary] {
                weaknesses[elem.index()] = true;
                resist_bp[elem.index()] = 0;
            }
            (
                EnemyPassiveKind::None,
                EnemyActionSelector::Sequence(vec![0]),
                vec![EnemySkillPlan {
                    id: "202207001".into(),
                    action: EnemySkillAction::SingleAttack {
                        element: Element::Wind,
                        multiplier_bp: 20_000, // params=[2.0, 2]
                        sp_hit_milli: 15_000,  // spHitBase=15
                        on_hit: Some(EnemyOnHit::Outrage {
                            base_chance_bp: 10_000,
                            turns: 2,
                        }),
                    },
                }],
            )
        }
        "2022080" => {
            // 缃叶之梢: Weak=[Fire, Quantum], Skill01 +20% ATK 2t, Skill02 Counter stance, Skill03 250% Thunder Single (spHit=10).
            for elem in [Element::Fire, Element::Quantum] {
                weaknesses[elem.index()] = true;
                resist_bp[elem.index()] = 0;
            }
            (
                EnemyPassiveKind::XuanluYellowTwigCounter {
                    counter_multiplier_bp: 25_000,
                    counter_sp_hit_milli: 10_000,
                },
                EnemyActionSelector::Elite(EliteAiKind::XuanluYellowTwig),
                vec![
                    EnemySkillPlan {
                        id: "202208001".into(),
                        action: EnemySkillAction::XuanluYellowTwigBuff {
                            attack_bp: 2_000, // params=[0.2, 2]
                            turns: 2,
                        },
                    },
                    EnemySkillPlan {
                        id: "202208002".into(),
                        action: EnemySkillAction::XuanluYellowTwigCounter,
                    },
                    EnemySkillPlan {
                        id: "202208003".into(),
                        action: EnemySkillAction::SingleAttack {
                            element: Element::Thunder,
                            multiplier_bp: 25_000, // params=[2.5]
                            sp_hit_milli: 10_000,  // spHitBase=10
                            on_hit: None,
                        },
                    },
                ],
            )
        }
        "2022090" => {
            // 繁花之梢: Weak=[Ice, Imaginary], Skill01 Heal all enemies by 25% Max HP.
            for elem in [Element::Ice, Element::Imaginary] {
                weaknesses[elem.index()] = true;
                resist_bp[elem.index()] = 0;
            }
            (
                EnemyPassiveKind::None,
                EnemyActionSelector::Sequence(vec![0]),
                vec![EnemySkillPlan {
                    id: "202209001".into(),
                    action: EnemySkillAction::HealAllEnemies {
                        max_hp_ratio_bp: 2_500, // params=[0.25]
                    },
                }],
            )
        }
        "2022100" => {
            // 嘉实之梢: Weak=[Fire, Quantum, Imaginary], Skill01 1st fruit, Skill02 2nd fruit -> Ebon Deer Ultra + 100% AA.
            for elem in [Element::Fire, Element::Quantum, Element::Imaginary] {
                weaknesses[elem.index()] = true;
                resist_bp[elem.index()] = 0;
            }
            (
                EnemyPassiveKind::None,
                EnemyActionSelector::Elite(EliteAiKind::XuanluFruitTwig),
                vec![
                    EnemySkillPlan {
                        id: "202210001".into(),
                        action: EnemySkillAction::XuanluFruitTwigGrow { is_final: false },
                    },
                    EnemySkillPlan {
                        id: "202210002".into(),
                        action: EnemySkillAction::XuanluFruitTwigGrow { is_final: true },
                    },
                ],
            )
        }
        _ => unreachable!(),
    }
}

fn build_summon_5_penacony_kit(
    enemy_id: &str,
    weaknesses: &mut [bool; Element::COUNT],
    resist_bp: &mut [i16; Element::COUNT],
) -> (EnemyPassiveKind, EnemyActionSelector, Vec<EnemySkillPlan>) {
    match enemy_id {
        "3021020" => {
            // 「授勋」: Weak=[Physical, Ice], Skill01 血色女皇授勋 (+12% DMG to Argenti, 1/2 stacks),
            // Passive 颠仆的星花阶石 (+20% DMG to killer, 1/2 stacks).
            for elem in [Element::Physical, Element::Ice] {
                weaknesses[elem.index()] = true;
                resist_bp[elem.index()] = 0;
            }
            (
                EnemyPassiveKind::ArgentiHonoredStatue {
                    deathrattle_dmg_bp: 2_000, // 302102002 params=[0.2, 1, 2, 3]
                    normal_stacks: 1,
                    soulfreed_stacks: 2,
                },
                EnemyActionSelector::Sequence(vec![0]),
                vec![EnemySkillPlan {
                    id: "302102001".into(),
                    action: EnemySkillAction::ArgentiHonoredBuff {
                        dmg_per_stack_bp: 1_200, // 302102001 params=[0.12, 1, 2, 3]
                        normal_stacks: 1,
                        soulfreed_stacks: 2,
                    },
                }],
            )
        }
        "3021030" => {
            // 「枪尖」: Weak=[Physical, Fire], Skill01 纯美骑士之踵 (240%/400% Physical AoE, SP 10),
            // Passive 已死命运风情 (60%/80% own Max HP Physical + 10/20 Toughness to all enemies).
            for elem in [Element::Physical, Element::Fire] {
                weaknesses[elem.index()] = true;
                resist_bp[elem.index()] = 0;
            }
            (
                EnemyPassiveKind::ArgentiSpeartipStatue {
                    normal_max_hp_ratio_bp: 6_000, // 302103002 params=[0.6, 30, 0.8, 60]
                    normal_toughness: 10,
                    soulfreed_max_hp_ratio_bp: 8_000,
                    soulfreed_toughness: 20,
                },
                EnemyActionSelector::Sequence(vec![0]),
                vec![EnemySkillPlan {
                    id: "302103001".into(),
                    action: EnemySkillAction::ArgentiSpeartipAttack {
                        normal_multiplier_bp: 24_000,    // 302103001 params=[2.4, 4]
                        soulfreed_multiplier_bp: 40_000, // Soulfreed
                        sp_hit_milli: 10_000,            // spHitBase=10
                    },
                }],
            )
        }
        "3021040" => {
            // 「盾」: Weak=[Physical, Thunder], Skill01 捍卫的冕旒 (Barrier to Argenti / all enemies),
            // Passive 飞速欲念摹本 (Barrier to killer / all allies).
            for elem in [Element::Physical, Element::Thunder] {
                weaknesses[elem.index()] = true;
                resist_bp[elem.index()] = 0;
            }
            (
                EnemyPassiveKind::ArgentiShieldStatue,
                EnemyActionSelector::Sequence(vec![0]),
                vec![EnemySkillPlan {
                    id: "302104001".into(),
                    action: EnemySkillAction::ArgentiShieldBarrier,
                }],
            )
        }
        "8032030" => {
            // 「所有或一无所有」: 0 toughness, 0% RES, takes 0 damage, suspended turn, rolls 1..=6 when attacked.
            *resist_bp = [0; Element::COUNT];
            (
                EnemyPassiveKind::AventurineDice,
                EnemyActionSelector::Sequence(Vec::new()),
                Vec::new(),
            )
        }
        _ => unreachable!(),
    }
}

fn build_summon_6_spec(
    enemy_id: &str,
) -> (
    f64,
    f64,
    f64,
    f64,
    f64,
    f64,
    [bool; Element::COUNT],
    EnemyPassiveKind,
    Vec<EnemySkillPlan>,
) {
    if enemy_id == "8022012" {
        let mut w = [false; Element::COUNT];
        w[Element::Quantum.index()] = true;
        w[Element::Imaginary.index()] = true;
        (
            651.0_f64,
            18.0_f64,
            210.0_f64,
            132.0_f64,
            180.0_f64,
            0.2_f64,
            w,
            EnemyPassiveKind::SamJuvenileSting {
                element: Element::Wind,
                caster_max_hp_ratio_bp: 1_500, // 802201204 param[0]=0.15
                toughness: 10,                 // 802201204 param[5]=30 / 3
                vuln_stacks_added: 1,          // 802201204 param[1]=1
                vuln_per_stack_bp: 1_000,      // 802201204 param[2]=0.1
                vuln_max_stacks: 10,           // 802201204 param[4]=10
                vuln_turns: 3,                 // 802201204 param[3]=3
                split_delay_ratio_bp: 5_000,
            },
            vec![EnemySkillPlan {
                id: "802201201".into(),
                action: EnemySkillAction::SamStingAttack {
                    element: Element::Wind,
                    multiplier_bp: 20_000, // 802201201 param[0]=2.0
                    sp_hit_milli: 10_000,  // spHitBase=10
                    wind_shear_bp: 5_000,  // param[2]=0.5
                    wind_shear_turns: 3,   // param[3]=3
                },
            }],
        )
    } else {
        let mut w = [false; Element::COUNT];
        w[Element::Fire.index()] = true;
        w[Element::Thunder.index()] = true;
        w[Element::Imaginary.index()] = true;
        (
            279.0_f64,
            18.0_f64,
            210.0_f64,
            144.0_f64,
            90.0_f64,
            0.1_f64,
            w,
            EnemyPassiveKind::SundayEchoSharedHp {
                break_delay_bp: 5_000,
            },
            vec![EnemySkillPlan {
                id: "302201001".into(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Imaginary,
                    multiplier_bp: 30_000, // 302201001 param[0]=3.0
                    sp_hit_milli: 10_000,  // spHitBase=10
                    on_hit: Some(EnemyOnHit::ActionDelay {
                        delay_bp: 500,
                        base_chance_bp: 10_000,
                    }), // param[1]=0.05
                },
            }],
        )
    }
}
