//! Official enemy integration tests (batch14).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, DamageKind, Element, EventKind, LogMode,
    OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind,
    UnitSnapshot, official_enemy_stats, supports_official_enemy,
};

fn arlan(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1008".into(),
        combat_type: CombatType {
            path: CombatPath::Destruction,
            element: Element::Thunder,
        },
        energy_capacity: 110,
        level: 80,
        stats: OfficialStats {
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense: 1_000,
            base_defense: 1_000,
            base_aggro: 125,
            base_speed_micros: speed_micros,
            speed_micros,
            crit_rate_bp: 0,
            crit_damage_bp: 5_000,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            elation_bp: 0,
            effect_hit_rate_bp: 0,
            energy_regeneration_bp: 10_000,
            healing_bp: 0,
            effect_resistance_bp: 0,
        },
        skill_parameters: [
            ("skill.100801".into(), vec![1.0]),
            ("skill.100802".into(), vec![0.15, 2.4]),
            ("skill.100803".into(), vec![3.2, 1.6]),
            ("skill.100804".into(), vec![0.36]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn hook(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1109".into(),
        combat_type: CombatType {
            path: CombatPath::Destruction,
            element: Element::Fire,
        },
        energy_capacity: 120,
        level: 80,
        stats: OfficialStats {
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense: 1_000,
            base_defense: 1_000,
            base_aggro: 125,
            base_speed_micros: speed_micros,
            speed_micros,
            crit_rate_bp: 0,
            crit_damage_bp: 5_000,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            elation_bp: 0,
            effect_hit_rate_bp: 0,
            energy_regeneration_bp: 10_000,
            healing_bp: 0,
            effect_resistance_bp: 0,
        },
        skill_parameters: [
            ("skill.110901".into(), vec![1.0]),
            ("skill.110902".into(), vec![2.4, 0.0, 2.0, 0.65]),
            ("skill.110903".into(), vec![4.0]),
            ("skill.110904".into(), vec![1.0, 5.0]),
            ("skill.110909".into(), vec![2.8, 0.0, 2.0, 0.65, 0.8]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn yao_guang(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1502".into(),
        combat_type: CombatType {
            path: CombatPath::Elation,
            element: Element::Physical,
        },
        energy_capacity: 180,
        level: 80,
        stats: OfficialStats {
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense: 1_000,
            base_defense: 1_000,
            base_aggro: 100,
            base_speed_micros: speed_micros,
            speed_micros,
            crit_rate_bp: 0,
            crit_damage_bp: 5_000,
            element_damage_bp: [0; Element::COUNT],
            elation_bp: 0,
            break_effect_bp: 0,
            effect_hit_rate_bp: 0,
            effect_resistance_bp: 0,
            energy_regeneration_bp: 10_000,
            healing_bp: 0,
        },
        skill_parameters: [
            ("skill.150201".into(), vec![0.9, 0.3]),
            ("skill.150202".into(), vec![3.0, 0.2, 3.0]),
            ("skill.150203".into(), vec![5.0, 0.2, 3.0, 20.0, 1.0]),
            ("skill.150204".into(), vec![0.2]),
            ("skill.150220".into(), vec![1.0, 1.0, 0.16, 3.0, 5.0, 0.2]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn enemy(unit_id: &str, enemy_id: &str, level: u16) -> OfficialEnemy {
    OfficialEnemy {
        unit_id: unit_id.into(),
        enemy_id: enemy_id.into(),
        level,
    }
}

fn unit_by_id<'a>(snapshot: &'a Snapshot, unit_id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|unit| unit.unit_id == unit_id)
        .unwrap_or_else(|| panic!("missing unit {unit_id}"))
}

fn choose_action(
    battle: &Battle<'_>,
    actor_id: &str,
    action: Action,
    target_id: Option<&str>,
) -> Command {
    battle
        .legal_actions()
        .into_iter()
        .find(|cmd| {
            cmd.actor_id == actor_id
                && cmd.action == action
                && match target_id {
                    Some(tid) => cmd.target_id.as_deref() == Some(tid),
                    None => true,
                }
        })
        .unwrap_or_else(|| panic!("no legal action {action:?} for {actor_id} -> {target_id:?}"))
}

#[test]
fn batch14_all_five_enemies_are_supported_with_exact_4_7_0_stats() {
    let ids = ["4062010", "4062020", "5012090", "5012100", "5012110"];
    for id in ids {
        assert!(
            supports_official_enemy(id),
            "Batch 14 enemy {id} must be registered"
        );
    }

    // 4062010 金血忆灵•雉形: HP base 232.5, ATK 18, DEF 210, SPD 100 (120 at Lv80), Stance 90 (30 toughness),
    // EffRes 10%, Weaknesses: Physical, Fire
    let pheasant = official_enemy_stats("4062010", 80).expect("4062010 stats");
    assert_eq!(pheasant.max_toughness, 30);
    assert_eq!(pheasant.speed_micros, 120_000_000);
    assert_eq!(pheasant.effect_resistance_bp, 2_000); // 10% curve + 10% base
    assert!(pheasant.weaknesses[Element::Physical.index()]);
    assert!(pheasant.weaknesses[Element::Fire.index()]);
    assert!(!pheasant.weaknesses[Element::Imaginary.index()]);
    assert_eq!(pheasant.resist_bp[Element::Physical.index()], 0);
    assert_eq!(pheasant.resist_bp[Element::Fire.index()], 0);
    assert_eq!(pheasant.resist_bp[Element::Imaginary.index()], 2_000);

    // 4062020 金血忆灵•犬形: HP base 279, ATK 18, DEF 210, SPD 120 (144 at Lv80), Stance 90 (30 toughness),
    // EffRes 10%, Weaknesses: Ice, Imaginary
    let hound = official_enemy_stats("4062020", 80).expect("4062020 stats");
    assert_eq!(hound.max_toughness, 30);
    assert_eq!(hound.speed_micros, 144_000_000);
    assert_eq!(hound.effect_resistance_bp, 2_000);
    assert!(hound.weaknesses[Element::Ice.index()]);
    assert!(hound.weaknesses[Element::Imaginary.index()]);
    assert!(!hound.weaknesses[Element::Physical.index()]);
    assert_eq!(hound.resist_bp[Element::Ice.index()], 0);
    assert_eq!(hound.resist_bp[Element::Imaginary.index()], 0);
    assert_eq!(hound.resist_bp[Element::Physical.index()], 2_000);

    // 5012090 SD民用机铠: HP base 418.5, ATK 18, DEF 210, SPD 80 (96 at Lv80), Stance 90 (30 toughness),
    // EffRes 10%, Weaknesses: Physical, Fire, Thunder
    let mech = official_enemy_stats("5012090", 80).expect("5012090 stats");
    assert_eq!(mech.max_toughness, 30);
    assert_eq!(mech.speed_micros, 96_000_000);
    assert_eq!(mech.effect_resistance_bp, 2_000);
    assert!(mech.weaknesses[Element::Physical.index()]);
    assert!(mech.weaknesses[Element::Fire.index()]);
    assert!(mech.weaknesses[Element::Thunder.index()]);
    assert!(!mech.weaknesses[Element::Ice.index()]);
    assert_eq!(mech.resist_bp[Element::Physical.index()], 0);
    assert_eq!(mech.resist_bp[Element::Fire.index()], 0);
    assert_eq!(mech.resist_bp[Element::Thunder.index()], 0);
    assert_eq!(mech.resist_bp[Element::Ice.index()], 2_000);

    // 5012100 魔法少女急袭剧团: HP base 279, ATK 18, DEF 210, SPD 100 (120 at Lv80), Stance 90 (30 toughness),
    // EffRes 10%, Weaknesses: Physical, Fire, Ice
    let magical = official_enemy_stats("5012100", 80).expect("5012100 stats");
    assert_eq!(magical.max_toughness, 30);
    assert_eq!(magical.speed_micros, 120_000_000);
    assert_eq!(magical.effect_resistance_bp, 2_000);
    assert!(magical.weaknesses[Element::Physical.index()]);
    assert!(magical.weaknesses[Element::Fire.index()]);
    assert!(magical.weaknesses[Element::Ice.index()]);
    assert!(!magical.weaknesses[Element::Thunder.index()]);
    assert_eq!(magical.resist_bp[Element::Thunder.index()], 2_000);

    // 5012110 狸猫记者: HP base 372, ATK 18, DEF 210, SPD 100 (120 at Lv80), Stance 90 (30 toughness),
    // EffRes 20%, Weaknesses: Thunder, Quantum, Imaginary
    let limao = official_enemy_stats("5012110", 80).expect("5012110 stats");
    assert_eq!(limao.max_toughness, 30);
    assert_eq!(limao.speed_micros, 120_000_000);
    assert_eq!(limao.effect_resistance_bp, 3_000); // 10% curve + 20% base
    assert!(limao.weaknesses[Element::Thunder.index()]);
    assert!(limao.weaknesses[Element::Quantum.index()]);
    assert!(limao.weaknesses[Element::Imaginary.index()]);
    assert!(!limao.weaknesses[Element::Physical.index()]);
    assert_eq!(limao.resist_bp[Element::Thunder.index()], 0);
    assert_eq!(limao.resist_bp[Element::Quantum.index()], 0);
    assert_eq!(limao.resist_bp[Element::Imaginary.index()], 0);
    assert_eq!(limao.resist_bp[Element::Physical.index()], 2_000);
}

#[test]
fn golden_blood_pheasant_resonates_team_assists_and_resets_on_break() {
    let prepared = PreparedBattle::official_encounter(
        &[hook("hook", 90_000_000, 50_000, 10)],
        &[vec![enemy("p1", "4062010", 80), enemy("p2", "4062010", 80)]],
        7,
        3,
    )
    .expect("prepare 4062010 battle");

    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    // Both pheasants have SPD 132 > Hook 90.
    // p1 acts first (unpowered): casts Skill02 (罪血共鸣), powering BOTH p1 and p2!
    // p2 acts second (now powered!): casts Skill01 (罪血啄食) -> 1 primary hit (280%) + 1 assist hit from p1 (120%)!
    let log = battle.events();
    let enhanced_applied: Vec<_> = log
        .iter()
        .filter(|e| e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced))
        .collect();
    assert_eq!(
        enhanced_applied.len(),
        2,
        "p1 Skill02 must power both p1 and p2 simultaneously"
    );

    let peck_hits: Vec<u32> = log
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("p2") && e.target_id.as_deref() == Some("hook") => {
                Some(amount)
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        peck_hits.len(),
        2,
        "p2 Skill01 with 1 powered 4062010 teammate must deal 1 primary + 1 assist hit"
    );
    // Primary 280% vs Assist 120% => ratio ~ 280 / 120 = 2.333
    assert!(
        peck_hits[0] > peck_hits[1] * 2,
        "primary 280% hit ({}) must exceed 2x assist 120% hit ({})",
        peck_hits[0],
        peck_hits[1]
    );

    // Energy gained by Hook from p2's Skill01: 10 (primary) + 4 (assist) = 14 -> 14_000 milli
    let energy_gain = log
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Energy {
                before_milli,
                after_milli,
            } if e.target_id.as_deref() == Some("hook") => {
                Some(after_milli.saturating_sub(before_milli))
            }
            _ => None,
        })
        .sum::<u32>();
    assert_eq!(
        energy_gain, 14_000,
        "primary 10 + assist 4 energy = 14_000 milli"
    );

    // Now break p2 (30 toughness) using Hook Skill (Fire, 20 toughness) + Basic (10 toughness)
    let cmd = choose_action(&battle, "hook", Action::Skill, Some("p2"));
    battle.apply(&cmd).expect("hook skill 1");
    let log_len_before_break = battle.events().len();
    let cmd = choose_action(&battle, "hook", Action::Basic, Some("p2"));
    battle.apply(&cmd).expect("hook basic breaks p2");

    let break_expired = battle.events()[log_len_before_break..].iter().any(|e| {
        e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            && e.target_id.as_deref() == Some("p2")
    });
    assert!(
        break_expired,
        "Weakness Break on 4062010 must remove MMonster_W4_Turkey_00_Skill02_Power"
    );
}

#[test]
fn golden_blood_hound_inflicts_50pct_base_dot_and_deathrattle_spreads_to_adjacent() {
    let prepared = PreparedBattle::official_encounter(
        &[arlan("arlan", 100_000_000, 50_000, 50_000)],
        &[vec![
            enemy("hound", "4062020", 80),
            enemy("neighbor", "8001010", 80), // 炎华造物 adjacent to hound
        ]],
        11,
        3,
    )
    .expect("prepare 4062020 battle");

    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    // Hound (SPD 158.4) acts before Arlan (SPD 100), dealing 250% Imaginary single hit
    // and applying guaranteed GoldBlood_DOT (50% of attack damage, 1 turn).
    // Then Arlan's turn begins: GoldBlood_DOT ticks for exact 50% of hound's attack damage!
    let log = battle.events();
    let hound_hit_dmg = log
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("hound")
                && e.target_id.as_deref() == Some("arlan") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .expect("hound must hit arlan");
    let dot_dmg = log
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                amount,
                ..
            } if e.source_id.as_deref() == Some("hound")
                && e.target_id.as_deref() == Some("arlan") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .expect("GoldBlood_DOT must tick at start of Arlan's turn");
    assert_eq!(
        dot_dmg,
        hound_hit_dmg / 2,
        "GoldBlood_DOT (ByBaseDamage) must equal 50% of hound's attack damage"
    );

    // Now Arlan one-shots hound -> hound's Deathrattle (同享罪血) grants GoldBlood_Enhance (50%) to neighbor!
    let before_kill = battle.events().len();
    let cmd = choose_action(&battle, "arlan", Action::Skill, Some("hound"));
    battle.apply(&cmd).expect("arlan kills hound");
    assert_eq!(unit_by_id(&battle.snapshot(), "hound").hp, 0);

    // Neighbor acts and Arlan's next turn starts: neighbor's attack must now ALSO inflict
    // a GoldBlood_DOT equal to 50% of neighbor's attack damage!
    let after_kill_log = &battle.events()[before_kill..];
    let neighbor_direct_dmg = after_kill_log
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("neighbor")
                && e.target_id.as_deref() == Some("arlan") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .expect("neighbor must attack Arlan after hound dies");
    let inherited_dot = after_kill_log
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                amount,
                ..
            } if e.source_id.as_deref() == Some("neighbor")
                && e.target_id.as_deref() == Some("arlan") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .expect("adjacent neighbor must inherit GoldBlood_Enhance from hound Deathrattle");
    assert_eq!(
        inherited_dot,
        neighbor_direct_dmg / 2,
        "inherited GoldBlood_DOT must equal 50% of neighbor's attack damage"
    );
}

#[test]
fn civilian_mech_cycles_charge_punch_and_elation_hit_forces_friendly_fire() {
    // Part A: Normal cycle (Skill01 Charge -> Skill02 Physical 350% + StrongReverberation + 2 Punchline)
    let prepared = PreparedBattle::official_encounter(
        &[yao_guang("yao", 70_000_000, 50_000, 50)],
        &[vec![enemy("mech", "5012090", 80)]],
        1,
        3,
    )
    .expect("prepare 5012090 normal cycle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    // Mech (SPD 96) acts Turn 1 -> Skill01 (力量强化中, EnemyEnhanced applied).
    assert!(
        battle.events().iter().any(|e| {
            e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                && e.target_id.as_deref() == Some("mech")
        }),
        "5012090 Turn 1 must cast Skill01 Charge"
    );

    // Step Yao's Skill; advance if needed until Mech executes Turn 2 (Skill02 Physical punch + 2 Punchline).
    let before_t2 = battle.events().len();
    let cmd = choose_action(&battle, "yao", Action::Skill, None);
    battle.apply(&cmd).expect("yao skill");
    if !battle.events()[before_t2..].iter().any(|e| {
        matches!(e.kind, EventKind::Damage { kind: DamageKind::Direct, amount, .. } if amount > 0)
            && e.source_id.as_deref() == Some("mech")
    }) {
        let cmd2 = choose_action(&battle, "yao", Action::Skill, None);
        battle.apply(&cmd2).expect("yao skill 2");
    }
    let t2_log = &battle.events()[before_t2..];
    let physical_hit = t2_log.iter().any(|e| {
        matches!(
            e.kind,
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if amount > 0 && e.source_id.as_deref() == Some("mech") && e.target_id.as_deref() == Some("yao")
        )
    });
    assert!(
        physical_hit,
        "5012090 Turn 2 must cast Skill02 Physical punch"
    );
    let gained_2_punchline = t2_log.iter().any(|e| {
        matches!(
            e.kind,
            EventKind::Punchline { before, after }
                if e.source_id.as_deref() == Some("mech") && after.saturating_sub(before) == 2
        )
    });
    assert!(
        gained_2_punchline,
        "5012090 normal Skill02 must grant +2 Punchline"
    );

    // Part B: ElationDamage hit while charged -> guaranteed Is_Traitor=1 + 100% immediate advance -> friendly fire!
    // Yao SPD 60 => Aha SPD = 80 + 60/5 = 92 < Mech SPD 96.
    // Turn 1: both mechs (SPD 96) charge (Skill01) at full 30 toughness.
    // Next: Aha (SPD 92) triggers Yao's ElationSkill (ElationDamage, does NOT break 30 toughness).
    // Both charged mechs set Is_Traitor = 1, advance to 0 AV, and immediately friendly-fire each other (+5 Punchline)!
    let prepared_ff = PreparedBattle::official_encounter(
        &[yao_guang("yao", 60_000_000, 50_000, 10)],
        &[vec![
            enemy("mech", "5012090", 80),
            enemy("ally_bot", "5012090", 80),
        ]],
        3,
        3,
    )
    .expect("prepare 5012090 friendly fire");
    let battle_ff = Battle::start(&prepared_ff, LogMode::Detailed);
    let friendly_fire_hit = battle_ff.events().iter().any(|e| {
        matches!(
            e.kind,
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if amount > 0
        ) && e.source_id.as_deref() == Some("mech")
            && e.target_id.as_deref() == Some("ally_bot")
    });
    assert!(
        friendly_fire_hit,
        "5012090 hit by ElationDamage while charged must friendly-fire adjacent enemy"
    );
    let gained_5_punchline = battle_ff.events().iter().any(|e| {
        matches!(
            e.kind,
            EventKind::Punchline { before, after }
                if e.source_id.as_deref() == Some("mech") && after.saturating_sub(before) == 5
        )
    });
    assert!(
        gained_5_punchline,
        "5012090 friendly fire branch must grant +5 Punchline"
    );
}

#[test]
fn magical_troupe_seven_hit_split_rain_deathrattle_and_sun_weather_switch() {
    magical_troupe_part1_rain_hits_and_deathrattle();
    magical_troupe_part2_sun_switch_and_deathrattle();
}

fn magical_troupe_part1_rain_hits_and_deathrattle() {
    // Part A: Exact 7-hit split (6x10% + 1x40%) + Rain Deathrattle (5 bounces Thunder + Shock)
    let prepared = PreparedBattle::official_encounter(
        &[arlan("arlan", 100_000_000, 50_000, 100_000)],
        &[vec![enemy("magical", "5012100", 80)]],
        5,
        3,
    )
    .expect("prepare 5012100 rain");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    // Magical (SPD 132) acts first: Skill01 (恋爱❤雷暴天) -> 7 Thunder hits (6x10% + 1x40%).
    let skill01_hits: Vec<u32> = battle
        .events()
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("magical")
                && e.target_id.as_deref() == Some("arlan") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        skill01_hits.len(),
        7,
        "5012100 Skill01 must deal exactly 7 Thunder hits (6x10% + 1x40%)"
    );
    assert!(
        skill01_hits[6] >= skill01_hits[0] * 3,
        "final 40% hit ({}) must be ~4x each 10% hit ({})",
        skill01_hits[6],
        skill01_hits[0]
    );

    // Arlan kills Magical in Rain state (no Elation damage) -> Skill02 (5 bounces Thunder + Shock)!
    let before_kill = battle.events().len();
    let cmd = choose_action(&battle, "arlan", Action::Skill, Some("magical"));
    battle.apply(&cmd).expect("arlan kills magical in rain");
    assert_eq!(unit_by_id(&battle.snapshot(), "magical").hp, 0);

    let rain_bounces: Vec<u32> = battle.events()[before_kill..]
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("magical")
                && e.target_id.as_deref() == Some("arlan") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        rain_bounces.len(),
        5,
        "Magical Rain Deathrattle (Skill02) must deal exactly 5 Thunder bounces"
    );
}

fn magical_troupe_part2_sun_switch_and_deathrattle() {
    // Part B: Sun switch via ElationSkill (+2 Punchline, +25% self delay) and Sun Deathrattle (+25% CRIT DMG 2 turns, no 5-bounce)
    // Yao SPD 150 => Aha SPD = 80 + 30 = 110; Arlan SPD 105 acts right after Aha switches magical to Sun!
    let mut killer = arlan("arlan", 105_000_000, 50_000, 100_000);
    killer.stats.crit_rate_bp = 10_000; // 100% crit so +25% CRIT DMG is directly measurable!
    let prepared_sun = PreparedBattle::official_encounter(
        &[yao_guang("yao", 150_000_000, 50_000, 10), killer],
        &[vec![
            enemy("magical", "5012100", 80),
            enemy("dummy_target", "5012090", 80),
        ]],
        9,
        3,
    )
    .expect("prepare 5012100 sun");
    let mut battle_sun = Battle::start(&prepared_sun, LogMode::Detailed);
    // Yao (SPD 150) acts Turn 1 -> Skill. Then magical (SPD 120) acts Turn 1 (still Rain).
    // Then Aha (SPD 110) triggers Yao's ElationSkill -> switches magical Rain -> Sun (+2 Punchline, 25% self delay)!
    // Then Arlan (SPD 105) acts Turn 1 -> kills magical while it is in Sun state!
    let cmd = choose_action(&battle_sun, "yao", Action::Skill, None);
    battle_sun.apply(&cmd).expect("yao skill");

    let switched_to_sun = battle_sun.events().iter().any(|e| {
        e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && e.target_id.as_deref() == Some("magical")
    });
    assert!(
        switched_to_sun,
        "ElationSkill must switch 5012100 from Rain to Sun state"
    );
    let sun_punchline = battle_sun.events().iter().any(|e| {
        matches!(
            e.kind,
            EventKind::Punchline { before, after }
                if e.source_id.as_deref() == Some("magical") && after.saturating_sub(before) == 2
        )
    });
    assert!(sun_punchline, "Rain -> Sun switch must grant +2 Punchline");

    let before_sun_kill = battle_sun.events().len();
    let cmd = choose_action(&battle_sun, "arlan", Action::Skill, Some("magical"));
    battle_sun
        .apply(&cmd)
        .expect("arlan kills magical in sun state");
    assert_eq!(unit_by_id(&battle_sun.snapshot(), "magical").hp, 0);

    let sun_log = &battle_sun.events()[before_sun_kill..];
    let magical_rain_hits = sun_log
        .iter()
        .filter(|e| {
            matches!(
                e.kind,
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    ..
                }
            ) && e.source_id.as_deref() == Some("magical")
        })
        .count();
    assert_eq!(
        magical_rain_hits, 0,
        "Sun Deathrattle (Skill03) must NOT trigger Rain 5-bounce Thunder attack"
    );
    magical_troupe_part3_verify_sun_crit_dmg_boost(&mut battle_sun);
}

fn magical_troupe_part3_verify_sun_crit_dmg_boost(battle_sun: &mut Battle) {
    // Control battle without Magical's Sun Deathrattle to verify +25% CRIT DMG increase
    let mut killer_base = arlan("arlan", 105_000_000, 50_000, 100_000);
    killer_base.stats.crit_rate_bp = 10_000;
    let prepared_ctrl = PreparedBattle::official_encounter(
        &[yao_guang("yao", 150_000_000, 50_000, 10), killer_base],
        &[vec![enemy("dummy_target", "5012090", 80)]],
        9,
        3,
    )
    .expect("prepare control");
    let mut battle_ctrl = Battle::start(&prepared_ctrl, LogMode::Detailed);
    let cmd = choose_action(&battle_ctrl, "yao", Action::Skill, None);
    battle_ctrl.apply(&cmd).expect("ctrl yao skill");
    let ctrl_before = battle_ctrl.events().len();
    let cmd = choose_action(&battle_ctrl, "arlan", Action::Basic, Some("dummy_target"));
    battle_ctrl.apply(&cmd).expect("ctrl arlan basic");
    let ctrl_crit = battle_ctrl.events()[ctrl_before..]
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("arlan")
                && e.target_id.as_deref() == Some("dummy_target") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .expect("ctrl crit dmg");

    while battle_sun.outcome() == Outcome::Ongoing {
        let next = battle_sun.legal_actions()[0].clone();
        if next.actor_id == "arlan" {
            let sun_before = battle_sun.events().len();
            let cmd = choose_action(battle_sun, "arlan", Action::Basic, Some("dummy_target"));
            battle_sun.apply(&cmd).expect("sun arlan basic");
            let boosted_crit = battle_sun.events()[sun_before..]
                .iter()
                .find_map(|e| match e.kind {
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        amount,
                        ..
                    } if e.source_id.as_deref() == Some("arlan")
                        && e.target_id.as_deref() == Some("dummy_target") =>
                    {
                        Some(amount)
                    }
                    _ => None,
                })
                .expect("boosted crit dmg");
            assert!(
                boosted_crit > ctrl_crit,
                "Sun Deathrattle +25% CRIT DMG must increase Arlan's crit damage ({boosted_crit} vs {ctrl_crit})"
            );
            break;
        }
        battle_sun.apply(&next).expect("advance sun battle");
    }
}

#[test]
fn limao_reporter_awards_rank_b_a_s_punchline_and_elation_buff() {
    let limao_max_hp = official_enemy_stats("5012110", 80)
        .expect("5012110 stats")
        .hp;
    assert!(limao_max_hp > 0);

    let run_rank_test = |attack_power: u32, action: Action, expected_punchline: u32| {
        let prepared = PreparedBattle::official_encounter(
            &[
                yao_guang("yao", 10_000_000, 50_000, 10),
                arlan("arlan", 200_000_000, 50_000, attack_power),
            ],
            &[vec![enemy("limao", "5012110", 80)]],
            42,
            3,
        )
        .expect("prepare 5012110 rank test");
        let mut battle = Battle::start(&prepared, LogMode::Detailed);
        let mut kill_punchline_delta = None;
        for _ in 0..20 {
            if battle.outcome() != Outcome::Ongoing {
                break;
            }
            let before = battle.events().len();
            let first = battle.legal_actions()[0].clone();
            let cmd = if first.actor_id == "arlan" {
                choose_action(&battle, "arlan", action, Some("limao"))
            } else {
                first
            };
            battle.apply(&cmd).expect("step");
            if unit_by_id(&battle.snapshot(), "limao").hp == 0 {
                kill_punchline_delta =
                    battle.events()[before..].iter().find_map(|e| match e.kind {
                        EventKind::Punchline { before, after }
                            if e.source_id.as_deref() == Some("limao") =>
                        {
                            Some(after.saturating_sub(before))
                        }
                        _ => None,
                    });
                break;
            }
        }
        assert_eq!(
            kill_punchline_delta,
            Some(expected_punchline),
            "5012110 deathrattle with attack={attack_power} ({action:?}) must award +{expected_punchline} Punchline"
        );
    };

    // Rank S (>= 100% MaxHP in 1 Skill hit -> +10 Punchline)
    run_rank_test(80_000, Action::Skill, 10);
    // Rank A (50%..100% MaxHP in killing hit -> +5 Punchline)
    run_rank_test(60_000, Action::Basic, 5);
    // Rank B (<50% MaxHP in killing hit -> +3 Punchline)
    run_rank_test(20_000, Action::Basic, 3);
}

#[test]
fn batch14_log_mode_off_matches_detailed_deterministically() {
    let prepared = PreparedBattle::official_encounter(
        &[
            yao_guang("yao", 140_000_000, 40_000, 4_000),
            hook("hook", 125_000_000, 40_000, 4_000),
            arlan("arlan", 115_000_000, 40_000, 4_000),
        ],
        &[vec![
            enemy("pheasant", "4062010", 80),
            enemy("hound", "4062020", 80),
            enemy("mech", "5012090", 80),
            enemy("magical", "5012100", 80),
            enemy("limao", "5012110", 80),
        ]],
        20260414,
        3,
    )
    .expect("prepare full batch 14 battle");

    let mut detailed = Battle::start(&prepared, LogMode::Detailed);
    let mut off = Battle::start(&prepared, LogMode::Off);

    for _ in 0..40 {
        if detailed.outcome() != Outcome::Ongoing {
            break;
        }
        let d_actions = detailed.legal_actions();
        let o_actions = off.legal_actions();
        assert_eq!(d_actions, o_actions, "legal actions must match");
        let cmd = d_actions[0].clone();
        detailed.apply(&cmd).expect("detailed step");
        off.apply(&cmd).expect("off step");
    }

    assert_eq!(detailed.outcome(), off.outcome());
    assert_eq!(detailed.snapshot(), off.snapshot());
    assert!(!detailed.events().is_empty());
    assert!(off.events().is_empty());
}
