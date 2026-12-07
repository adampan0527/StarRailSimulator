//! Erxiang summon builders (SparkleCon, PomPomKing, EvilLotus, Apoli, elites).

use crate::{
    BattleError, OfficialEnemy,
    fixture::{Element, Stats},
};

use super::super::{
    EliteAiKind, EnemyActionSelector, EnemyDebuffKind, EnemyOnHit, EnemyPassiveKind,
    EnemySkillAction, EnemySkillPlan, OfficialEnemyKit, build_official_enemy,
    catalog::{catalog, ratio_to_bp, scaled_u32, scaled_u64},
};

pub(super) fn try_build(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if let Some(built) = build_summon_1(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_2(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_11(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_12(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_13(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_14(enemy)? {
        return Ok(Some(built));
    }
    if let Some(built) = build_summon_15(enemy)? {
        return Ok(Some(built));
    }
    Ok(None)
}

fn build_summon_1(enemy: &OfficialEnemy) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if enemy.enemy_id == "5023011" || enemy.enemy_id == "5023012" {
        // 5023011 乐变化天人•始 (LV2 Middle, HPBase=488.25) & 5023012 乐变化天人•终 (LV3 Small, HPBase=418.5).
        // Verified against MonsterTemplateConfig (5023011/5023012) & Monster_XP_Elite02_03_Ability.json:
        // identical ATK/DEF/SPD/Stance/Resist/Weaknesses & skills to 5023010, with stage=2 (splits into 2x 5023012 + 5 Punchline)
        // or stage=3 (no further split).
        let is_middle = enemy.enemy_id == "5023011";
        let hp_base = if is_middle { 488.25 } else { 418.5 };
        let base_input = OfficialEnemy {
            unit_id: enemy.unit_id.clone(),
            enemy_id: "5023010".into(),
            level: enemy.level,
        };
        let (mut kit, mut stats) = build_official_enemy(&base_input)?;
        let catalog = catalog()?;
        let raw = catalog
            .enemies
            .get("5023010")
            .ok_or_else(|| BattleError::UnsupportedData("enemy 5023010".into()))?;
        let curves = catalog
            .level_curves
            .get(&raw.combat_stats.hard_level_group)
            .ok_or_else(|| {
                BattleError::UnsupportedData("enemy 5023011 missing hardLevelGroup".into())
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
        let hp = scaled_u32(
            hp_base
                * raw.combat_stats.hp_modify_ratio
                * raw.combat_stats.hp_elite_ratio
                * curve.hp_ratio,
            "hp",
            &enemy.enemy_id,
        )?;
        stats.hp = hp;
        stats.base_hp = hp;
        kit.enemy_id = enemy.enemy_id.clone();
        kit.starts_dormant = true;
        kit.summon_specs.clear();
        if let EnemyPassiveKind::XpEliteSplit { stage, .. } = &mut kit.passive {
            *stage = if is_middle { 2 } else { 3 };
        }
        return Ok(Some((kit, stats)));
    }
    Ok(None)
}

fn build_summon_2(enemy: &OfficialEnemy) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if enemy.enemy_id == "8032040" {
        // 8032040 千星戍卫 (Monster_W5_Guardian_00), summoned by 8033020 「灯塔」.
        // Verified against MonsterTemplateConfig (8032040), MonsterConfig (8032040), and MonsterSkillConfig (803204001..803204003):
        // Rank=MinionLv2 (普通), HPBase=139.5, AttackBase=18, DefenceBase=210, SpeedBase=110, StanceBase=90 (30 toughness),
        // StatusResistanceBase=0.1, Weaknesses=[Wind, Quantum], 20% RES to other 5 elements.
        // Skill01 何物从天而降？: 150% Physical Single, SP 5.
        // Skill02 正义！正义！正义！: 200% Physical Single, SP 10.
        // SkillP01 不屈的，无情的: After Skill01, enters 正义执行; if already in 正义执行, immediately casts Skill02 on same target.
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData("enemy 8032040 missing hardLevelGroup 1".into())
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 8032040 missing level curve {}",
                    enemy.level
                ))
            })?;
        let hp = scaled_u32(139.5 * curve.hp_ratio, "hp", "8032040")?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", "8032040")?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", "8032040")?;
        let speed_micros = scaled_u64(110.0 * curve.speed_ratio * 1_000_000.0, "speed", "8032040")?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            "8032040",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 8032040 toughness overflow".into()))?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "statusProbability", "8032040")?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "statusResistance", "8032040")?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Wind.index()] = true;
        weaknesses[Element::Quantum.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Wind.index()] = 0;
        resist_bp[Element::Quantum.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: "8032040".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::W5GuardianJustice {
                followup_multiplier_bp: 20_000, // 803204002 params=[2.0]
                followup_sp_hit_milli: 10_000,  // 803204002 spHitBase=10
            },
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Elite(EliteAiKind::W5Guardian),
            skills: vec![EnemySkillPlan {
                id: "803204001".into(),
                action: EnemySkillAction::W5GuardianStrike {
                    element: Element::Physical,
                    multiplier_bp: 15_000, // 803204001 params=[1.5]
                    sp_hit_milli: 5_000,   // 803204001 spHitBase=5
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

fn build_summon_11(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if enemy.enemy_id == "5032010" {
        // 5032010 狂兽的胚芽 (Monster_W5_Witch_00), summoned by 5034010 堕神之血•亚婆离.
        // Verified against MonsterTemplateConfig (5032010), MonsterConfig (503201002), MonsterSkillConfig (503201001..503201002):
        // Rank=MinionLv2, HPBase=279, AttackBase=18, DefenceBase=210, SpeedBase=132, StanceBase=90 (30 toughness),
        // StatusResistanceBase=0.1, Weaknesses=[Fire, Wind, Imaginary], 20% RES to [Physical, Ice, Thunder, Quantum].
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData("enemy 5032010 missing hardLevelGroup 1".into())
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 5032010 missing level curve {}",
                    enemy.level
                ))
            })?;
        let hp = scaled_u32(279.0 * curve.hp_ratio, "hp", "5032010")?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", "5032010")?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", "5032010")?;
        let speed_micros = scaled_u64(132.0 * curve.speed_ratio * 1_000_000.0, "speed", "5032010")?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            "5032010",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 5032010 toughness overflow".into()))?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "statusProbability", "5032010")?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "statusResistance", "5032010")?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Fire.index()] = true;
        weaknesses[Element::Wind.index()] = true;
        weaknesses[Element::Imaginary.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Fire.index()] = 0;
        resist_bp[Element::Wind.index()] = 0;
        resist_bp[Element::Imaginary.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: "5032010".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::ApoliSprout {
                decay_threshold: 3,
                phantom_turns: 2,
                hp_drain_bp: 1_000, // 10% max HP reduction (params[4]=0.1)
            },
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Sequence(vec![0, 1]),
            skills: vec![
                EnemySkillPlan {
                    id: "503201001".into(),
                    action: EnemySkillAction::ApoliSproutStrike {
                        element: Element::Quantum,
                        multiplier_bp: 22_000, // params[0]=2.2
                        sp_hit_milli: 10_000,  // spHitBase=10
                        decay_threshold: 3,
                        phantom_turns: 2,
                        hp_drain_bp: 1_000,
                    },
                },
                EnemySkillPlan {
                    id: "503201002".into(),
                    action: EnemySkillAction::ApoliSproutFeedforward {
                        heal_ratio_bp: 200,  // params[0]=0.02
                        dmg_bonus_bp: 1_000, // params[1]=0.1
                        dmg_turns: 2,        // params[2]=2
                        max_stacks: 5,       // params[3]=5
                    },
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

fn build_summon_12(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if enemy.enemy_id == "8012040" {
        // 8012040 喜剧学家 (Monster_W5_Shell_00), summoned by 8015030 万色返空主，归寂.
        // Verified against MonsterTemplateConfig (8012040), MonsterConfig (801204001), MonsterSkillConfig (801204001..801204003):
        // Rank=MinionLv2, HPBase=279, AttackBase=18, DefenceBase=210, SpeedBase=167, StanceBase=90 (30 toughness),
        // StatusResistanceBase=0.1, Weaknesses=[Physical, Fire, Imaginary], 20% RES to [Ice, Thunder, Wind, Quantum].
        let catalog = catalog()?;
        let curves = catalog.level_curves.get(&1).ok_or_else(|| {
            BattleError::UnsupportedData("enemy 8012040 missing hardLevelGroup 1".into())
        })?;
        let curve = curves
            .get(usize::from(enemy.level - 1))
            .filter(|row| row.level == enemy.level)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy 8012040 missing level curve {}",
                    enemy.level
                ))
            })?;
        let hp = scaled_u32(279.0 * curve.hp_ratio, "hp", "8012040")?;
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", "8012040")?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", "8012040")?;
        let speed_micros = scaled_u64(167.0 * curve.speed_ratio * 1_000_000.0, "speed", "8012040")?;
        let toughness = u16::try_from(scaled_u32(
            90.0 * curve.stance_ratio / 3.0,
            "toughness",
            "8012040",
        )?)
        .map_err(|_| BattleError::InvalidInput("enemy 8012040 toughness overflow".into()))?;
        let ehr_bp = ratio_to_bp(curve.status_probability, "statusProbability", "8012040")?;
        let eres_bp = ratio_to_bp(0.1 + curve.status_resistance, "statusResistance", "8012040")?;
        let mut weaknesses = [false; Element::COUNT];
        weaknesses[Element::Physical.index()] = true;
        weaknesses[Element::Fire.index()] = true;
        weaknesses[Element::Imaginary.index()] = true;
        let mut resist_bp = [2_000_i16; Element::COUNT];
        resist_bp[Element::Physical.index()] = 0;
        resist_bp[Element::Fire.index()] = 0;
        resist_bp[Element::Imaginary.index()] = 0;
        let kit = OfficialEnemyKit {
            enemy_id: "8012040".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::GuijiComedian {
                tragedy_vuln_bp: 1_500, // 15% incoming vulnerability (悲剧内核)
                tragedy_turns: 2,
            },
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Sequence(vec![0]),
            skills: vec![EnemySkillPlan {
                id: "801204001".into(),
                action: EnemySkillAction::GuijiComedianStrike {
                    element: Element::Quantum,
                    multiplier_bp: 20_000, // params[0]=2.0
                    sp_hit_milli: 5_000,   // spHitBase=5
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

fn build_summon_13(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if matches!(
        enemy.enemy_id.as_str(),
        "5012070" | "5012080" | "5014011" | "5012120"
    ) {
        // Batch 29 synthetic summons verified against 4.7.0 MonsterTemplateConfig / MonsterConfig / MonsterSkillConfig:
        // - 5012070 1号输出端: HPBase=46.5, ATK=18, DEF=210, SPD=120, Stance=300 (100), Weak=[Wind, Quantum, Imaginary]
        // - 5012080 2号输出端: HPBase=46.5, ATK=18, DEF=210, SPD=120, Stance=300 (100), Weak=[Wind, Quantum, Imaginary]
        // - 5014011 直播小助手: HPBase=837, ATK=18, DEF=210, SPD=144, Stance=450 (150), Weak=[Fire, Quantum, Imaginary]
        // - 5012120 「合金保姆」: HPBase=279, ATK=18, DEF=210, SPD=160, Stance=180 (60), Weak=[Fire, Thunder, Imaginary]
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
            build_summon_13_spec(&enemy.enemy_id);
        let hp = scaled_u32(hp_base * curve.hp_ratio, "hp", &enemy.enemy_id)?.max(1);
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            spd_base * curve.speed_ratio * 1_000_000.0,
            "speed",
            &enemy.enemy_id,
        )?;
        let toughness =
            (scaled_u32(stance_base / 3.0, "toughness", &enemy.enemy_id)? as u16).max(1);
        let ehr_bp = ratio_to_bp(curve.status_probability, "effectHitRate", &enemy.enemy_id)?;
        let eres_bp = ratio_to_bp(
            0.1 + curve.status_resistance,
            "effectResistance",
            &enemy.enemy_id,
        )?;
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

fn build_summon_14(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if enemy.enemy_id == "502302001" {
        // 502302001 吞神子嗣 (summoned by 5014030): MonsterTemplateID 5023020 with HPModifyRatio 0.4375,
        // StanceModifyValue -120 (540 -> 420 -> toughness 140), 1 action/turn.
        let base_input = OfficialEnemy {
            unit_id: enemy.unit_id.clone(),
            enemy_id: "5023020".into(),
            level: enemy.level,
        };
        let (mut kit, mut stats) = build_official_enemy(&base_input)?;
        kit.enemy_id = "502302001".into();
        kit.actions_per_turn = 1;
        kit.starts_dormant = true;
        kit.max_toughness = kit.max_toughness.saturating_sub(40).max(1);
        let scaled_hp = ((u64::from(stats.hp) * 4_375) / 10_000).max(1);
        stats.hp = u32::try_from(scaled_hp).unwrap_or(stats.hp);
        stats.base_hp = stats.hp;
        return Ok(Some((kit, stats)));
    }
    Ok(None)
}

fn build_summon_15(
    enemy: &OfficialEnemy,
) -> Result<Option<(OfficialEnemyKit, Stats)>, BattleError> {
    if enemy.enemy_id == "5022010" {
        // 5022010 邪愿莲华 (summoned by 5024010): MinionLv2.
        // MonsterTemplateConfig: HPBase 334.8, AttackBase 18, DefenceBase 210, SpeedBase 150,
        // StanceBase 90 (/3 = 30), StatusResistanceBase 0.1.
        // MonsterConfig: StanceWeakList [Fire, Ice, Imaginary], DamageTypeResistance 0.2 on others.
        let catalog = catalog()?;
        let curve = catalog
            .level_curves
            .get(&1)
            .and_then(|rows| rows.iter().find(|row| row.level == enemy.level))
            .ok_or_else(|| {
                BattleError::UnsupportedData(format!(
                    "enemy {} level {}",
                    enemy.enemy_id, enemy.level
                ))
            })?;
        let hp = scaled_u32(334.8 * curve.hp_ratio, "hp", &enemy.enemy_id)?.max(1);
        let attack = scaled_u32(18.0 * curve.attack_ratio, "attack", &enemy.enemy_id)?;
        let defense = scaled_u32(210.0 * curve.defense_ratio, "defense", &enemy.enemy_id)?;
        let speed_micros = scaled_u64(
            150.0 * curve.speed_ratio * 1_000_000.0,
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
            0.1 + curve.status_resistance,
            "statusResistance",
            &enemy.enemy_id,
        )?;
        let mut weaknesses = [false; Element::COUNT];
        let mut resist_bp = [2_000_i16; Element::COUNT];
        for elem in [Element::Fire, Element::Ice, Element::Imaginary] {
            weaknesses[elem.index()] = true;
            resist_bp[elem.index()] = 0;
        }
        let kit = OfficialEnemyKit {
            enemy_id: "5022010".into(),
            rank_tier: 1,
            max_toughness: toughness,
            weakness: weaknesses,
            initial_delay_ratio_bp: 10_000,
            actions_per_turn: 1,
            starts_dormant: true,
            prefers_team_target_lock: false,
            summon_specs: Vec::new(),
            passive: EnemyPassiveKind::EvilLotusBudMockery { death_punchline: 5 },
            debuff_resist_bp: Vec::new(),
            selector: EnemyActionSelector::Elite(EliteAiKind::EvilLotusBud),
            skills: vec![EnemySkillPlan {
                id: "502201001".into(),
                action: EnemySkillAction::EvilLotusBudBloom,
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

fn build_summon_13_spec(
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
        "5012070" | "5012080" => {
            let is_ally_node = enemy_id == "5012070";
            let mut w = [false; Element::COUNT];
            w[Element::Wind.index()] = true;
            w[Element::Quantum.index()] = true;
            w[Element::Imaginary.index()] = true;
            (
                46.5_f64,
                120.0_f64,
                300.0_f64,
                w,
                EnemyPassiveKind::SparkleConOutputNode { is_ally_node },
                EnemyActionSelector::Elite(EliteAiKind::SparkleConOutputNode),
                vec![EnemySkillPlan {
                    id: format!("{}01", enemy_id),
                    action: EnemySkillAction::SparkleConOutputNodeAct { is_ally_node },
                }],
            )
        }
        "5014011" => {
            let mut w = [false; Element::COUNT];
            w[Element::Fire.index()] = true;
            w[Element::Quantum.index()] = true;
            w[Element::Imaginary.index()] = true;
            (
                837.0_f64,
                144.0_f64,
                450.0_f64,
                w,
                EnemyPassiveKind::SparkleConAssistant,
                EnemyActionSelector::Elite(EliteAiKind::SparkleConAssistant),
                vec![
                    EnemySkillPlan {
                        id: "501401101".into(),
                        action: EnemySkillAction::SingleAttack {
                            element: Element::Quantum,
                            multiplier_bp: 25_000, // param[0]=2.5
                            sp_hit_milli: 10_000,  // spHitBase=10
                            on_hit: None,
                        },
                    },
                    EnemySkillPlan {
                        id: "501401102".into(),
                        action: EnemySkillAction::AllAttack {
                            element: Element::Quantum,
                            multiplier_bp: 35_000, // param[0]=3.5
                            sp_hit_milli: 10_000,  // spHitBase=10
                            on_hit: None,
                        },
                    },
                ],
            )
        }
        _ => {
            // 5012120 「合金保姆」
            let mut w = [false; Element::COUNT];
            w[Element::Fire.index()] = true;
            w[Element::Thunder.index()] = true;
            w[Element::Imaginary.index()] = true;
            (
                279.0_f64,
                160.0_f64,
                180.0_f64,
                w,
                EnemyPassiveKind::PomPomKingEnemyNanny {
                    death_punchline: 5, // 501212003 param[0]=5
                },
                EnemyActionSelector::Elite(EliteAiKind::PomPomKingEnemyNanny),
                vec![
                    EnemySkillPlan {
                        id: "501212001".into(),
                        action: EnemySkillAction::SingleAttack {
                            element: Element::Quantum,
                            multiplier_bp: 30_000, // param[0]=3
                            sp_hit_milli: 10_000,  // spHitBase=10
                            on_hit: None,
                        },
                    },
                    EnemySkillPlan {
                        id: "501212002".into(),
                        action: EnemySkillAction::SingleAttack {
                            element: Element::Quantum,
                            multiplier_bp: 20_000, // param[0]=2
                            sp_hit_milli: 10_000,  // spHitBase=10
                            on_hit: Some(EnemyOnHit::Debuff {
                                kind: EnemyDebuffKind::DefenseDown,
                                base_chance_bp: 10_000,
                                magnitude_bp: 5_000, // param[1]=0.5
                                turns: 2,            // param[2]=2
                            }),
                        },
                    },
                ],
            )
        }
    }
}
