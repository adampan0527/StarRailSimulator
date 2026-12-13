//! Official enemy integration tests (batch09_a).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, DamageKind, Element, EventKind, LogMode,
    OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind,
    UnitSnapshot, official_enemy_stats, supports_official_enemy,
};

pub(super) fn arlan(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    attack: u32,
    aggro: u16,
) -> OfficialCharacter {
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

pub(super) fn herta(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    attack: u32,
    aggro: u16,
) -> OfficialCharacter {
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

pub(super) fn serval(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    attack: u32,
    aggro: u16,
) -> OfficialCharacter {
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

pub(super) fn asta(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    attack: u32,
    aggro: u16,
) -> OfficialCharacter {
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

pub(super) fn natasha(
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

pub(super) fn bronya(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    attack: u32,
    aggro: u16,
) -> OfficialCharacter {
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

pub(super) fn unit<'a>(snapshot: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|unit| unit.unit_id == id)
        .unwrap_or_else(|| panic!("missing unit {id}"))
}

pub(super) fn act(
    battle: &mut Battle<'_>,
    actor_id: &str,
    action: Action,
    target_id: Option<&str>,
) {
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
fn fortune_seller_attack_and_lucky_draw_deathrattle_tiers() {
    fortune_seller_part1_attack_and_basic();
    fortune_seller_part2_skill_and_ultimate();
    fortune_seller_part3_followup_and_dot();
}

fn fortune_seller_part1_attack_and_basic() {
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
}

fn fortune_seller_part2_skill_and_ultimate() {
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
}

fn fortune_seller_part3_followup_and_dot() {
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
