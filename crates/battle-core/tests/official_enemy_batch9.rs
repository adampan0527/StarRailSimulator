use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, DamageKind, Element, EventKind, LogMode,
    OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind,
    UnitSnapshot, official_enemy_stats, supports_official_enemy,
};

fn arlan(unit_id: &str, speed_micros: u64, hp: u32, attack: u32, aggro: u16) -> OfficialCharacter {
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
            base_aggro: aggro,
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

fn herta(unit_id: &str, speed_micros: u64, hp: u32, attack: u32, aggro: u16) -> OfficialCharacter {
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
            base_aggro: aggro,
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

fn serval(unit_id: &str, speed_micros: u64, hp: u32, attack: u32, aggro: u16) -> OfficialCharacter {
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
            base_aggro: aggro,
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

fn asta(unit_id: &str, speed_micros: u64, hp: u32, attack: u32, aggro: u16) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1009".into(),
        combat_type: CombatType {
            path: CombatPath::Harmony,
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
            base_aggro: aggro,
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
            ("skill.100901".into(), vec![1.0]),
            ("skill.100902".into(), vec![0.5]),
            ("skill.100903".into(), vec![50.0, 2.0]),
            ("skill.100904".into(), vec![0.14, 5.0, 3.0]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn natasha(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    attack: u32,
    aggro: u16,
) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "natasha.abundance".into(),
        combat_type: CombatType {
            path: CombatPath::Abundance,
            element: Element::Physical,
        },
        energy_capacity: 90,
        level: 80,
        stats: OfficialStats {
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense: 1_000,
            base_defense: 1_000,
            base_aggro: aggro,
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
            ("skill.110501".into(), vec![1.0]),
            ("skill.110502".into(), vec![0.105, 0.072, 2.0, 280.0, 192.0]),
            ("skill.110503".into(), vec![0.138, 368.0]),
            ("skill.110504".into(), vec![0.5, 0.3]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn bronya(unit_id: &str, speed_micros: u64, hp: u32, attack: u32, aggro: u16) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1101".into(),
        combat_type: CombatType {
            path: CombatPath::Harmony,
            element: Element::Wind,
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
            base_aggro: aggro,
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
            ("skill.110101".into(), vec![1.0]),
            ("skill.110102".into(), vec![0.66, 1.0, 1.0, 1.0]),
            ("skill.110103".into(), vec![0.55, 0.16, 0.20, 2.0]),
            ("skill.110104".into(), vec![0.30]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn unit<'a>(snapshot: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|unit| unit.unit_id == id)
        .unwrap_or_else(|| panic!("missing unit {id}"))
}

fn act(battle: &mut Battle<'_>, actor_id: &str, action: Action, target_id: Option<&str>) {
    let command = Command {
        decision_index: battle.snapshot().decision_index,
        actor_id: actor_id.into(),
        action,
        target_id: target_id.map(str::to_owned),
    };
    battle.apply(&command).unwrap_or_else(|error| {
        panic!("command {actor_id} {action:?} -> {target_id:?} failed: {error}")
    });
}

#[test]
fn batch9_enemies_are_supported_and_stats_match_catalog() {
    let expected = [
        ("3002010", 30_u16, 120_000_000_u64), // 惊梦剧团的圆幕先生 (100 base * 1.20 @ Lv80, 90/3=30)
        ("3002020", 20_u16, 144_000_000_u64), // 惊梦剧团的幸运贩售 (120 base * 1.20 @ Lv80, 60/3=20)
        ("3002040", 30_u16, 96_000_000_u64),  // 惊梦剧团的发条暴徒 (80 base * 1.20 @ Lv80, 90/3=30)
        ("3012040", 30_u16, 180_000_000_u64), // 忆域迷因「虚荣永无餍足」 (150 base * 1.20 @ Lv80, 90/3=30)
        ("2022050", 30_u16, 120_000_000_u64), // 丰饶灵兽•奎木 (100 base * 1.20 @ Lv80, 90/3=30)
    ];
    for (id, toughness, speed_micros) in expected {
        assert!(
            supports_official_enemy(id),
            "Batch 9 enemy {id} must be supported"
        );
        let stats = official_enemy_stats(id, 80).expect("stats for Lv80");
        assert_eq!(stats.max_toughness, toughness, "toughness for {id}");
        assert_eq!(stats.speed_micros, speed_micros, "speed for {id}");
        assert!(stats.hp > 0 && stats.attack > 0 && stats.defense > 0);
    }
    let tv = official_enemy_stats("3002010", 80).unwrap();
    assert!(tv.weaknesses[Element::Ice.index()]);
    assert!(tv.weaknesses[Element::Thunder.index()]);
    assert!(tv.weaknesses[Element::Imaginary.index()]);
    assert!(!tv.weaknesses[Element::Fire.index()]);

    let seller = official_enemy_stats("3002020", 80).unwrap();
    assert!(seller.weaknesses[Element::Fire.index()]);
    assert!(seller.weaknesses[Element::Wind.index()]);
    assert!(!seller.weaknesses[Element::Physical.index()]);

    let clock = official_enemy_stats("3002040", 80).unwrap();
    assert!(clock.weaknesses[Element::Thunder.index()]);
    assert!(clock.weaknesses[Element::Quantum.index()]);
    assert!(!clock.weaknesses[Element::Fire.index()]);

    let ghost = official_enemy_stats("3012040", 80).unwrap();
    assert!(ghost.weaknesses[Element::Physical.index()]);
    assert!(ghost.weaknesses[Element::Fire.index()]);
    assert!(!ghost.weaknesses[Element::Ice.index()]);

    let lupus = official_enemy_stats("2022050", 80).unwrap();
    assert!(lupus.weaknesses[Element::Fire.index()]);
    assert!(lupus.weaknesses[Element::Wind.index()]);
    assert!(lupus.weaknesses[Element::Imaginary.index()]);
    assert!(!lupus.weaknesses[Element::Thunder.index()]);
}

#[test]
fn domescreen_starts_fright_drains_energy_flips_on_hit_and_switches_back() {
    // Part 1: Fast Mr. Domescreen (132 SPD at Lv80) acts before slow allies (100 SPD)
    // -> starts in Fright Channel, casts 惊吓播报 (AoE 160% ATK Quantum, 0 hit energy, -20% Max Energy fixed drain).
    let mut ally_a = asta("ally.asta", 100_000_000, 30_000, 100, 100);
    ally_a.stats.energy_regeneration_bp = 12_000; // 120% ERR: drain stays fixed -20%, surprise gain scales with ERR!
    let ally_b = natasha("ally.nat", 95_000_000, 30_000, 100, 100);
    let plan = PreparedBattle::official_encounter(
        &[ally_a, ally_b],
        &[vec![OfficialEnemy {
            unit_id: "enemy.tv".into(),
            enemy_id: "3002010".into(),
            level: 80,
        }]],
        7,
        3,
    )
    .expect("prepared battle");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Before first decision, Mr. Domescreen acted at 75.75 AV (132 SPD vs 100 SPD).
    let snap = battle.snapshot();
    assert_eq!(battle.ordinary_actor(), Some("ally.asta"));
    assert!(unit(&snap, "ally.asta").hp < 30_000);
    assert!(unit(&snap, "ally.nat").hp < 30_000);
    // Starting energy was 50% Max (60_000 for Asta 120 cap, 45_000 for Natasha 90 cap).
    // 惊吓播报 has spHit=0 and FixedAddMaxSPRatio = -0.2 (-24_000 for Asta, -18_000 for Natasha).
    assert_eq!(unit(&snap, "ally.asta").energy_milli, 36_000);
    assert_eq!(unit(&snap, "ally.nat").energy_milli, 27_000);

    // Part 2: Asta uses Basic ATK on Mr. Domescreen (Fire is NOT a weakness -> does not break!)
    // -> Passive 串台 flips Fright -> Surprise Channel (StatusApplied(EnemyEnhanced)).
    let events_before = battle.events().len();
    act(&mut battle, "ally.asta", Action::Basic, Some("enemy.tv"));
    assert!(battle.events()[events_before..].iter().any(|ev| {
        ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && ev.target_id.as_deref() == Some("enemy.tv")
    }));

    // Natasha uses non-attacking Skill on herself so Mr. Domescreen stays in Surprise Channel.
    // Mr. Domescreen acts next in Surprise Channel -> casts 惊喜综艺 (+50% Max Energy to 1 ally, ERR-scaled, no damage!).
    let events_before = battle.events().len();
    let asta_hp_before = unit(&battle.snapshot(), "ally.asta").hp;
    let asta_energy_before = unit(&battle.snapshot(), "ally.asta").energy_milli;
    let nat_energy_before = unit(&battle.snapshot(), "ally.nat").energy_milli;
    act(&mut battle, "ally.nat", Action::Skill, Some("ally.nat"));
    let snap_after_surprise = battle.snapshot();
    assert_eq!(unit(&snap_after_surprise, "ally.asta").hp, asta_hp_before);
    let tv_energy_events: Vec<_> = battle.events()[events_before..]
        .iter()
        .filter(|ev| {
            ev.source_id.as_deref() == Some("enemy.tv")
                && matches!(ev.kind, EventKind::Energy { .. })
        })
        .collect();
    assert_eq!(
        tv_energy_events.len(),
        1,
        "惊喜综艺 must restore energy to exactly 1 ally"
    );
    match tv_energy_events[0].target_id.as_deref() {
        Some("ally.asta") => {
            assert_eq!(
                unit(&snap_after_surprise, "ally.asta").energy_milli,
                (asta_energy_before + 72_000).min(120_000)
            );
        }
        Some("ally.nat") => {
            assert_eq!(
                unit(&snap_after_surprise, "ally.nat").energy_milli,
                (nat_energy_before + 30_000 + 45_000).min(90_000)
            );
        }
        other => panic!("unexpected 惊喜综艺 target: {other:?}"),
    }

    // Part 3: Next turn, if nobody attacks Mr. Domescreen, it is still in Surprise Channel with AIFlag=1
    // -> casts 频道切换 (switches back to Fright Channel, emits StatusExpired(EnemyEnhanced)), then casts 惊吓播报 next turn.
    let ally_b1 = bronya("ally.bronya", 140_000_000, 30_000, 100, 100);
    let ally_n1 = natasha("ally.nat", 135_000_000, 30_000, 100, 100);
    let plan2 = PreparedBattle::official_encounter(
        &[ally_b1, ally_n1],
        &[vec![OfficialEnemy {
            unit_id: "enemy.tv".into(),
            enemy_id: "3002010".into(),
            level: 80,
        }]],
        11,
        5,
    )
    .expect("plan2");
    let mut b2 = Battle::start(&plan2, LogMode::Detailed);
    // Turn 1: Bronya hits TV once with Basic -> flips Fright -> Surprise.
    act(&mut b2, "ally.bronya", Action::Basic, Some("enemy.tv"));
    // Natasha uses non-attacking Skill on self -> TV acts in Surprise Channel (惊喜综艺).
    act(&mut b2, "ally.nat", Action::Skill, Some("ally.nat"));
    let mut saw_switch_to_fright = false;
    let mut saw_fright_attack_after_switch = false;
    for _ in 0..8 {
        if b2.outcome() != Outcome::Ongoing {
            break;
        }
        let actor = b2.ordinary_actor().unwrap().to_string();
        let before = b2.events().len();
        let cmd = Command {
            decision_index: b2.snapshot().decision_index,
            actor_id: actor,
            action: Action::Skill,
            target_id: Some("ally.nat".into()),
        };
        if b2.apply(&cmd).is_err() {
            break;
        }
        for ev in &b2.events()[before..] {
            if ev.source_id.as_deref() == Some("enemy.tv")
                && ev.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            {
                saw_switch_to_fright = true;
            }
            if saw_switch_to_fright
                && ev.source_id.as_deref() == Some("enemy.tv")
                && matches!(ev.kind, EventKind::Damage { .. })
            {
                saw_fright_attack_after_switch = true;
            }
        }
        if saw_fright_attack_after_switch {
            break;
        }
    }
    assert!(
        saw_switch_to_fright,
        "Mr. Domescreen must cast 频道切换 back to Fright Channel on its 2nd Surprise turn"
    );
    assert!(
        saw_fright_attack_after_switch,
        "After 频道切换, Mr. Domescreen must cast 惊吓播报 again"
    );
}

#[test]
fn domescreen_break_forces_fright_channel_and_blocks_flip_while_broken() {
    let h = herta("ally.herta", 250_000_000, 30_000, 200, 100);
    let s = serval("ally.serval", 240_000_000, 30_000, 200, 100);
    let plan = PreparedBattle::official_encounter(
        &[h, s],
        &[vec![OfficialEnemy {
            unit_id: "enemy.tv".into(),
            enemy_id: "3002010".into(),
            level: 80,
        }]],
        19,
        5,
    )
    .expect("plan");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Hit 1 (Herta Skill, AoE 10 toughness -> 20/30): flips Fright -> Surprise.
    act(&mut battle, "ally.herta", Action::Skill, None);
    // Hit 2 (Serval Skill, 20 toughness -> 0/30 BREAK!): forces Fright Channel!
    let before_break = battle.events().len();
    act(&mut battle, "ally.serval", Action::Skill, Some("enemy.tv"));
    assert_eq!(unit(&battle.snapshot(), "enemy.tv").toughness, 0);
    assert!(battle.events()[before_break..].iter().any(|ev| {
        ev.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            && ev.target_id.as_deref() == Some("enemy.tv")
    }));

    // Hit 3 while broken: Herta Basic must NOT flip back to Surprise Channel!
    let before_broken_hit = battle.events().len();
    act(&mut battle, "ally.herta", Action::Basic, Some("enemy.tv"));
    assert!(!battle.events()[before_broken_hit..].iter().any(|ev| {
        ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && ev.target_id.as_deref() == Some("enemy.tv")
    }));
}

#[test]
#[expect(clippy::too_many_lines)]
fn fortune_seller_attack_and_lucky_draw_deathrattle_tiers() {
    // 1. Verify Fortune Seller active attack 摇奖热身 (300% Physical Single, +15 Energy on hit).
    {
        let slow_ally = asta("ally.asta", 100_000_000, 30_000, 100, 100);
        let plan = PreparedBattle::official_encounter(
            &[slow_ally],
            &[vec![OfficialEnemy {
                unit_id: "enemy.seller".into(),
                enemy_id: "3002020".into(),
                level: 80,
            }]],
            3,
            3,
        )
        .unwrap();
        let battle = Battle::start(&plan, LogMode::Detailed);
        let snap = battle.snapshot();
        assert!(unit(&snap, "ally.asta").hp < 30_000);
        // 50% of 120 = 60_000 + 15_000 from 摇奖热身 spHit=15 = 75_000.
        assert_eq!(unit(&snap, "ally.asta").energy_milli, 75_000);
    }

    // 2. Killed by Basic ATK -> 歪了！ (+2 SP; no extra +20 Energy to teammates).
    {
        let killer = asta("ally.asta", 200_000_000, 10_000, 50_000, 100);
        let ally2 = natasha("ally.nat", 100_000_000, 10_000, 100, 100);
        let plan = PreparedBattle::official_encounter(
            &[killer, ally2],
            &[vec![OfficialEnemy {
                unit_id: "enemy.seller".into(),
                enemy_id: "3002020".into(),
                level: 1,
            }]],
            5,
            1,
        )
        .unwrap();
        let mut battle = Battle::start(&plan, LogMode::Detailed);
        let nat_energy_before = unit(&battle.snapshot(), "ally.nat").energy_milli;
        act(
            &mut battle,
            "ally.asta",
            Action::Basic,
            Some("enemy.seller"),
        );
        assert_eq!(battle.outcome(), Outcome::Victory);
        let snap = battle.snapshot();
        // 1 starting + 1 Basic + 2 歪了！ = 4 SP.
        assert_eq!(snap.skill_points, 4);
        assert_eq!(unit(&snap, "ally.nat").energy_milli, nat_energy_before);
    }

    // 3. Killed by Skill -> 保底！ (+20 Energy to ALL living allies, NO +2 SP).
    {
        let killer = arlan("ally.arlan", 200_000_000, 10_000, 50_000, 100);
        let ally2 = natasha("ally.nat", 100_000_000, 10_000, 100, 100);
        let plan = PreparedBattle::official_encounter(
            &[killer, ally2],
            &[vec![OfficialEnemy {
                unit_id: "enemy.seller".into(),
                enemy_id: "3002020".into(),
                level: 1,
            }]],
            5,
            2,
        )
        .unwrap();
        let mut battle = Battle::start(&plan, LogMode::Detailed);
        let nat_energy_before = unit(&battle.snapshot(), "ally.nat").energy_milli;
        act(
            &mut battle,
            "ally.arlan",
            Action::Skill,
            Some("enemy.seller"),
        );
        assert_eq!(battle.outcome(), Outcome::Victory);
        let snap = battle.snapshot();
        assert_eq!(snap.skill_points, 2, "保底！ must NOT restore SP");
        assert_eq!(
            unit(&snap, "ally.nat").energy_milli,
            nat_energy_before + 20_000,
            "保底！ must grant +20 Energy to all living allies"
        );
    }

    // 4. Killed by Ultimate -> 出货！ (+2 SP AND +20 Energy to ALL living allies).
    {
        let s = serval("ally.serval", 200_000_000, 10_000, 100_000, 100);
        let ally2 = natasha("ally.nat", 100_000_000, 10_000, 100, 100);
        let plan = PreparedBattle::official_encounter(
            &[s, ally2],
            &[
                vec![
                    OfficialEnemy {
                        unit_id: "w1.a".into(),
                        enemy_id: "8001010".into(),
                        level: 1,
                    },
                    OfficialEnemy {
                        unit_id: "w1.b".into(),
                        enemy_id: "8001010".into(),
                        level: 1,
                    },
                ],
                vec![OfficialEnemy {
                    unit_id: "w2.seller".into(),
                    enemy_id: "3002020".into(),
                    level: 1,
                }],
            ],
            5,
            2,
        )
        .unwrap();
        let mut battle = Battle::start(&plan, LogMode::Detailed);
        act(&mut battle, "ally.serval", Action::Skill, Some("w1.a"));
        assert_eq!(battle.snapshot().wave_index, 1);
        assert_eq!(battle.snapshot().skill_points, 1);
        assert_eq!(
            unit(&battle.snapshot(), "ally.serval").energy_milli,
            100_000
        );
        let nat_energy_before = unit(&battle.snapshot(), "ally.nat").energy_milli;

        act(&mut battle, "ally.serval", Action::Ultimate, None);
        assert_eq!(battle.outcome(), Outcome::Victory);
        let snap = battle.snapshot();
        assert_eq!(snap.skill_points, 3, "出货！ must restore +2 SP (1 -> 3)");
        assert_eq!(
            unit(&snap, "ally.nat").energy_milli,
            nat_energy_before + 20_000,
            "出货！ must grant +20 Energy to all living allies"
        );
    }

    // 5. Killed by Follow-Up ATK (Herta Talent spin) -> 保底！ (+20 Energy to all allies, NO +2 SP).
    {
        let poker = natasha("ally.nat", 200_000_000, 10_000, 200, 100);
        let spinner = herta("ally.herta", 100_000_000, 10_000, 50_000, 100);
        let plan = PreparedBattle::official_encounter(
            &[poker, spinner],
            &[vec![OfficialEnemy {
                unit_id: "enemy.seller".into(),
                enemy_id: "3002020".into(),
                level: 1,
            }]],
            5,
            1,
        )
        .unwrap();
        let mut battle = Battle::start(&plan, LogMode::Detailed);
        let nat_energy_before = unit(&battle.snapshot(), "ally.nat").energy_milli;
        act(&mut battle, "ally.nat", Action::Basic, Some("enemy.seller"));
        assert_eq!(battle.outcome(), Outcome::Victory);
        let snap = battle.snapshot();
        assert!(battle.events().iter().any(|ev| {
            ev.source_id.as_deref() == Some("ally.herta")
                && matches!(
                    ev.kind,
                    EventKind::Damage {
                        kind: DamageKind::FollowUp,
                        ..
                    }
                )
        }));
        assert_eq!(snap.skill_points, 2);
        assert_eq!(
            unit(&snap, "ally.nat").energy_milli,
            nat_energy_before + 40_000
        );
    }

    // 6. Killed by DoT tick (Serval Shock at enemy turn start) -> 歪了！ (+2 SP, NO +20 Energy).
    {
        let dotter = serval("ally.serval", 200_000_000, 10_000, 125, 100);
        let ally2 = natasha("ally.nat", 50_000_000, 10_000, 100, 100);
        let plan = PreparedBattle::official_encounter(
            &[dotter, ally2],
            &[vec![OfficialEnemy {
                unit_id: "enemy.seller".into(),
                enemy_id: "3002020".into(),
                level: 1,
            }]],
            5,
            2,
        )
        .unwrap();
        let mut battle = Battle::start(&plan, LogMode::Detailed);
        let nat_energy_before = unit(&battle.snapshot(), "ally.nat").energy_milli;
        act(
            &mut battle,
            "ally.serval",
            Action::Skill,
            Some("enemy.seller"),
        );
        assert_eq!(
            battle.outcome(),
            Outcome::Victory,
            "Shock DoT tick at Seller's turn start must defeat Seller"
        );
        let snap = battle.snapshot();
        assert!(battle.events().iter().any(|ev| {
            ev.target_id.as_deref() == Some("enemy.seller")
                && matches!(
                    ev.kind,
                    EventKind::Damage {
                        kind: DamageKind::DamageOverTime,
                        ..
                    }
                )
        }));
        // SP: 2 start - 1 Serval Skill + 2 歪了！ = 3 SP!
        assert_eq!(snap.skill_points, 3);
        assert_eq!(unit(&snap, "ally.nat").energy_milli, nat_energy_before);
    }
}

#[test]
#[expect(clippy::too_many_lines)]
fn winder_goon_charge_alarm_advances_teammates_and_breaks_cleanly() {
    // Part 1: Pair Winder Goon (Lv80, 105.6 SPD -> Turn 1 at 94.7 AV, Turn 2 at 189.4 AV)
    // with a slower enemy (8001010 Lv1, 83 SPD -> Turn 1 at 120.5 AV, Turn 2 normally at 241.0 AV).
    let slow_ally = asta("ally.asta", 40_000_000, 50_000, 100, 100);
    let plan = PreparedBattle::official_encounter(
        &[slow_ally],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.clock".into(),
                enemy_id: "3002040".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.mate".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
        ]],
        13,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let clock_events: Vec<_> = battle
        .events()
        .iter()
        .filter(|ev| ev.source_id.as_deref() == Some("enemy.clock"))
        .collect();
    assert!(
        clock_events
            .iter()
            .any(|ev| ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)),
        "Winder Goon Turn 1 must cast 预定闹钟 (Charge)"
    );
    assert!(
        clock_events.iter().any(|ev| {
            ev.target_id.as_deref() == Some("enemy.mate")
                && matches!(
                    ev.kind,
                    EventKind::GaugeShifted {
                        after_quanta: 0,
                        ..
                    }
                )
        }),
        "Winder Goon Turn 2 Action 1 起床铃声 must advance teammate to 0 AV"
    );
    assert!(
        !clock_events.iter().any(|ev| {
            ev.target_id.as_deref() == Some("enemy.clock")
                && matches!(
                    ev.kind,
                    EventKind::GaugeShifted {
                        after_quanta: 0,
                        ..
                    }
                )
        }),
        "起床铃声 must NOT advance Winder Goon itself"
    );
    let clock_damage_hits = clock_events
        .iter()
        .filter(|ev| matches!(ev.kind, EventKind::Damage { .. }))
        .count();
    assert_eq!(
        clock_damage_hits, 1,
        "Winder Goon must deal damage exactly once across Turns 1-2 (Turn 2 Action 2 清醒铁拳)"
    );
    let mate_turns: Vec<u64> = battle
        .events()
        .iter()
        .filter(|ev| {
            ev.source_id.as_deref() == Some("enemy.mate") && ev.kind == EventKind::TurnStarted
        })
        .map(|ev| ev.av_micros)
        .collect();
    assert_eq!(mate_turns.len(), 2);
    assert!(
        mate_turns[1] < 215_000_000,
        "Teammate's 2nd turn must be advanced to ~208.33 AV (was {})",
        mate_turns[1]
    );

    // Part 2: Breaking Winder Goon while charging cancels Charge + OneMorePerTurn and resets AIFlag to 1!
    let s = serval("ally.serval", 90_000_000, 30_000, 100, 100);
    let a = arlan("ally.arlan", 89_000_000, 30_000, 100, 100);
    let plan2 = PreparedBattle::official_encounter(
        &[s, a],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.clock".into(),
                enemy_id: "3002040".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.mate".into(),
                enemy_id: "8001010".into(),
                level: 80,
            },
        ]],
        17,
        5,
    )
    .unwrap();
    let mut b2 = Battle::start(&plan2, LogMode::Detailed);
    act(&mut b2, "ally.serval", Action::Skill, Some("enemy.clock"));
    let before_break = b2.events().len();
    act(&mut b2, "ally.arlan", Action::Skill, Some("enemy.clock"));
    assert_eq!(unit(&b2.snapshot(), "enemy.clock").toughness, 0);
    assert!(b2.events()[before_break..].iter().any(|ev| {
        ev.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            && ev.target_id.as_deref() == Some("enemy.clock")
    }));
    let before_recovery = b2.events().len();
    for _ in 0..4 {
        let actor = b2.ordinary_actor().unwrap().to_string();
        act(&mut b2, &actor, Action::Basic, Some("enemy.mate"));
        let clock_acted = b2.events()[before_recovery..].iter().any(|ev| {
            ev.source_id.as_deref() == Some("enemy.clock")
                && ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        });
        if clock_acted {
            break;
        }
    }
    let post_recovery_clock: Vec<_> = b2.events()[before_recovery..]
        .iter()
        .filter(|ev| ev.source_id.as_deref() == Some("enemy.clock"))
        .collect();
    assert!(
        post_recovery_clock
            .iter()
            .any(|ev| ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)),
        "Broken Winder Goon must restart at Skill01 预定闹钟 after recovering"
    );
    assert!(
        !post_recovery_clock.iter().any(|ev| matches!(
            ev.kind,
            EventKind::GaugeShifted {
                after_quanta: 0,
                ..
            }
        )),
        "Broken Winder Goon must NOT cast 起床铃声 after break interrupt"
    );
    assert!(
        !post_recovery_clock
            .iter()
            .any(|ev| matches!(ev.kind, EventKind::Damage { .. })),
        "Broken Winder Goon must NOT take 2 actions (清醒铁拳) after break interrupt"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn insatiable_vanity_possesses_highest_rank_heals_adds_weaknesses_break_vuln_and_self_destructs() {
    // Part 1: Rank priority (Elite > Regular), Physical/Fire weakness implant, 35% post-attack heal.
    let nat = natasha("ally.nat", 150_000_000, 30_000, 2_000, 100);
    let ast = asta("ally.asta", 145_000_000, 30_000, 2_000, 100);
    let plan = PreparedBattle::official_encounter(
        &[nat, ast],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.regular".into(),
                enemy_id: "8001010".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.elite".into(),
                enemy_id: "1013020".into(), // 精英, weaknesses: Ice/Thunder/Imaginary (NO Physical/Fire!)
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.ghost".into(),
                enemy_id: "3012040".into(), // 198 SPD @ Lv80 -> acts first!
                level: 80,
            },
        ]],
        23,
        5,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let snap = battle.snapshot();
    assert_eq!(unit(&snap, "enemy.ghost").hp, 0);
    assert_eq!(
        unit(&snap, "ally.nat").energy_milli,
        45_000,
        "Ghost self-defeat must NOT grant kill energy"
    );
    assert!(battle.events().iter().any(|ev| {
        ev.source_id.as_deref() == Some("enemy.ghost")
            && ev.target_id.as_deref() == Some("enemy.elite")
            && ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    }));

    let elite_toughness_before = unit(&snap, "enemy.elite").toughness;
    let events_before = battle.events().len();
    act(&mut battle, "ally.nat", Action::Basic, Some("enemy.elite"));
    let snap_after_nat = battle.snapshot();
    assert_eq!(
        unit(&snap_after_nat, "enemy.elite").toughness,
        elite_toughness_before - 10,
        "虚骄冠冕 must grant Physical weakness to possessed enemy"
    );
    let direct_hp_loss: u32 = battle.events()[events_before..]
        .iter()
        .filter_map(|ev| match ev.kind {
            EventKind::Damage { hp_loss, .. } if ev.target_id.as_deref() == Some("enemy.elite") => {
                Some(hp_loss)
            }
            _ => None,
        })
        .sum();
    let heal_amount: u32 = battle.events()[events_before..]
        .iter()
        .filter_map(|ev| match ev.kind {
            EventKind::Heal { amount } if ev.target_id.as_deref() == Some("enemy.elite") => {
                Some(amount)
            }
            _ => None,
        })
        .sum();
    assert!(direct_hp_loss > 0);
    assert_eq!(
        heal_amount,
        (u64::from(direct_hp_loss) * 3_500 / 10_000) as u32,
        "Possessed enemy must heal exactly 35% of non-DoT/non-Break damage taken"
    );

    // Part 2: +100% Break DMG vulnerability AND Crown removal on Break (no heal on breaking attack!).
    let run_break_scenario = |with_ghost: bool| -> (u32, u32, bool, u16) {
        let ast_b = asta("ally.asta", 120_000_000, 30_000, 500, 100);
        let nat_b = natasha("ally.nat", 115_000_000, 30_000, 500, 100);
        let mut wave = vec![OfficialEnemy {
            unit_id: "enemy.target".into(),
            enemy_id: "8001020".into(), // 霜晶造物: 10 toughness, weak to Fire/Wind (NOT Physical!)
            level: 80,
        }];
        if with_ghost {
            wave.push(OfficialEnemy {
                unit_id: "enemy.ghost".into(),
                enemy_id: "3012040".into(),
                level: 80,
            });
        }
        let plan_b = PreparedBattle::official_encounter(&[ast_b, nat_b], &[wave], 31, 5).unwrap();
        let mut b = Battle::start(&plan_b, LogMode::Detailed);
        // Asta Basic (10 Fire toughness -> 0/10 BREAK!) immediately breaks Frostspawn on Turn 1!
        let before_break = b.events().len();
        act(&mut b, "ally.asta", Action::Basic, Some("enemy.target"));
        let break_dmg = b.events()[before_break..]
            .iter()
            .filter_map(|ev| match ev.kind {
                EventKind::Damage {
                    kind: DamageKind::WeaknessBreak,
                    amount,
                    ..
                } if ev.target_id.as_deref() == Some("enemy.target") => Some(amount),
                _ => None,
            })
            .sum::<u32>();
        let heal_on_break = b.events()[before_break..]
            .iter()
            .filter_map(|ev| match ev.kind {
                EventKind::Heal { amount } if ev.target_id.as_deref() == Some("enemy.target") => {
                    Some(amount)
                }
                _ => None,
            })
            .sum::<u32>();
        let crown_expired = b.events()[before_break..].iter().any(|ev| {
            ev.target_id.as_deref() == Some("enemy.target")
                && ev.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        });
        let mut toughness_after_post_recovery_physical = 0;
        for _ in 0..8 {
            if b.outcome() != Outcome::Ongoing {
                break;
            }
            let actor = b.ordinary_actor().unwrap().to_string();
            if actor == "ally.nat" && unit(&b.snapshot(), "enemy.target").toughness > 0 {
                let before_t = unit(&b.snapshot(), "enemy.target").toughness;
                act(&mut b, &actor, Action::Basic, Some("enemy.target"));
                let after_t = unit(&b.snapshot(), "enemy.target").toughness;
                toughness_after_post_recovery_physical = before_t - after_t;
                break;
            }
            if actor == "ally.nat" {
                act(&mut b, &actor, Action::Skill, Some("ally.nat"));
            } else {
                act(&mut b, &actor, Action::Basic, Some("enemy.target"));
            }
        }
        (
            break_dmg,
            heal_on_break,
            crown_expired,
            toughness_after_post_recovery_physical,
        )
    };

    let (base_break_dmg, _, _, _) = run_break_scenario(false);
    let (crown_break_dmg, heal_on_break, crown_expired, post_recovery_phys_drop) =
        run_break_scenario(true);
    assert!(base_break_dmg > 0);
    assert!(
        crown_break_dmg.abs_diff(base_break_dmg * 2) <= 1,
        "虚骄冠冕 must increase Break DMG taken by +100% (got {crown_break_dmg} vs 2x {base_break_dmg})"
    );
    assert_eq!(
        heal_on_break, 0,
        "Possessed enemy must NOT heal on the Weakness-Breaking attack"
    );
    assert!(
        crown_expired,
        "虚骄冠冕 must be removed upon Weakness Break"
    );
    assert_eq!(
        post_recovery_phys_drop, 0,
        "After 虚骄冠冕 is removed on Break, extra Physical weakness must be gone"
    );

    // Part 2b: When a target is already Weakness Broken & Frozen before 3012040 acts,
    // 浮名加封 cleanses Frozen and immediately restores full Toughness!
    let fast_herta = herta("ally.herta", 250_000_000, 30_000, 200, 100);
    let plan_cc = PreparedBattle::official_encounter(
        &[fast_herta],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.target".into(),
                enemy_id: "8001010".into(), // 炎华造物: 10 toughness, Ice weakness -> Herta Skill breaks + freezes!
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.ghost".into(),
                enemy_id: "3012040".into(), // 180 SPD -> acts right after Herta (250 SPD)!
                level: 80,
            },
        ]],
        77,
        3,
    )
    .unwrap();
    let mut b_cc = Battle::start(&plan_cc, LogMode::Detailed);
    // Herta (250 SPD) breaks enemy.target (10 -> 0) before Ghost (180 SPD) acts!
    let before_herta = b_cc.events().len();
    act(&mut b_cc, "ally.herta", Action::Skill, None);
    // Ghost acted at 55.5 AV right after Herta's turn (40 AV) and possessed enemy.target:
    // verify enemy.target was broken by Herta and then restored to full 10/10 toughness by Ghost!
    assert!(b_cc.events()[before_herta..].iter().any(|ev| {
        ev.target_id.as_deref() == Some("enemy.target") && ev.kind == EventKind::WeaknessBroken
    }));
    assert_eq!(
        unit(&b_cc.snapshot(), "enemy.target").toughness,
        10,
        "浮名加封 must restore full toughness on a Broken teammate"
    );
    assert_eq!(unit(&b_cc.snapshot(), "enemy.ghost").hp, 0);

    // Part 3: Passive 本真沉沦 self-destructs 3012040 when the last non-3012040 enemy is defeated!
    let fast_killer = asta("ally.asta", 250_000_000, 10_000, 100_000, 100);
    let plan3 = PreparedBattle::official_encounter(
        &[fast_killer],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.spawn".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
            OfficialEnemy {
                unit_id: "enemy.ghost".into(),
                enemy_id: "3012040".into(),
                level: 80,
            },
        ]],
        41,
        3,
    )
    .unwrap();
    let mut b3 = Battle::start(&plan3, LogMode::Detailed);
    act(&mut b3, "ally.asta", Action::Basic, Some("enemy.spawn"));
    assert_eq!(b3.outcome(), Outcome::Victory);
    assert_eq!(unit(&b3.snapshot(), "enemy.ghost").hp, 0);
}

#[test]
#[expect(clippy::too_many_lines)]
fn wooden_lupus_summons_shadow_jackhyena_with_inherited_hp_delay_and_no_resummon() {
    // Part 1: Fast ally damages Wooden Lupus (2022050) before its Turn 1.
    let ally = natasha("ally.nat", 150_000_000, 50_000, 2_000, 100);
    let plan = PreparedBattle::official_encounter(
        &[ally],
        &[vec![OfficialEnemy {
            unit_id: "enemy.lupus".into(),
            enemy_id: "2022050".into(),
            level: 80,
        }]],
        53,
        5,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let lupus_max_hp = unit(&battle.snapshot(), "enemy.lupus").max_hp;
    assert_eq!(unit(&battle.snapshot(), "enemy.lupus").max_toughness, 30);
    act(&mut battle, "ally.nat", Action::Basic, Some("enemy.lupus"));
    // Lupus took Turn 1 (啸聚) at ~75.76 AV! Next decision is Natasha's 2nd turn at 133.33 AV.
    let snap = battle.snapshot();
    let lupus = unit(&snap, "enemy.lupus");
    assert!(lupus.hp < lupus_max_hp);
    let living_summons: Vec<_> = snap
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("enemy.lupus:summon:") && u.hp > 0)
        .collect();
    assert_eq!(
        living_summons.len(),
        1,
        "Wooden Lupus Turn 1 must summon exactly 1 Shadow Jackhyena"
    );
    let clone = living_summons[0];
    assert_eq!(
        clone.hp, lupus.hp,
        "Shadow Jackhyena must inherit Wooden Lupus's current HP"
    );
    assert_eq!(
        clone.max_hp, lupus.max_hp,
        "Shadow Jackhyena must inherit Wooden Lupus's max HP"
    );
    assert_eq!(
        clone.max_toughness, 20,
        "Shadow Jackhyena must have 20 toughness (StanceBase=60)"
    );

    let clone_entry = battle
        .action_order()
        .into_iter()
        .find(|entry| entry.unit_id == clone.unit_id)
        .expect("clone on action bar");
    // Lupus acted at 83.333333 AV (120 SPD); clone spawned with DelayRatio=0.8 -> 66.666667 AV -> acts at 150.0 AV.
    // At Natasha's 2nd turn (133.333333 AV), remaining AV is 16.666667 AV (16_666_667 micros).
    assert_eq!(
        clone_entry.remaining_av_micros, 16_666_667,
        "Shadow Jackhyena with DelayRatio=0.8 must have exact remaining AV of 16.666667"
    );

    // Natasha uses Skill on self so both Clone Turn 1 and Lupus Turn 2 execute, and Shock ticks at Natasha's next turn start.
    let events_before = battle.events().len();
    act(&mut battle, "ally.nat", Action::Skill, Some("ally.nat"));
    let snap2 = battle.snapshot();
    let living_summons_after = snap2
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("enemy.lupus:summon:") && u.hp > 0)
        .count();
    assert_eq!(
        living_summons_after, 1,
        "Shadow Jackhyena must NEVER summon another clone, and Lupus Turn 2 casts 狼餐"
    );
    let clone_damaged = battle.events()[events_before..].iter().any(|ev| {
        ev.source_id.as_deref() == Some(clone.unit_id.as_str())
            && matches!(ev.kind, EventKind::Damage { .. })
    });
    let lupus_damaged = battle.events()[events_before..].iter().any(|ev| {
        ev.source_id.as_deref() == Some("enemy.lupus")
            && matches!(ev.kind, EventKind::Damage { .. })
    });
    let shock_dot_ticked = battle.events()[events_before..].iter().any(|ev| {
        ev.target_id.as_deref() == Some("ally.nat")
            && matches!(
                ev.kind,
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    ..
                }
            )
    });
    assert!(clone_damaged, "Shadow Jackhyena must attack with 狼餐");
    assert!(lupus_damaged, "Wooden Lupus Turn 2 must attack with 狼餐");
    assert!(
        shock_dot_ticked,
        "狼餐 must inflict Shock (100% base chance) that ticks for DoT damage at ally turn start"
    );

    // Part 2: When field is already full (5 living enemies), Wooden Lupus Turn 1 uses 狼餐 instead of 啸聚!
    let slow_ally = natasha("ally.nat", 80_000_000, 50_000, 100, 100);
    let plan_full = PreparedBattle::official_encounter(
        &[slow_ally],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.lupus".into(),
                enemy_id: "2022050".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.m1".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
            OfficialEnemy {
                unit_id: "enemy.m2".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
            OfficialEnemy {
                unit_id: "enemy.m3".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
            OfficialEnemy {
                unit_id: "enemy.m4".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
        ]],
        61,
        3,
    )
    .unwrap();
    let battle_full = Battle::start(&plan_full, LogMode::Detailed);
    assert!(
        battle_full.events().iter().any(|ev| {
            ev.source_id.as_deref() == Some("enemy.lupus")
                && matches!(ev.kind, EventKind::Damage { .. })
        }),
        "Wooden Lupus must fall back to 狼餐 when 5 enemies are already on the field"
    );
}

#[test]
fn batch9_log_off_matches_detailed_deterministically() {
    let plan = PreparedBattle::official_encounter(
        &[
            asta("ally.asta", 130_000_000, 30_000, 1_500, 100),
            natasha("ally.nat", 125_000_000, 30_000, 1_000, 100),
        ],
        &[vec![
            OfficialEnemy {
                unit_id: "e.tv".into(),
                enemy_id: "3002010".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "e.seller".into(),
                enemy_id: "3002020".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "e.clock".into(),
                enemy_id: "3002040".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "e.ghost".into(),
                enemy_id: "3012040".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "e.lupus".into(),
                enemy_id: "2022050".into(),
                level: 80,
            },
        ]],
        99,
        3,
    )
    .unwrap();
    let mut detailed = Battle::start(&plan, LogMode::Detailed);
    let mut silent = Battle::start(&plan, LogMode::Off);
    for _ in 0..6 {
        if detailed.outcome() != Outcome::Ongoing {
            break;
        }
        let cmd = detailed.legal_actions()[0].clone();
        detailed.apply(&cmd).unwrap();
        silent.apply(&cmd).unwrap();
    }
    assert_eq!(detailed.snapshot(), silent.snapshot());
    assert!(silent.events().is_empty());
}
