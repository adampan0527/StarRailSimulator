//! Classic summon builders part A (Luofu, Jarilo, Penacony).

use crate::{
    BattleError, OfficialEnemy,
    fixture::{Element, Stats},
};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyDotScale, EnemyOnHit, EnemyPassiveKind,
    EnemySkillAction, EnemySkillPlan, OfficialEnemyKit,
    catalog::{catalog, rank_tier_for, ratio_to_bp, resolve_enemy_stats, scaled_u32, scaled_u64},
};

pub(super) fn try_build(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if let Some(built) = build_summon_0(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_3(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_4(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_8(enemy)? {
        return Ok(Some(built));
    }
    Ok(None)
}

fn build_summon_0(enemy: &OfficialEnemy) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if enemy.enemy_id == "2022051" {
        // 2022051 狈影 (Shadow Jackhyena): summon-only template of 2022050 丰饶灵兽•奎木.
        // Verified against MonsterTemplateConfig (2022051), MonsterConfig (M:781), and MonsterSkillConfig (202205101):
        // identical HP/ATK/DEF/SPD/Resist/Weaknesses to 2022050, StanceBase=60 (20 toughness),
        // Sequence([Skill01 狼餐: 200% Thunder Single, SP 10, 100% Shock 150% ATK 3t]), cannot re-summon.
        let catalog = catalog()?;
        let raw = catalog
            .enemies
            .get("2022050")
            .ok_or_else(|| BattleError::UnsupportedData("enemy 2022050".into()))?;
        let mut resolved = resolve_enemy_stats(catalog, raw, enemy.level)?;
        let curves = catalog
            .level_curves
            .get(&raw.combat_stats.hard_level_group)
            .ok_or_else(|| {
                BattleError::UnsupportedData("enemy 2022051 missing hardLevelGroup".into())
            })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 2022051 missing level curve {}",
                    enemy.level
                ))
            })?;
        let toughness_raw = 60.0 * raw.combat_stats.stance_modify_ratio * curve.stance_ratio / 3.0;
        resolved.max_toughness = u16::try_from(scaled_u32(toughness_raw, "toughness", "2022051")?)
            .map_err(|_| BattleError::InvalidInput("enemy 2022051 toughness overflow".into()))?;
        let s1 = raw
            .skills
            .iter()
            .find(|skill| skill.id == "202205001")
            .ok_or_else(|| {
                BattleError::InvalidInput("enemy 2022050 missing skill 202205001".into())
            })?;
        let mult_bp = ratio_to_bp(*s1.params.first().unwrap_or(&2.0), "skillParam", "2022051")?;
        let shock_bp = u16::try_from(ratio_to_bp(
            *s1.params.get(1).unwrap_or(&1.5),
            "skillParam",
            "2022051",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 2022051 shock overflow".into()))?;
        let shock_turns = scaled_u32(*s1.params.get(2).unwrap_or(&3.0), "turns", "2022051")?;
        let sp_milli = scaled_u32(
            s1.sp_hit_base.unwrap_or(10.0) * 1_000.0,
            "spHitBase",
            "2022051",
        )?;
        let kit = OfficialEnemyKit {
            enemy_id: "2022051".into(),
            rank_tier: rank_tier_for(&raw.rank),
            max_toughness: resolved.max_toughness,
            weakness: resolved.weaknesses,
            initial_delay_ratio_bp: resolved.initial_delay_ratio_bp,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::None,
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Sequence(vec![0]),
            skills: vec![EnemySkillPlan {
                id: "202205101".into(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Thunder,
                    multiplier_bp: mult_bp,
                    sp_hit_milli: sp_milli,
                    on_hit: Some(EnemyOnHit::Dot {
                        element: Element::Thunder,
                        scale: EnemyDotScale::Attack(shock_bp),
                        base_chance_bp: 10_000,
                        turns: shock_turns,
                    }),
                },
            }],
        };
        let stats = Stats {
            level: resolved.level,
            hp: resolved.hp,
            base_hp: resolved.hp,
            attack: resolved.attack,
            base_attack: resolved.attack,
            defense: resolved.defense,
            base_defense: resolved.defense,
            base_aggro: 100,
            base_speed_micros: resolved.speed_micros,
            flat_speed_micros: 0,
            resist_bp: resolved.resist_bp,
            crit_rate_bp: 0,
            crit_damage_bp: 0,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            effect_hit_rate_bp: resolved.effect_hit_rate_bp,
            effect_resistance_bp: resolved.effect_resistance_bp,
            energy_regeneration_bp: 0,
        };
        return Ok(Some((kit, stats)));
    }
    Ok(None)
}

fn build_summon_3(enemy: &OfficialEnemy) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if enemy.enemy_id == "1002011" || enemy.enemy_id == "1002012" {
        // 1002011 / 1002012 冰锋 (Ice Edge), summoned by 1004010 可可利亚.
        // Verified against MonsterTemplateConfig (1002011/1002012), MonsterConfig, and MonsterSkillConfig (100201101/100201201):
        // Rank=MinionLv2 (普通), HPBase=69.75, AttackBase=18, DefenceBase=210, SpeedBase=100, StanceBase=60 (20 toughness),
        // StatusResistanceBase=0.2, DebuffResist=[STAT_CTRL_Frozen=100%].
        // 1002011 Weaknesses=[Fire, Thunder]; 1002012 Weaknesses=[Fire, Quantum]; 20% RES to other 5 elements.
        // Skill04 冰风: 200% Ice AoE, SP 10.
        let is_first = enemy.enemy_id == "1002011";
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
            100.0 * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness = u16::try_from(scaled_u32(
            60.0 * curve.stance_ratio / 3.0,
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
            passive: EnemyPassiveKind::None,
            debuff_resist_bp: vec![("STAT_CTRL_Frozen".into(), 10_000)],
            selector: EnemyActionSelector::Sequence(vec![0]),
            skills: vec![EnemySkillPlan {
                id: if is_first { "100201101" } else { "100201201" }.into(),
                action: EnemySkillAction::AllAttack {
                    element: Element::Ice,
                    multiplier_bp: 20_000, // params=[2.0]
                    sp_hit_milli: 10_000,  // spHitBase=10
                    on_hit: None,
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

fn build_summon_4(enemy: &OfficialEnemy) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if enemy.enemy_id == "1012040" {
        // 1012040 辅助机械臂单元 (Monster_W1_SvarogPart_00), summoned by 1014010 史瓦罗.
        // Verified against MonsterTemplateConfig (1012040), MonsterConfig, MonsterSkillConfig (101204003..101204007),
        // Monster_W1_SvarogPart_00_AI.json, and Monster_W1_SvarogPart_00_Ability.json:
        // Rank=MinionLv2 (普通), HPBase=325.5, AttackBase=18, DefenceBase=210, SpeedBase=100, StanceBase=90 (30 toughness),
        // StatusResistanceBase=0.1, DebuffResist=[STAT_CTRL=50%], Weaknesses=[Thunder, Wind, Quantum], 20% RES to others.
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData("enemy 1012040 missing hardLevelGroup 1".into())
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 1012040 missing level curve {}",
                    enemy.level
                ))
            })?;
        let hp = scaled_u32(325.5 * curve.hp_ratio, "hp", "1012040")?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", "1012040")?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", "1012040")?;
        let speed_micros = scaled_u64(100.0 * curve.speed_ratio * 1_000_000.0, "speed", "1012040")?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            "1012040",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 1012040 toughness overflow".into()))?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "statusProbability", "1012040")?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "statusResistance", "1012040")?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Thunder.index()] = true;
        weaknesses[Element::Wind.index()] = true;
        weaknesses[Element::Quantum.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Thunder.index()] = 0;
        resist_bp[Element::Wind.index()] = 0;
        resist_bp[Element::Quantum.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: "1012040".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::SvarogRobotArm,
            debuff_resist_bp: vec![("STAT_CTRL".into(), 5_000)],
            selector: EnemyActionSelector::Elite(EliteAiKind::SvarogArm),
            skills: vec![
                EnemySkillPlan {
                    id: "101204003".into(),
                    action: EnemySkillAction::SvarogArmWait,
                },
                EnemySkillPlan {
                    id: "101204004".into(),
                    action: EnemySkillAction::SvarogArmCapture {
                        max_hp_ratio_bp: 5_000, // params=[0.5]
                        sp_hit_milli: 10_000,   // spHitBase=10
                    },
                },
                EnemySkillPlan {
                    id: "101204005".into(),
                    action: EnemySkillAction::SvarogArmSqueeze {
                        max_hp_ratio_bp: 5_000, // uses Skill03 param[0]=0.5
                        sp_hit_milli: 10_000,   // spHitBase=10
                    },
                },
                EnemySkillPlan {
                    id: "101204006".into(),
                    action: EnemySkillAction::SvarogArmSelfDestruct {
                        element: Element::Physical,
                        multiplier_bp: 150_000, // params=[15.0]
                        sp_hit_milli: 25_000,   // spHitBase=25
                    },
                },
                EnemySkillPlan {
                    id: "101204007".into(),
                    action: EnemySkillAction::SvarogArmOverload,
                },
            ],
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

fn build_summon_8(enemy: &OfficialEnemy) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if enemy.enemy_id == "3012030" {
        // 3012030 永眠墓碣 (Monster_W3_DeathPart_00), summoned by 3014020 忆域迷因「何物朝向死亡」.
        // Verified against MonsterTemplateConfig (3012030), MonsterConfig, MonsterSkillConfig (301203001..301203003):
        // Rank=MinionLv2 (普通), HPBase=186, AttackBase=18, DefenceBase=210, SpeedBase=200, StanceBase=90 (30 toughness),
        // StatusResistanceBase=0.1, Weaknesses=[Fire, Wind, Imaginary], 20% RES to others,
        // DebuffResist=[STAT_CTRL_Frozen=100%, STAT_Entangle=100%], fixed 5 HP pips (301203003 param[0]=5),
        // releases captive with +50% Max HP & 300 Energy (301402005 params=[0.5, 300]).
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData("enemy 3012030 missing hardLevelGroup 1".into())
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 3012030 missing level curve {}",
                    enemy.level
                ))
            })?;
        let hp = scaled_u32(186.0 * curve.hp_ratio, "hp", "3012030")?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", "3012030")?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", "3012030")?;
        let speed_micros = scaled_u64(200.0 * curve.speed_ratio * 1_000_000.0, "speed", "3012030")?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            "3012030",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 3012030 toughness overflow".into()))?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "statusProbability", "3012030")?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "statusResistance", "3012030")?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Fire.index()] = true;
        weaknesses[Element::Wind.index()] = true;
        weaknesses[Element::Imaginary.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Fire.index()] = 0;
        resist_bp[Element::Wind.index()] = 0;
        resist_bp[Element::Imaginary.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: "3012030".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::DeathTomb {
                max_pips: 5,
                rescue_hp_ratio_bp: 5_000,
                rescue_energy_milli: 300_000,
            },
            debuff_resist_bp: vec![
                ("STAT_CTRL_Frozen".into(), 10_000),
                ("STAT_Entangle".into(), 10_000),
            ],
            selector: EnemyActionSelector::Elite(EliteAiKind::DeathTomb),
            skills: vec![EnemySkillPlan {
                id: "301203002".into(),
                action: EnemySkillAction::DeathTombIdle,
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
