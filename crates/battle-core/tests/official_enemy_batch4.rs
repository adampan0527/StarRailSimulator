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
            effect_hit_rate_bp: 20_000,
            energy_regeneration_bp: 10_000,
            healing_bp: 0,
            effect_resistance_bp: 0,
        },
        skill_parameters: [
            ("skill.110901".into(), vec![1.0]),
            ("skill.110902".into(), vec![2.4, 1.0, 2.0, 0.65]),
            ("skill.110903".into(), vec![4.0]),
            ("skill.110904".into(), vec![1.0, 5.0]),
            ("skill.110909".into(), vec![2.8, 1.0, 2.0, 0.65, 0.8]),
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

fn serval(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1103".into(),
        combat_type: CombatType {
            path: CombatPath::Erudition,
            element: Element::Thunder,
        },
        energy_capacity: 100,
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
            effect_hit_rate_bp: 20_000,
            energy_regeneration_bp: 10_000,
            healing_bp: 0,
            effect_resistance_bp: 0,
        },
        skill_parameters: [
            ("skill.110301".into(), vec![1.0]),
            ("skill.110302".into(), vec![1.4, 0.6, 0.8, 2.0, 1.04]),
            ("skill.110303".into(), vec![1.8, 2.0]),
            ("skill.110304".into(), vec![0.72]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn march_7th(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "march_7th.preservation".into(),
        combat_type: CombatType {
            path: CombatPath::Preservation,
            element: Element::Ice,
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
            base_aggro: 150,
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
            ("skill.100101".into(), vec![1.0]),
            ("skill.100102".into(), vec![0.57, 3.0, 0.3, 760.0, 5.0]),
            ("skill.100103".into(), vec![1.5, 0.5, 1.0, 0.6]),
            ("skill.100104".into(), vec![1.0, 2.0]),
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

fn unit<'a>(snapshot: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|entry| entry.unit_id == id)
        .expect("unit in snapshot")
}

#[test]
fn batch4_enemies_supported_prepare_and_match_log_off_deterministically() {
    let batch4_ids = [
        "2012010", // 入魔机巧•灯昼龙鱼
        "2022040", // 丰饶灵兽•娄金
        "2032010", // 玄爪狼卒
        "2032020", // 蚀月狼卒
        "3002030", // 惊梦剧团的气泡锂犬
        "3012020", // 忆域迷因「我心支离破碎」
        "2002010", // 云骑巡防士卒
    ];
    for id in batch4_ids {
        assert!(
            supports_official_enemy(id),
            "Batch 4 enemy {id} must be supported"
        );
        let stats = official_enemy_stats(id, 80)
            .unwrap_or_else(|error| panic!("enemy {id} stats failed: {error}"));
        assert!(stats.hp > 0 && stats.attack > 0 && stats.max_toughness > 0);
        let plan = PreparedBattle::official_encounter(
            &[arlan("ally.arlan", 100_000_000, 20_000, 2_000)],
            &[vec![enemy("enemy.one", id, 80)]],
            7,
            3,
        )
        .unwrap_or_else(|error| panic!("enemy {id} failed to prepare: {error}"));
        let detailed = Battle::start(&plan, LogMode::Detailed);
        let silent = Battle::start(&plan, LogMode::Off);
        assert_eq!(detailed.outcome(), Outcome::Ongoing);
        assert_eq!(detailed.snapshot(), silent.snapshot());
    }
}

#[test]
fn illumination_dragonfish_aoe_random_def_down_and_deathrattle_candle_flame() {
    // Part 1: Active Skill 201201001 宵明 (AoE Fire 150%, SP 5, random up to 2 targets when >2 allies alive).
    let aoe_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a1", 50_000_000, 40_000, 1_500),
            herta("ally.a2", 50_000_000, 40_000, 1_500),
            serval("ally.a3", 50_000_000, 40_000, 1_500),
            hook("ally.a4", 50_000_000, 40_000, 1_500),
        ],
        &[vec![enemy("enemy.fish", "2012010", 80)]],
        11,
        3,
    )
    .unwrap();
    let aoe_battle = Battle::start(&aoe_plan, LogMode::Detailed);
    let snap = aoe_battle.snapshot();
    let expected_start_energy = [
        ("ally.a1", 55_000_u32),
        ("ally.a2", 55_000_u32),
        ("ally.a3", 50_000_u32),
        ("ally.a4", 60_000_u32),
    ];
    let fish_attacks = aoe_battle
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::EnemyAttack)
        .count();
    assert!(fish_attacks >= 1);
    for (id, start_e) in expected_start_energy {
        assert!(
            unit(&snap, id).hp < 40_000,
            "Dragonfish AoE must hit all 4 allies ({id})"
        );
        assert_eq!(
            unit(&snap, id).energy_milli,
            start_e + 5_000 * u32::try_from(fish_attacks).unwrap(),
            "Dragonfish AoE must grant 5_000 energy per hit to {id}"
        );
    }
    let def_downs = aoe_battle
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::StatusApplied(StatusKind::DefenseDown))
        .count();
    assert!(
        def_downs <= fish_attacks * 2,
        "Dragonfish AoE must cap DEF down picks at 2 targets per cast when >2 allies alive (got {def_downs} in {fish_attacks} casts)"
    );

    // Part 2: Deathrattle 201201002 烛花 explodes on all enemy teammates:
    // Fire 40% Caster Max HP + 10 Toughness (Fire-weak Frostspawn 8001020 breaks!) + 100% DEF down 30% 2t.
    let boom_plan = PreparedBattle::official_encounter(
        &[arlan("ally.nuke", 200_000_000, 40_000, 90_000)],
        &[vec![
            enemy("enemy.fish", "2012010", 80),
            enemy("enemy.frost", "8001020", 80), // Fire-weak, 10 toughness -> broken by 10 Fire toughness!
            enemy("enemy.flame", "8001010", 80), // NOT Fire-weak, 10 toughness -> keeps toughness!
        ]],
        3,
        3,
    )
    .unwrap();
    let mut boom_battle = Battle::start(&boom_plan, LogMode::Detailed);
    let frost_hp_before = unit(&boom_battle.snapshot(), "enemy.frost").hp;
    let flame_hp_before = unit(&boom_battle.snapshot(), "enemy.flame").hp;

    boom_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.nuke".into(),
            action: Action::Basic,
            target_id: Some("enemy.fish".into()),
        })
        .unwrap();

    let after = boom_battle.snapshot();
    assert_eq!(unit(&after, "enemy.fish").hp, 0);
    assert!(
        unit(&after, "enemy.frost").hp < frost_hp_before,
        "Candle Flame deathrattle must damage Fire-weak teammate"
    );
    assert!(
        unit(&after, "enemy.flame").hp < flame_hp_before,
        "Candle Flame deathrattle must damage non-Fire-weak teammate"
    );
    assert_eq!(
        unit(&after, "enemy.frost").toughness,
        0,
        "Candle Flame 10 Fire toughness must break Fire-weak Frostspawn"
    );
    assert_eq!(
        unit(&after, "enemy.flame").toughness,
        10,
        "Candle Flame Fire toughness must not reduce non-Fire-weak Flamespawn toughness"
    );
    for mate in ["enemy.frost", "enemy.flame"] {
        assert!(
            boom_battle.events().iter().any(|event| {
                event.kind == EventKind::StatusApplied(StatusKind::DefenseDown)
                    && event.source_id.as_deref() == Some("enemy.fish")
                    && event.target_id.as_deref() == Some(mate)
            }),
            "Candle Flame deathrattle must inflict DefenseDown on {mate}"
        );
    }
}

#[test]
fn abundance_sprite_golden_hound_attacks_and_deathrattle_advances_adjacent_only() {
    // Part 1: Active Skill 202204001 角牴 (Wind 250%, SP 10).
    let attack_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 60_000_000, 40_000, 1_000)],
        &[vec![enemy("enemy.hound", "2022040", 80)]],
        5,
        3,
    )
    .unwrap();
    let attack_battle = Battle::start(&attack_plan, LogMode::Detailed);
    let snap = attack_battle.snapshot();
    assert!(unit(&snap, "ally.arlan").hp < 40_000);
    assert_eq!(
        (unit(&snap, "ally.arlan").energy_milli - 55_000) % 10_000,
        0,
        "Golden Hound attack must grant 10_000 energy per hit"
    );

    // Part 2: Deathrattle 202204002 嗥吠 advances ONLY adjacent enemies (left & right) to immediate action (gauge 0),
    // leaving non-adjacent slot 3 untouched!
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.fast1", 250_000_000, 40_000, 90_000),
            herta("ally.fast2", 240_000_000, 40_000, 1_000),
        ],
        &[vec![
            enemy("enemy.left", "8001010", 80),
            enemy("enemy.hound", "2022040", 80),
            enemy("enemy.right", "8001020", 80),
            enemy("enemy.far", "8001040", 80),
        ]],
        9,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let far_gauge_before = unit(&battle.snapshot(), "enemy.far").gauge_quanta;

    battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.fast1".into(),
            action: Action::Basic,
            target_id: Some("enemy.hound".into()),
        })
        .unwrap();

    for adjacent in ["enemy.left", "enemy.right"] {
        assert!(
            battle.events().iter().any(|event| {
                matches!(
                    event.kind,
                    EventKind::GaugeShifted {
                        after_quanta: 0,
                        ..
                    }
                ) && event.source_id.as_deref() == Some("enemy.hound")
                    && event.target_id.as_deref() == Some(adjacent)
            }),
            "Golden Hound deathrattle must advance adjacent {adjacent} to gauge 0"
        );
    }
    assert!(
        battle.events().iter().all(|event| {
            !(matches!(event.kind, EventKind::GaugeShifted { .. })
                && event.source_id.as_deref() == Some("enemy.hound")
                && event.target_id.as_deref() == Some("enemy.far"))
        }),
        "Golden Hound deathrattle must NOT advance non-adjacent enemy.far"
    );
    assert!(
        unit(&battle.snapshot(), "enemy.far").gauge_quanta <= far_gauge_before
            && unit(&battle.snapshot(), "enemy.far").gauge_quanta > 0
    );
}

#[test]
fn sableclaw_wolftrooper_moon_rage_boosts_speed_inflicts_bleed_breaks_and_countdown_ends() {
    // 3 Sableclaw Wolftroopers (2032010, Lv80 SPD 144) vs 2 slow allies (SPD 45):
    // Before 6 attacks (turns at ~69.4 AV & ~138.9 AV): 6th attack triggers Moon Rage!
    // In Moon Rage: +30% base SPD, Blast (180%/180%) inflicts Physical Bleed, and `countdown:moon_rage` spawns at 70 SPD.
    let base_speed = official_enemy_stats("2032010", 80).unwrap().speed_micros;
    let rage_speed = base_speed + base_speed * 3_000 / 10_000;

    let plan = PreparedBattle::official_encounter(
        &[
            hook("ally.left", 45_000_000, 80_000, 2_000),
            arlan("ally.right", 45_000_000, 80_000, 2_000),
        ],
        &[vec![
            enemy("enemy.w1", "2032010", 80),
            enemy("enemy.w2", "2032010", 80),
            enemy("enemy.w3", "2032010", 80),
        ]],
        7,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();

    // Moon Rage must have activated after the 6th enemy attack, boosting all 3 wolves' SPD by +30%.
    assert_eq!(unit(&snap, "enemy.w1").speed_micros, rage_speed);
    assert_eq!(unit(&snap, "enemy.w2").speed_micros, rage_speed);
    assert_eq!(unit(&snap, "enemy.w3").speed_micros, rage_speed);
    assert!(
        battle
            .action_order()
            .iter()
            .any(|entry| entry.unit_id == "countdown:moon_rage"),
        "Moon Rage countdown must appear in action_order"
    );
    // Moon Rage Blast must inflict Physical Bleed, which ticks when ally.left starts their turn!
    assert!(
        battle.events().iter().any(|event| {
            matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    hp_loss,
                    ..
                } if hp_loss > 0
            ) && event.target_id.as_deref() == Some("ally.left")
        }),
        "Moon Rage Sableclaw Blast must inflict Bleed that deals DoT at ally turn start"
    );

    // Fire-weak Sableclaw (toughness 30) breaks on Hook Ultimate (30 Fire toughness) -> immediately loses Moon Rage!
    battle
        .apply(&Command {
            decision_index: snap.decision_index,
            actor_id: "ally.left".into(),
            action: Action::Ultimate,
            target_id: Some("enemy.w1".into()),
        })
        .unwrap();
    let after_break = battle.snapshot();
    assert_eq!(unit(&after_break, "enemy.w1").toughness, 0);
    assert_eq!(
        unit(&after_break, "enemy.w1").speed_micros,
        base_speed,
        "Breaking Sableclaw must immediately dispel its Moon Rage +30% SPD"
    );
    assert_eq!(
        unit(&after_break, "enemy.w2").speed_micros,
        rage_speed,
        "Unbroken companion must remain in Moon Rage until countdown expires"
    );

    // Advance until Moon Rage countdown (70 SPD = ~142.86 AV after activation) expires and dispels remaining wolves.
    for _ in 0..8 {
        if !battle
            .action_order()
            .iter()
            .any(|entry| entry.unit_id == "countdown:moon_rage")
        {
            break;
        }
        let cmd = battle.legal_actions()[0].clone();
        battle.apply(&cmd).unwrap();
    }
    assert!(
        battle
            .action_order()
            .iter()
            .all(|entry| entry.unit_id != "countdown:moon_rage"),
        "Moon Rage countdown must finish and clear itself"
    );
    assert_eq!(
        unit(&battle.snapshot(), "enemy.w2").speed_micros,
        base_speed,
        "Moon Rage countdown expiry must restore base speed on unbroken wolves"
    );
}

#[test]
fn eclipse_wolftrooper_shares_bloodlust_and_heals_40_percent_in_moon_rage() {
    // Mixed Borisin pack: 2x Eclipse Wolftrooper (2032020) + 1x Sableclaw Wolftrooper (2032010).
    // Fast ally damages enemy.e1 before Moon Rage; after 6 shared attacks Moon Rage triggers,
    // and enemy.e1 heals 40% of its Max HP upon attacking while in Moon Rage!
    let base_speed = official_enemy_stats("2032020", 80).unwrap().speed_micros;
    let rage_speed = base_speed + base_speed * 3_000 / 10_000;
    let max_hp = official_enemy_stats("2032020", 80).unwrap().hp;
    let expected_heal = (u64::from(max_hp) * 4_000 / 10_000) as u32;

    let plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 160_000_000, 80_000, 12_000)],
        &[vec![
            enemy("enemy.e1", "2032020", 80),
            enemy("enemy.e2", "2032020", 80),
            enemy("enemy.s1", "2032010", 80),
        ]],
        13,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Arlan (SPD 160) acts first and damages enemy.e1 (leaves >40% missing HP without killing it).
    battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Skill,
            target_id: Some("enemy.e1".into()),
        })
        .unwrap();
    // Before Moon Rage (only 3 enemy attacks after Arlan's first turn), enemy.e1 must NOT have healed.
    assert!(
        battle.events().iter().all(|event| {
            !(matches!(event.kind, EventKind::Heal { amount } if amount > 0)
                && event.target_id.as_deref() == Some("enemy.e1"))
        }),
        "Eclipse Wolftrooper must not heal before Moon Rage activates"
    );

    // Keep letting turns pass (attacking enemy.e1 lightly with Basic so it stays missing >=40% HP) until Moon Rage triggers and e1 attacks in Moon Rage.
    let mut saw_rage_speed = false;
    let mut saw_expected_heal = false;
    for _ in 0..5 {
        let snap = battle.snapshot();
        if unit(&snap, "enemy.e1").speed_micros == rage_speed {
            saw_rage_speed = true;
        }
        if battle.events().iter().any(|event| {
            matches!(event.kind, EventKind::Heal { amount } if amount == expected_heal)
                && event.source_id.as_deref() == Some("enemy.e1")
                && event.target_id.as_deref() == Some("enemy.e1")
        }) {
            saw_expected_heal = true;
            break;
        }
        let target = if unit(&snap, "enemy.e1").hp > max_hp / 2 {
            "enemy.e1"
        } else {
            "enemy.e2"
        };
        battle
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id: "ally.arlan".into(),
                action: Action::Basic,
                target_id: Some(target.into()),
            })
            .unwrap();
    }
    assert!(
        saw_rage_speed,
        "Eclipse Wolftrooper must enter Moon Rage (+30% SPD) via shared Bloodlust"
    );
    assert!(
        saw_expected_heal,
        "Eclipse Wolftrooper must heal 40% Max HP ({expected_heal}) after attacking in Moon Rage"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn bubble_hound_stacks_soulglad_revelry_scales_damage_and_deathrattle_buffs_and_bleeds_adjacent() {
    // Part 1: SoulGlad Revelry stacks on hit (up to 4) and scales Skill01 (250% + 30%/stack).
    let unstacked_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 60_000_000, 40_000, 1_000)],
        &[vec![enemy("enemy.dog", "3002030", 80)]],
        5,
        3,
    )
    .unwrap();
    let unstacked = Battle::start(&unstacked_plan, LogMode::Detailed);
    let dmg_at_0_stacks = unstacked
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.dog") => Some(amount),
            _ => None,
        })
        .expect("unstacked Bubble Hound attack damage");

    let stacked_plan = PreparedBattle::official_encounter(
        &[
            herta("ally.h1", 250_000_000, 40_000, 500),
            march_7th("ally.m1", 240_000_000, 40_000, 500),
        ],
        &[vec![enemy("enemy.dog", "3002030", 80)]],
        5,
        3,
    )
    .unwrap();
    let mut stacked = Battle::start(&stacked_plan, LogMode::Detailed);
    // Two fast allies hit Bubble Hound (2 stacks -> 250% + 60% = 310% ATK multiplier).
    for _ in 0..2 {
        let snap = stacked.snapshot();
        let actor_id = stacked.legal_actions()[0].actor_id.clone();
        stacked
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id,
                action: Action::Basic,
                target_id: Some("enemy.dog".into()),
            })
            .unwrap();
    }
    // Wait for Bubble Hound's attack.
    while !stacked.events().iter().any(|event| {
        event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.dog")
    }) {
        let snap = stacked.snapshot();
        let actor_id = stacked.legal_actions()[0].actor_id.clone();
        stacked
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id,
                action: Action::Basic,
                target_id: Some("enemy.dog".into()),
            })
            .unwrap();
    }
    let dmg_at_stacked = stacked
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.dog") => Some(amount),
            _ => None,
        })
        .expect("stacked Bubble Hound attack damage");
    assert!(
        dmg_at_stacked > dmg_at_0_stacks,
        "SoulGlad Revelry stacks must increase Bubble Hound Skill01 damage ({dmg_at_stacked} > {dmg_at_0_stacks})"
    );

    // Part 2: Deathrattle 300203002 泼洒甜蜜 hits adjacent enemies (1% Max HP + 10 Physical toughness),
    // grants +30% SPD (2t), and inflicts `stacks` stacks of Bleed (2.5% target Max HP/stack, 2t).
    let left_base_speed = official_enemy_stats("1012010", 80).unwrap().speed_micros;
    let left_speed_up = left_base_speed + left_base_speed * 3_000 / 10_000;
    let boom_plan = PreparedBattle::official_encounter(
        &[
            hook("ally.poke1", 260_000_000, 60_000, 500),
            march_7th("ally.poke2", 250_000_000, 60_000, 500),
            arlan("ally.nuke", 240_000_000, 60_000, 90_000),
        ],
        &[vec![
            enemy("enemy.left", "1012010", 80), // Physical-weak Automaton Hound, 20 toughness -> loses 10 toughness!
            enemy("enemy.dog", "3002030", 80),
            enemy("enemy.right", "2023020", 80), // High HP elite to verify Bleed scales with target Max HP!
            enemy("enemy.far", "8001010", 80),
        ]],
        17,
        3,
    )
    .unwrap();
    let mut boom = Battle::start(&boom_plan, LogMode::Detailed);
    let left_hp_before = unit(&boom.snapshot(), "enemy.left").hp;
    let right_hp_before = unit(&boom.snapshot(), "enemy.right").hp;
    let far_hp_before = unit(&boom.snapshot(), "enemy.far").hp;
    // 2 light pokes + 1 lethal nuke = 3 stacks of SoulGlad Revelry!
    for _ in 0..3 {
        let snap = boom.snapshot();
        let actor_id = boom.legal_actions()[0].actor_id.clone();
        boom.apply(&Command {
            decision_index: snap.decision_index,
            actor_id,
            action: Action::Basic,
            target_id: Some("enemy.dog".into()),
        })
        .unwrap();
    }
    let after_boom = boom.snapshot();
    assert_eq!(unit(&after_boom, "enemy.dog").hp, 0);
    assert!(unit(&after_boom, "enemy.left").hp < left_hp_before);
    assert_eq!(
        unit(&after_boom, "enemy.left").toughness,
        10,
        "Bubble Hound deathrattle must deal 10 Physical toughness to Physical-weak adjacent enemy"
    );
    assert_eq!(
        unit(&after_boom, "enemy.left").speed_micros,
        left_speed_up,
        "Bubble Hound deathrattle must grant +30% SPD to adjacent enemies"
    );
    assert!(unit(&after_boom, "enemy.right").hp < right_hp_before);
    assert_eq!(
        unit(&after_boom, "enemy.far").hp,
        far_hp_before,
        "Bubble Hound deathrattle must NOT damage non-adjacent enemy.far"
    );
    // Advance until enemy.right takes its turn so the 3-stack Bleed (7.5% of elite Max HP) ticks!
    for _ in 0..6 {
        if boom.events().iter().any(|event| {
            matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    hp_loss,
                    ..
                } if hp_loss > 0
            ) && event.target_id.as_deref() == Some("enemy.right")
        }) {
            break;
        }
        let cmd = boom.legal_actions()[0].clone();
        boom.apply(&cmd).unwrap();
    }
    let bleed_tick = boom
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                amount,
                ..
            } if event.target_id.as_deref() == Some("enemy.right") => Some(amount),
            _ => None,
        })
        .expect("Bubble Hound deathrattle Bleed must tick on adjacent enemy.right");
    // 3 stacks * 2.5% = 7.5% of Malefic Ape Max HP (~120k) -> base ~9,000, after DEF/RES/toughness > 2,000!
    assert!(
        bleed_tick > 2_000,
        "3-stack Bubble Hound Bleed must scale with target Max HP (not capped by low ATK), got {bleed_tick}"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn heartbreaker_safeguard_reduces_damage_then_break_delays_and_vulnerabilizes_until_recovery() {
    // Heartbreaker (3012020): weak to Ice/Thunder/Imaginary, 20 toughness (60 raw).
    // Safeguard: -60% DMG taken while unbroken; on Break: +75% extra action delay (+25% base = +100% total)
    // and +50% Vulnerability until toughness recovers!
    let plan = PreparedBattle::official_encounter(
        &[herta("ally.herta", 250_000_000, 40_000, 1_500)],
        &[vec![enemy("enemy.hb", "3012020", 80)]],
        7,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && event.target_id.as_deref() == Some("enemy.hb")
    }));

    // Attack 1 (Ice Basic, 10 toughness: 20 -> 10): Safeguard (-60% DMG) is active!
    battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.hb".into()),
        })
        .unwrap();
    let dmg_under_safeguard = battle
        .events()
        .iter()
        .rev()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.target_id.as_deref() == Some("enemy.hb") => Some(amount),
            _ => None,
        })
        .expect("unbroken damage under Safeguard");
    assert_eq!(unit(&battle.snapshot(), "enemy.hb").toughness, 10);
    assert_eq!(unit(&battle.snapshot(), "enemy.hb").vulnerability_bp, 0);

    // Attack 2 (Ice Basic, 10 toughness: 10 -> 0): Breaks Heartbreaker!
    let gauge_before_break = unit(&battle.snapshot(), "enemy.hb").gauge_quanta;
    let snap = battle.snapshot();
    battle
        .apply(&Command {
            decision_index: snap.decision_index,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.hb".into()),
        })
        .unwrap();
    let after_break = battle.snapshot();
    assert_eq!(unit(&after_break, "enemy.hb").toughness, 0);
    assert_eq!(
        unit(&after_break, "enemy.hb").vulnerability_bp,
        5_000,
        "Broken Heartbreaker must have +50% Vulnerability (5_000 bp)"
    );
    // Gauge jumped by ~100% of GAUGE_FULL (25% standard break + 75% Safeguard break delay) minus AV elapsed.
    assert!(
        unit(&after_break, "enemy.hb").gauge_quanta > gauge_before_break + 5_000_000_000_000,
        "Breaking Heartbreaker must apply 25% + 75% = 100% total action delay"
    );

    // Attack 3 (Ice Basic while broken): no 60% DR, no 0.9x unbroken penalty, +50% Vulnerability -> ~4.167x unbroken damage!
    battle
        .apply(&Command {
            decision_index: after_break.decision_index,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.hb".into()),
        })
        .unwrap();
    let dmg_while_broken = battle
        .events()
        .iter()
        .rev()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.target_id.as_deref() == Some("enemy.hb") => Some(amount),
            _ => None,
        })
        .expect("broken direct damage");
    // Exact ratio: broken / safeguard = (1.0 * 1.5) / (0.9 * 0.4) = 1.5 / 0.36 = 4.1667x.
    assert!(
        dmg_while_broken * 10 > dmg_under_safeguard * 40
            && dmg_while_broken * 10 < dmg_under_safeguard * 43,
        "Broken Basic ({dmg_while_broken}) must be ~4.17x Safeguard Basic ({dmg_under_safeguard})"
    );

    // Wait for Heartbreaker to recover from Weakness Break (use low-attack Herta so it survives to recover).
    let recover_plan = PreparedBattle::official_encounter(
        &[herta("ally.herta", 130_000_000, 40_000, 300)],
        &[vec![enemy("enemy.hb", "3012020", 80)]],
        7,
        3,
    )
    .unwrap();
    let mut recover = Battle::start(&recover_plan, LogMode::Detailed);
    // Break Heartbreaker (2 Ice Basics: 20 -> 10 -> 0).
    for _ in 0..2 {
        let snap = recover.snapshot();
        recover
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id: "ally.herta".into(),
                action: Action::Basic,
                target_id: Some("enemy.hb".into()),
            })
            .unwrap();
    }
    assert_eq!(unit(&recover.snapshot(), "enemy.hb").toughness, 0);
    assert_eq!(
        unit(&recover.snapshot(), "enemy.hb").vulnerability_bp,
        5_000
    );
    // Keep passing turns with Basic until Heartbreaker's turn arrives and toughness recovers!
    for _ in 0..8 {
        if unit(&recover.snapshot(), "enemy.hb").toughness > 0 {
            break;
        }
        let snap = recover.snapshot();
        recover
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id: "ally.herta".into(),
                action: Action::Basic,
                target_id: Some("enemy.hb".into()),
            })
            .unwrap();
    }
    let recovered = recover.snapshot();
    assert_eq!(unit(&recovered, "enemy.hb").toughness, 20);
    assert_eq!(
        unit(&recovered, "enemy.hb").vulnerability_bp,
        0,
        "Toughness recovery must clear Safeguard Broken Vulnerability"
    );
    assert!(
        recover.events().iter().any(|event| {
            event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.hb")
        }),
        "Recovered Heartbreaker must execute Skill03 Repulse"
    );
}

#[test]
fn cloud_knights_patroller_inflicts_vulnerability_and_increases_follow_up_damage() {
    // Cloud Knights Patroller (2002010, Lv80 SPD 144) vs slow Arlan (SPD 45):
    // Turn 1 (~69.4 AV): Wind 250% (+15_000 energy) + 100% Vulnerability (+25% DMG taken, 2t).
    // Turn 2 (~138.9 AV): Wind 250% (+15_000 energy) hits vulnerable Arlan for ~1.25x Turn 1 damage!
    let plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 45_000_000, 40_000, 1_500)],
        &[vec![enemy("enemy.knight", "2002010", 80)]],
        3,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();
    assert_eq!(
        unit(&snap, "ally.arlan").vulnerability_bp,
        2_500,
        "Cloud Knights Patroller must inflict 25% Vulnerability (2_500 bp)"
    );
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::Vulnerability)
            && event.source_id.as_deref() == Some("enemy.knight")
            && event.target_id.as_deref() == Some("ally.arlan")
    }));
    let hits: Vec<u32> = battle
        .events()
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.knight") => Some(amount),
            _ => None,
        })
        .collect();
    assert!(
        hits.len() >= 2,
        "Patroller must act at least twice before SPD 45 ally"
    );
    assert_eq!(
        unit(&snap, "ally.arlan").energy_milli,
        55_000 + 15_000 * u32::try_from(hits.len()).unwrap(),
        "Each Cloud Knights Patroller hit must grant 15_000 energy"
    );
    // Turn 2 hit should be 1.25x Turn 1 hit (within integer truncation of 1).
    let expected_second = hits[0] * 125 / 100;
    assert!(
        hits[1].abs_diff(expected_second) <= 1,
        "Second hit ({}) under 25% Vulnerability must be ~1.25x first hit ({}, expected {expected_second})",
        hits[1],
        hits[0]
    );
}
