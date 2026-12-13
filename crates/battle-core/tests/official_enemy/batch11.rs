//! Official enemy integration tests (batch11).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, Element, EventKind, LogMode,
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
            effect_hit_rate_bp: 10_000,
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

fn pela(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1106".into(),
        combat_type: CombatType {
            path: CombatPath::Nihility,
            element: Element::Ice,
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
            base_aggro: 100,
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
            ("skill.110601".into(), vec![1.0]),
            ("skill.110602".into(), vec![2.1, 1.0]),
            ("skill.110603".into(), vec![1.0, 0.4, 2.0, 1.0]),
            ("skill.110604".into(), vec![10.0]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn herta(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1013".into(),
        combat_type: CombatType {
            path: CombatPath::Erudition,
            element: Element::Ice,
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
            base_aggro: 75,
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
            ("skill.101301".into(), vec![1.0]),
            ("skill.101302".into(), vec![1.0, 0.5, 0.2]),
            ("skill.101303".into(), vec![2.0]),
            ("skill.101304".into(), vec![0.5, 0.4]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn official_enemy(unit_id: &str, enemy_id: &str, level: u16) -> OfficialEnemy {
    OfficialEnemy {
        unit_id: unit_id.into(),
        enemy_id: enemy_id.into(),
        level,
    }
}

fn unit<'a>(snap: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snap.units
        .iter()
        .find(|u| u.unit_id == id)
        .unwrap_or_else(|| panic!("missing unit {id}"))
}

fn basic_on(battle: &Battle<'_>, actor_id: &str, target_id: &str) -> Command {
    battle
        .legal_actions()
        .into_iter()
        .find(|c| {
            c.actor_id == actor_id
                && c.action == Action::Basic
                && c.target_id.as_deref() == Some(target_id)
        })
        .unwrap_or_else(|| {
            panic!(
                "missing Basic({actor_id} -> {target_id}), legal={:?}",
                battle.legal_actions()
            )
        })
}

fn skill_on(battle: &Battle<'_>, actor_id: &str, target_id: &str) -> Command {
    battle
        .legal_actions()
        .into_iter()
        .find(|c| {
            c.actor_id == actor_id
                && c.action == Action::Skill
                && c.target_id.as_deref() == Some(target_id)
        })
        .unwrap_or_else(|| {
            panic!(
                "missing Skill({actor_id} -> {target_id}), legal={:?}",
                battle.legal_actions()
            )
        })
}

#[test]
fn batch11_verified_support_and_exact_lv80_stats() {
    let ids = [
        "8022010", "8022020", "4012010", "4012020", "4012030", "4012040", "4022010",
    ];
    for id in ids {
        assert!(
            supports_official_enemy(id),
            "Batch 11 enemy {id} must be supported"
        );
    }

    // 8022010 幼蛰虫: HP base 209.25, SPD 144 (* 1.2 at Lv80 = 172.8), Stance 90 (30), RES 20%, weak Quantum/Imaginary
    let s = official_enemy_stats("8022010", 80).unwrap();
    assert_eq!(s.max_toughness, 30);
    assert_eq!(s.speed_micros, 172_800_000);
    assert!(s.weaknesses[Element::Quantum.index()]);
    assert!(s.weaknesses[Element::Imaginary.index()]);
    assert!(!s.weaknesses[Element::Wind.index()]);
    assert_eq!(s.resist_bp[Element::Quantum.index()], 0);
    assert_eq!(s.resist_bp[Element::Wind.index()], 2_000);

    // 8022020 次蛰虫: HP base 292.95, SPD 144, Stance 120 (40), weak Physical/Fire/Imaginary
    let s = official_enemy_stats("8022020", 80).unwrap();
    assert_eq!(s.max_toughness, 40);
    assert_eq!(s.speed_micros, 172_800_000);
    assert!(s.weaknesses[Element::Physical.index()]);
    assert!(s.weaknesses[Element::Fire.index()]);
    assert!(s.weaknesses[Element::Imaginary.index()]);

    // 4012010 天谴斗士: SPD 100 (* 1.2 = 120), Stance 90 (30), weak Thunder/Quantum/Imaginary
    let s = official_enemy_stats("4012010", 80).unwrap();
    assert_eq!(s.max_toughness, 30);
    assert_eq!(s.speed_micros, 120_000_000);
    assert!(s.weaknesses[Element::Thunder.index()]);
    assert!(s.weaknesses[Element::Quantum.index()]);
    assert!(s.weaknesses[Element::Imaginary.index()]);

    // 4012020 天谴哲人: SPD 100, Stance 90 (30), weak Fire/Ice/Imaginary
    let s = official_enemy_stats("4012020", 80).unwrap();
    assert_eq!(s.max_toughness, 30);
    assert_eq!(s.speed_micros, 120_000_000);
    assert!(s.weaknesses[Element::Fire.index()]);
    assert!(s.weaknesses[Element::Ice.index()]);
    assert!(s.weaknesses[Element::Imaginary.index()]);

    // 4012030 天谴猎手: SPD 100, Stance 90 (30), weak Ice/Thunder/Quantum
    let s = official_enemy_stats("4012030", 80).unwrap();
    assert_eq!(s.max_toughness, 30);
    assert_eq!(s.speed_micros, 120_000_000);
    assert!(s.weaknesses[Element::Ice.index()]);
    assert!(s.weaknesses[Element::Thunder.index()]);
    assert!(s.weaknesses[Element::Quantum.index()]);

    // 4012040 天谴歌队: SPD 100, Stance 90 (30), weak Physical/Ice/Imaginary
    let s = official_enemy_stats("4012040", 80).unwrap();
    assert_eq!(s.max_toughness, 30);
    assert_eq!(s.speed_micros, 120_000_000);
    assert!(s.weaknesses[Element::Physical.index()]);
    assert!(s.weaknesses[Element::Ice.index()]);
    assert!(s.weaknesses[Element::Imaginary.index()]);

    // 4022010 流星铁鹰: SPD 100, Stance 90 (30), weak Wind/Quantum/Imaginary
    let s = official_enemy_stats("4022010", 80).unwrap();
    assert_eq!(s.max_toughness, 30);
    assert_eq!(s.speed_micros, 120_000_000);
    assert!(s.weaknesses[Element::Wind.index()]);
    assert!(s.weaknesses[Element::Quantum.index()]);
    assert!(s.weaknesses[Element::Imaginary.index()]);
}

#[test]
fn juvenile_sting_8022010_splits_applies_wind_shear_and_deathrattle_bursts() {
    // Fast 8022010 (SPD 172.8 at Lv80) acts before slow Arlan (SPD 100):
    // Turn 1: 次分裂 summons 1 dormant 8022010 clone ("sting:summon:1"), then 振翅 hits Arlan (200% Wind, SP 10, Wind Shear).
    let plan = PreparedBattle::official_encounter(
        &[arlan("a1", 100_000_000, 50_000, 90_000)],
        &[vec![
            official_enemy("sting", "8022010", 80),
            official_enemy("wind_weak", "4022010", 80),
        ]],
        7,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();

    let clone = unit(&snap, "sting:summon:1");
    assert!(
        clone.hp > 0,
        "Juvenile Sting should summon a clone via 次分裂 on turn 1"
    );

    let a1 = unit(&snap, "a1");
    assert!(a1.hp < a1.max_hp, "振翅 should deal Wind damage to Arlan");
    // Original sting (57.87 AV) + 0.5-delay clone (86.81 AV) both hit Arlan (+10 Energy each = +20_000)
    // plus wind_weak Harpy (83.33 AV) hits Arlan (+5 Energy = +5_000) -> 55_000 + 25_000 = 80_000!
    assert_eq!(
        a1.energy_milli,
        55_000 + 25_000,
        "Original + 0.5-delay clone 振翅 (+20 Energy) and Harpy (+5 Energy) should total 80000"
    );

    // Arlan one-shots the original sting with Skill -> triggers 蛰亡语 deathrattle on clone & wind_weak!
    let clone_hp_before = clone.hp;
    let wind_weak_tough_before = unit(&snap, "wind_weak").toughness;
    let cmd = skill_on(&battle, "a1", "sting");
    battle.apply(&cmd).unwrap();
    let snap_after = battle.snapshot();
    assert_eq!(unit(&snap_after, "sting").hp, 0);
    let clone_after = unit(&snap_after, "sting:summon:1");
    assert!(
        clone_after.hp < clone_hp_before,
        "蛰亡语 deathrattle should damage living teammate clone"
    );
    assert_eq!(
        unit(&snap_after, "wind_weak").toughness,
        wind_weak_tough_before.saturating_sub(10),
        "蛰亡语 deathrattle should deal 10 Wind toughness damage to Wind-weak teammate"
    );
    let vuln_applied = battle.events().iter().any(|ev| {
        matches!(ev.kind, EventKind::StatusApplied(StatusKind::Vulnerability))
            && ev.target_id.as_deref() == Some("sting:summon:1")
    });
    assert!(
        vuln_applied,
        "蛰亡语 deathrattle should apply Swarm Vulnerability to teammate"
    );
}

#[test]
fn lesser_sting_8022020_charge_detonate_outrage_and_deathrattle() {
    // Test 1: Turn 1 预备兵器 (charge), Turn 2 引爆扩散 (Blast + Outrage + self-KO without deathrattle).
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("a1", 50_000_000, 50_000, 100),
            hook("h1", 45_000_000, 50_000, 100),
        ],
        &[vec![
            official_enemy("lesser", "8022020", 80),
            official_enemy("mate", "4022010", 80),
        ]],
        11,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();
    assert_eq!(
        unit(&snap, "lesser").hp,
        0,
        "Lesser Sting should self-KO on Turn 2 引爆扩散"
    );
    // Self-destruct removes deathrattle first, so teammate mate should be at full HP!
    let mate = unit(&snap, "mate");
    assert_eq!(
        mate.hp, mate.max_hp,
        "引爆扩散 self-destruct must NOT trigger 蛰亡语 on teammates"
    );
    // Outraged ally should only be allowed Action::Basic (no Skill)!
    let legal = battle.legal_actions();
    assert!(
        !legal.is_empty() && legal.iter().all(|c| c.action == Action::Basic),
        "Outraged ally must be restricted to Basic attack only, got {legal:?}"
    );

    // Test 2: Killing 8022020 normally triggers 蛰亡语 on teammate (60% Max HP + 10 Toughness + 2 stacks Vuln).
    let plan2 = PreparedBattle::official_encounter(
        &[hook("h1", 300_000_000, 50_000, 90_000)],
        &[vec![
            official_enemy("lesser", "8022020", 80),
            official_enemy("mate", "4022010", 80),
        ]],
        13,
        3,
    )
    .unwrap();
    let mut battle2 = Battle::start(&plan2, LogMode::Detailed);
    let mate_hp_before = unit(&battle2.snapshot(), "mate").hp;
    let mate_tough_before = unit(&battle2.snapshot(), "mate").toughness;
    let cmd = skill_on(&battle2, "h1", "lesser");
    battle2.apply(&cmd).unwrap();
    let snap2 = battle2.snapshot();
    assert_eq!(unit(&snap2, "lesser").hp, 0);
    assert!(
        unit(&snap2, "mate").hp < mate_hp_before,
        "Normal KO of 8022020 must trigger 蛰亡语 damage on teammate"
    );
    assert_eq!(
        unit(&snap2, "mate").toughness,
        mate_tough_before.saturating_sub(10),
        "蛰亡语 must deal 10 Wind toughness damage"
    );
}

#[test]
fn furiae_warrior_4012010_war_armor_break_and_self_reverberation() {
    // 3 fast distinct allies break 4012010's 3-layer War Armor on Hit 3 (no energy cap), then Hit 4 triggers +10% Max HP post-break damage.
    let plan = PreparedBattle::official_encounter(
        &[
            hook("h1", 500_000_000, 50_000, 200),
            pela("p1", 490_000_000, 50_000, 200),
            arlan("a1", 480_000_000, 50_000, 200),
            herta("he1", 470_000_000, 50_000, 200),
        ],
        &[vec![official_enemy("war", "4012010", 80)]],
        17,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let max_hp = unit(&battle.snapshot(), "war").max_hp;

    // Hit 1 (h1: War Armor 3 -> 2)
    let cmd = basic_on(&battle, "h1", "war");
    battle.apply(&cmd).unwrap();
    let hp_after_1 = unit(&battle.snapshot(), "war").hp;
    let dmg_1 = max_hp - hp_after_1;

    // Hit 2 (p1: War Armor 2 -> 1)
    let cmd = basic_on(&battle, "p1", "war");
    battle.apply(&cmd).unwrap();
    let hp_after_2 = unit(&battle.snapshot(), "war").hp;
    let energy_before_break = unit(&battle.snapshot(), "a1").energy_milli;

    // Hit 3 (a1: War Armor 1 -> 0: BREAK! 30% Max HP damage + 6% Max Energy to a1 + 30% delay)
    let cmd = basic_on(&battle, "a1", "war");
    battle.apply(&cmd).unwrap();
    let snap_3 = battle.snapshot();
    let hp_after_3 = unit(&snap_3, "war").hp;
    let dmg_3 = hp_after_2 - hp_after_3;
    let expected_break_dmg = max_hp * 30 / 100;
    assert!(
        dmg_3 >= expected_break_dmg,
        "3rd hit breaking War Armor must deal at least 30% Max HP ({expected_break_dmg}), got {dmg_3}"
    );
    // Arlan basic grants 20_000 milli + War Armor break grants 6% of 110_000 = 6_600 milli!
    assert_eq!(
        unit(&snap_3, "a1").energy_milli - energy_before_break,
        20_000 + 6_600,
        "Breaking War Armor must restore 6% Max Energy (6600 milli) to Arlan"
    );

    // Hit 4 (he1: War Armor already 0: deals +10% Max HP post-break damage!)
    let cmd = basic_on(&battle, "he1", "war");
    battle.apply(&cmd).unwrap();
    let hp_after_4 = unit(&battle.snapshot(), "war").hp;
    let dmg_4 = hp_after_3 - hp_after_4;
    let expected_post_break = max_hp * 10 / 100;
    assert!(
        dmg_4 >= expected_post_break + dmg_1,
        "4th hit while War Armor broken must deal +10% Max HP ({expected_post_break}) and no 10% DR, got {dmg_4}"
    );

    // Now test 4012010 attacking while War Armor == 0 -> inflicts Reverberation on SELF!
    // Allies at SPD 140/135/130 act at ~71/74/77 AV (breaking War Armor -> war delayed to ~108.3 AV),
    // so war acts while broken BEFORE allies' 2nd turn (~142 AV), then h1 hits war to upgrade to StrongReverberation!
    let plan2 = PreparedBattle::official_encounter(
        &[
            hook("h1", 140_000_000, 50_000, 50),
            pela("p1", 135_000_000, 50_000, 50),
            arlan("a1", 130_000_000, 50_000, 50),
        ],
        &[vec![official_enemy("war", "4012010", 80)]],
        19,
        3,
    )
    .unwrap();
    let mut battle2 = Battle::start(&plan2, LogMode::Detailed);
    for aid in ["h1", "p1", "a1"] {
        let cmd = basic_on(&battle2, aid, "war");
        battle2.apply(&cmd).unwrap();
    }
    let mut saw_self_reverb = false;
    let mut saw_self_strong = false;
    for _ in 0..10 {
        if battle2.outcome() != Outcome::Ongoing {
            break;
        }
        if battle2.events().iter().any(|ev| {
            matches!(ev.kind, EventKind::StatusApplied(StatusKind::Reverberation))
                && ev.target_id.as_deref() == Some("war")
        }) {
            saw_self_reverb = true;
        }
        if battle2.events().iter().any(|ev| {
            matches!(
                ev.kind,
                EventKind::StatusApplied(StatusKind::StrongReverberation)
            ) && ev.target_id.as_deref() == Some("war")
        }) {
            saw_self_strong = true;
            break;
        }
        let legal = battle2.legal_actions();
        let cmd = legal
            .into_iter()
            .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("war"))
            .unwrap();
        battle2.apply(&cmd).unwrap();
    }
    assert!(
        saw_self_reverb,
        "4012010 attacking with 0 War Armor must inflict Reverberation on itself"
    );
    assert!(
        saw_self_strong,
        "Attacking 4012010 while self-Reverberation active must upgrade to StrongReverberation"
    );
}

#[test]
fn furiae_philosopher_4012020_preach_and_eternal_fire_death_buff() {
    // 1. With a teammate, 4012020 uses Skill01 「斗争即正义」 on the teammate.
    let plan = PreparedBattle::official_encounter(
        &[arlan("a1", 80_000_000, 50_000, 90_000)],
        &[vec![
            official_enemy("scholar", "4012020", 80),
            official_enemy("mate", "4022010", 80),
        ]],
        23,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let preached = battle.events().iter().any(|ev| {
        matches!(ev.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced))
            && ev.source_id.as_deref() == Some("scholar")
            && ev.target_id.as_deref() == Some("mate")
    });
    assert!(
        preached,
        "4012020 must use 「斗争即正义」 on living teammate"
    );

    // 2. Killing 4012020 grants killer a1 「永恒的活火」 (+30% SPD & +30% DMG for 2 turns).
    let cmd = skill_on(&battle, "a1", "scholar");
    battle.apply(&cmd).unwrap();
    assert_eq!(unit(&battle.snapshot(), "scholar").hp, 0);
    let speed_up = battle.events().iter().any(|ev| {
        matches!(ev.kind, EventKind::StatusApplied(StatusKind::SpeedUp))
            && ev.source_id.as_deref() == Some("scholar")
            && ev.target_id.as_deref() == Some("a1")
    });
    assert!(
        speed_up,
        "Killing 4012020 must grant killer SpeedUp via 「永恒的活火」"
    );
}

#[test]
fn furiae_archer_4012030_five_shot_volley_vs_broken_single_shot() {
    // With War Armor > 0: 4012030 fires 5 shots across 4 distinct party members right-to-left:
    // Each gets 1 marked shot (SP 8 = 8_000 milli), plus 5th shot hits a random ally for SP 4 (4_000 milli) + bonus hit (SP 0)!
    // Starting energies (50% of max): arlan 55_000, hook 60_000, pela 55_000, herta 55_000 -> total base = 225_000.
    // Total party energy gained across all 4 allies = 4 * 8_000 + 4_000 = 36_000 milli!
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("a1", 80_000_000, 50_000, 100),
            hook("h1", 80_000_000, 50_000, 100),
            pela("p1", 80_000_000, 50_000, 100),
            herta("he1", 80_000_000, 50_000, 100),
        ],
        &[vec![official_enemy("archer", "4012030", 80)]],
        29,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();
    let total_energy: u32 = ["a1", "h1", "p1", "he1"]
        .iter()
        .map(|id| unit(&snap, id).energy_milli)
        .sum();
    assert_eq!(
        total_energy - 225_000,
        36_000,
        "Shielded 4012030 volley must grant 4*8 + 4 = 36 Energy total across party"
    );
    for id in ["a1", "h1", "p1", "he1"] {
        assert!(
            unit(&snap, id).hp < unit(&snap, id).max_hp,
            "All 4 party members must be hit by shielded 5-shot volley ({id})"
        );
    }

    // With War Armor broken (0 layers): 4012030 fires only 1 shot!
    // Allies at SPD 140/135/130 act at ~71/74/77 AV (breaking War Armor -> archer delayed to ~108.3 AV),
    // so archer acts while broken BEFORE allies' 2nd turn (~142 AV).
    let plan2 = PreparedBattle::official_encounter(
        &[
            hook("h1", 140_000_000, 50_000, 50),
            pela("p1", 135_000_000, 50_000, 50),
            arlan("a1", 130_000_000, 50_000, 50),
        ],
        &[vec![official_enemy("archer", "4012030", 80)]],
        31,
        3,
    )
    .unwrap();
    let mut battle2 = Battle::start(&plan2, LogMode::Detailed);
    for aid in ["h1", "p1", "a1"] {
        let cmd = basic_on(&battle2, aid, "archer");
        battle2.apply(&cmd).unwrap();
    }
    // After a1's hit breaks War Armor, battle advances to h1's 2nd turn (~142 AV), during which archer acted at ~108.3 AV!
    let archer_attacks = battle2
        .events()
        .iter()
        .filter(|ev| {
            matches!(ev.kind, EventKind::EnemyAttack) && ev.source_id.as_deref() == Some("archer")
        })
        .count();
    assert_eq!(
        archer_attacks, 1,
        "Broken 4012030 must fire only 1 shot instead of 5"
    );
}

#[test]
fn furiae_choir_4012040_war_armor_halo_raises_teammate_layers_and_casts_blast() {
    // 4012040 enters battle in 战歌 Halo, raising teammate 4012010's War Armor from 3 -> 5 layers!
    let plan = PreparedBattle::official_encounter(
        &[arlan("a1", 500_000_000, 50_000, 100)],
        &[vec![
            official_enemy("choir", "4012040", 80),
            official_enemy("war", "4012010", 80),
        ]],
        37,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let war_max = unit(&battle.snapshot(), "war").max_hp;
    let break_threshold = war_max * 30 / 100;

    // Hits 1..4 on war should NOT break its 5-layer enhanced War Armor!
    for hit in 1..=4 {
        let hp_before = unit(&battle.snapshot(), "war").hp;
        let cmd = basic_on(&battle, "a1", "war");
        battle.apply(&cmd).unwrap();
        let hp_after = unit(&battle.snapshot(), "war").hp;
        assert!(
            hp_before - hp_after < break_threshold,
            "Hit {hit} should NOT break 5-layer Choir-enhanced War Armor"
        );
    }
    // Hit 5 breaks war's 5-layer War Armor!
    let hp_before_5 = unit(&battle.snapshot(), "war").hp;
    let cmd = basic_on(&battle, "a1", "war");
    battle.apply(&cmd).unwrap();
    let hp_after_5 = unit(&battle.snapshot(), "war").hp;
    assert!(
        hp_before_5 - hp_after_5 >= break_threshold,
        "Hit 5 must break 5-layer Choir-enhanced War Armor"
    );
}

#[test]
fn meteoric_eagle_4022010_turn1_attack_then_fast_action_on_teammate() {
    // 4022010 Turn 1 uses 划破夜空 (200% Wind Single, SP 5), then Turn 2 uses 如流星闪耀 granting FastAction (风行)
    // to teammate 4012010, causing 4012010 to act twice back-to-back!
    let plan = PreparedBattle::official_encounter(
        &[arlan("a1", 40_000_000, 50_000, 100)],
        &[vec![
            official_enemy("harpy", "4022010", 80),
            official_enemy("war", "4012010", 80),
        ]],
        41,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let harpy_attacks = battle
        .events()
        .iter()
        .filter(|ev| {
            matches!(ev.kind, EventKind::EnemyAttack) && ev.source_id.as_deref() == Some("harpy")
        })
        .count();
    let fast_action_applied = battle.events().iter().any(|ev| {
        matches!(ev.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced))
            && ev.source_id.as_deref() == Some("harpy")
            && ev.target_id.as_deref() == Some("war")
    });
    assert!(
        harpy_attacks >= 1,
        "Harpy must attack on Turn 1 with 划破夜空 before using Skill02"
    );
    assert!(
        fast_action_applied,
        "Harpy must apply FastAction (风行) to teammate on Turn 2"
    );
}

#[test]
fn batch11_log_mode_off_vs_detailed_determinism() {
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("a1", 130_000_000, 50_000, 2_000),
            hook("h1", 120_000_000, 50_000, 2_000),
        ],
        &[vec![
            official_enemy("sting", "8022010", 80),
            official_enemy("lesser", "8022020", 80),
            official_enemy("choir", "4012040", 80),
            official_enemy("harpy", "4022010", 80),
        ]],
        99,
        3,
    )
    .unwrap();

    let mut off = Battle::start(&plan, LogMode::Off);
    let mut detailed = Battle::start(&plan, LogMode::Detailed);
    assert_eq!(off.snapshot(), detailed.snapshot());

    for _ in 0..16 {
        if off.outcome() != Outcome::Ongoing {
            break;
        }
        let legal_off = off.legal_actions();
        let legal_det = detailed.legal_actions();
        assert_eq!(legal_off, legal_det);
        let cmd = legal_off
            .iter()
            .find(|c| c.action == Action::Skill)
            .or_else(|| legal_off.first())
            .cloned()
            .unwrap();
        off.apply(&cmd).unwrap();
        detailed.apply(&cmd).unwrap();
        assert_eq!(off.snapshot(), detailed.snapshot());
    }
}
