//! Official enemy integration tests (batch18).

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
                && target_id.is_none_or(|target| cmd.target_id.as_deref() == Some(target))
        })
        .unwrap_or_else(|| {
            panic!(
                "missing legal command ({actor_id}, {action:?}, {target_id:?}); available: {:?}",
                battle.legal_actions()
            )
        })
}

fn prepare_encounter(
    team: &[OfficialCharacter],
    enemies: Vec<OfficialEnemy>,
    seed: u32,
) -> PreparedBattle {
    PreparedBattle::official_encounter(team, &[enemies], seed, 3)
        .expect("prepare official encounter")
}

fn first_basic_command(battle: &Battle<'_>) -> Command {
    battle
        .legal_actions()
        .into_iter()
        .find(|cmd| cmd.action == Action::Basic)
        .unwrap_or_else(|| battle.legal_actions()[0].clone())
}

#[test]
fn batch18_official_enemy_catalog_registration_and_exact_stats() {
    for id in ["5023010", "5023020", "5033010", "8033020"] {
        assert!(
            supports_official_enemy(id),
            "Batch 18 enemy {id} must be registered"
        );
    }

    // 5023010 乐变化天人: HPBase=558, SpeedBase=144, StanceBase=420 (140 toughness), Fire/Thunder/Imaginary weak
    let xp = official_enemy_stats("5023010", 80).expect("5023010 stats");
    assert_eq!(xp.max_toughness, 140);
    assert!(xp.weaknesses[Element::Fire.index()]);
    assert!(xp.weaknesses[Element::Thunder.index()]);
    assert!(xp.weaknesses[Element::Imaginary.index()]);
    assert!(!xp.weaknesses[Element::Wind.index()]);
    assert_eq!(xp.resist_bp[Element::Fire.index()], 0);
    assert_eq!(xp.resist_bp[Element::Wind.index()], 2_000);
    assert_eq!(xp.speed_micros, 172_800_000); // 144 * 1.20 (Lv80 HardLevelGroup 1 speedRatio=1.2)

    // 5023020 吞神子嗣: HPBase=1488, SpeedBase=120, StanceBase=540 (180 toughness), Fire/Thunder/Imaginary weak
    let eater = official_enemy_stats("5023020", 80).expect("5023020 stats");
    assert_eq!(eater.max_toughness, 180);
    assert!(eater.weaknesses[Element::Fire.index()]);
    assert!(eater.weaknesses[Element::Thunder.index()]);
    assert!(eater.weaknesses[Element::Imaginary.index()]);
    assert_eq!(eater.speed_micros, 144_000_000); // 120 * 1.20

    // 5033010 渊兽原体: HPBase=1674, SpeedBase=135, StanceBase=600 (200 toughness), Fire/Quantum/Imaginary weak
    let snake = official_enemy_stats("5033010", 80).expect("5033010 stats");
    assert_eq!(snake.max_toughness, 200);
    assert!(snake.weaknesses[Element::Fire.index()]);
    assert!(snake.weaknesses[Element::Quantum.index()]);
    assert!(snake.weaknesses[Element::Imaginary.index()]);
    assert_eq!(snake.speed_micros, 162_000_000); // 135 * 1.20

    // 8033020 「灯塔」: HPBase=1302, SpeedBase=144, StanceBase=480 (160 toughness), Fire/Wind/Quantum weak
    let beacon = official_enemy_stats("8033020", 80).expect("8033020 stats");
    assert_eq!(beacon.max_toughness, 160);
    assert!(beacon.weaknesses[Element::Fire.index()]);
    assert!(beacon.weaknesses[Element::Wind.index()]);
    assert!(beacon.weaknesses[Element::Quantum.index()]);
    assert_eq!(beacon.speed_micros, 172_800_000); // 144 * 1.20
}

#[test]
fn xp_elite02_03_ai_cycle_bounce_elation_control_and_spiral_punish() {
    // Slow allies so 5023010 acts multiple turns in a row:
    // Turn 1: Skill01 (1 hit) + Skill02 (4 hits, applies ElationControl/极乐)
    // Turn 2: Skill02 (4 hits) + Skill03 (Charge, ends turn)
    // Turn 3: Skill04 (AoE 500%, drains SP & delays 30% on ElationControl holders)
    let team = vec![
        arlan("ally_a", 60_000_000, 100_000, 100),
        pela("ally_b", 60_000_000, 100_000, 100),
    ];
    let prepared = prepare_encounter(&team, vec![enemy("xp", "5023010", 80)], 42);
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    for _ in 0..8 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let cmd = first_basic_command(&battle);
        battle.apply(&cmd).expect("step");
    }

    let events = battle.events();
    let xp_direct_hits: Vec<_> = events
        .iter()
        .filter(|ev| {
            ev.source_id.as_deref() == Some("xp")
                && matches!(
                    ev.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .collect();
    // Turn 1: 1 (Skill01) + 4 (Skill02) = 5 hits; Turn 2: 4 (Skill02) + 0 (Skill03); Turn 3: 2 (Skill04 AoE on 2 allies)
    assert!(
        xp_direct_hits.len() >= 11,
        "expected >= 11 Wind direct hits across 3 turns of 5023010, got {}",
        xp_direct_hits.len()
    );
    assert!(
        events.iter().any(|ev| {
            ev.source_id.as_deref() == Some("xp")
                && ev.kind == EventKind::StatusApplied(StatusKind::Edict)
        }),
        "5023010 Skill02 must apply ElationControl (Edict)"
    );
    assert!(
        events.iter().any(|ev| {
            ev.source_id.as_deref() == Some("xp")
                && ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "5023010 Skill03 must enter Charge (EnemyEnhanced)"
    );
    assert!(
        events.iter().any(|ev| {
            ev.source_id.as_deref() == Some("xp")
                && ev.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }),
        "5023010 Skill04 must consume Charge"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn xp_elite02_03_deathrattle_lv1_and_lv2_split_and_punchline() {
    // High-ATK Fire + Elation team so we can observe LV1 -> 2x LV2 (+5 Punchline) -> 2x LV3 (+5 Punchline) -> no further split.
    let team = vec![
        hook("hook", 200_000_000, 50_000, 80_000),
        yao_guang("yg", 195_000_000, 50_000, 100),
    ];
    let prepared = prepare_encounter(&team, vec![enemy("xp", "5023010", 80)], 7);
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let ev_before_lv1 = battle.events().len();
    let cmd = choose_action(&battle, "hook", Action::Skill, Some("xp"));
    battle.apply(&cmd).expect("hook kills lv1");

    let snap_after_lv1 = battle.snapshot();
    assert_eq!(unit_by_id(&snap_after_lv1, "xp").hp, 0);
    let lv1_punchline_delta = battle.events()[ev_before_lv1..]
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Punchline { before, after } if e.source_id.as_deref() == Some("xp") => {
                Some(after.saturating_sub(before))
            }
            _ => None,
        });
    assert_eq!(
        lv1_punchline_delta,
        Some(5),
        "LV1 deathrattle must grant +5 Punchline"
    );
    let living_lv2: Vec<_> = snap_after_lv1
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("xp:summon:") && u.hp > 0)
        .collect();
    assert_eq!(
        living_lv2.len(),
        2,
        "LV1 deathrattle must spawn 2x 5023011 (Middle)"
    );
    for clone in &living_lv2 {
        assert_eq!(
            clone.hp,
            (u64::from(clone.max_hp) * 8_500 / 10_000) as u32,
            "5023011 must start at 85% MaxHP"
        );
        assert_eq!(
            clone.toughness, 119,
            "5023011 must start at 85.7% MaxToughness"
        );
    }

    let lv2_id = living_lv2[0].unit_id.clone();
    let mut lv2_punchline_delta = None;
    for _ in 0..10 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        if let Some(cmd) = legal
            .iter()
            .find(|c| {
                c.actor_id == "hook"
                    && c.action == Action::Skill
                    && c.target_id.as_deref() == Some(lv2_id.as_str())
            })
            .cloned()
        {
            let before = battle.events().len();
            battle.apply(&cmd).expect("hook kills lv2");
            lv2_punchline_delta = battle.events()[before..].iter().find_map(|e| match e.kind {
                EventKind::Punchline { before, after }
                    if e.source_id.as_deref() == Some(lv2_id.as_str()) =>
                {
                    Some(after.saturating_sub(before))
                }
                _ => None,
            });
            if unit_by_id(&battle.snapshot(), &lv2_id).hp == 0 {
                break;
            }
            continue;
        }
        let fallback = legal
            .iter()
            .find(|c| c.action == Action::Basic)
            .cloned()
            .unwrap_or_else(|| legal[0].clone());
        battle.apply(&fallback).expect("advance to hook");
    }

    let snap_after_lv2 = battle.snapshot();
    assert_eq!(unit_by_id(&snap_after_lv2, &lv2_id).hp, 0);
    assert_eq!(
        lv2_punchline_delta,
        Some(5),
        "LV2 deathrattle must grant +5 Punchline"
    );
    let living_after_lv2: Vec<_> = snap_after_lv2
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("xp:summon:") && u.hp > 0)
        .collect();
    assert_eq!(
        living_after_lv2.len(),
        3,
        "1 remaining LV2 + 2 newly split LV3 = 3 living clones"
    );
    let lv3 = living_after_lv2
        .iter()
        .find(|u| u.toughness == 79)
        .expect("must have LV3 clone with 57.1% toughness (79)");
    assert_eq!(
        lv3.hp,
        (u64::from(lv3.max_hp) * 6_600 / 10_000) as u32,
        "5023012 must start at 66% MaxHP"
    );
    let lv3_id = lv3.unit_id.clone();

    let living_before_lv3_kill = living_after_lv2.len();
    let mut lv3_punchline_delta = None;
    for _ in 0..10 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        if let Some(cmd) = legal
            .iter()
            .find(|c| {
                c.actor_id == "hook"
                    && c.action == Action::Skill
                    && c.target_id.as_deref() == Some(lv3_id.as_str())
            })
            .cloned()
        {
            let before = battle.events().len();
            battle.apply(&cmd).expect("hook kills lv3");
            lv3_punchline_delta = battle.events()[before..].iter().find_map(|e| match e.kind {
                EventKind::Punchline { before, after }
                    if e.source_id.as_deref() == Some(lv3_id.as_str()) =>
                {
                    Some(after.saturating_sub(before))
                }
                _ => None,
            });
            if unit_by_id(&battle.snapshot(), &lv3_id).hp == 0 {
                break;
            }
            continue;
        }
        let fallback = legal
            .iter()
            .find(|c| c.action == Action::Basic)
            .cloned()
            .unwrap_or_else(|| legal[0].clone());
        battle.apply(&fallback).expect("advance to hook");
    }

    let snap_after_lv3 = battle.snapshot();
    let living_after_lv3 = snap_after_lv3
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("xp:summon:") && u.hp > 0)
        .count();
    assert_eq!(
        living_after_lv3,
        living_before_lv3_kill - 1,
        "LV3 5023012 must NOT split on death"
    );
    assert_eq!(
        lv3_punchline_delta, None,
        "LV3 5023012 must NOT grant Punchline on death"
    );
}

#[test]
fn w5_eater_devour_6hit_rumination_and_break_return_atk() {
    // Hit Eater 6 times with non-weakness Physical/Ice allies faster than Eater so Eater doesn't re-devour before check!
    let team = vec![
        yao_guang("yg", 130_000_000, 10_000, 2_000),
        pela("pela", 125_000_000, 10_000, 1_500),
    ];
    let prepared = prepare_encounter(&team, vec![enemy("eater", "5023020", 80)], 11);
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let snap_after_t1 = battle.snapshot();
    let devoured_id = snap_after_t1
        .units
        .iter()
        .find(|u| (u.unit_id == "yg" || u.unit_id == "pela") && u.max_hp == 5_000)
        .expect("5023020 Skill02 must apply 50% DirtyHP MaxHP lock to one ally")
        .unit_id
        .clone();

    let mut saw_partial_restore = false;
    let mut saw_full_restore_event = false;
    for _ in 0..8 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let before_ev = battle.events().len();
        let cmd = first_basic_command(&battle);
        battle.apply(&cmd).expect("basic on eater");
        let mid_snap = battle.snapshot();
        let max_hp = unit_by_id(&mid_snap, &devoured_id).max_hp;
        if max_hp > 5_000 && max_hp < 10_000 {
            saw_partial_restore = true;
        }
        if battle.events()[before_ev..].iter().any(|ev| {
            ev.source_id.as_deref() == Some("eater")
                && ev.kind == EventKind::StatusExpired(StatusKind::PranaSiphon)
        }) {
            saw_full_restore_event = true;
            break;
        }
    }
    assert!(
        saw_partial_restore,
        "each hit on Eater must partially restore DirtyHP"
    );
    assert!(
        saw_full_restore_event,
        "after 6 hits, Eater devour must expire and restore full MaxHP"
    );

    // 2nd scenario: Weakness Breaking Eater while devouring immediately releases devour & restores MaxHP!
    let break_team = vec![
        hook("h1", 100_000_000, 20_000, 500),
        arlan("h2", 99_000_000, 20_000, 500),
        pela("h3", 98_000_000, 20_000, 500),
    ];
    let prepared_break = prepare_encounter(&break_team, vec![enemy("eater", "5023020", 80)], 19);
    let mut break_battle = Battle::start(&prepared_break, LogMode::Detailed);
    let devoured_id = break_battle
        .snapshot()
        .units
        .iter()
        .find(|u| u.unit_id.starts_with('h') && u.max_hp == 10_000)
        .expect("one Hook must be devoured by Eater")
        .unit_id
        .clone();
    let mut broke = false;
    for _ in 0..30 {
        if break_battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = break_battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Ultimate)
            .or_else(|| legal.iter().find(|c| c.action == Action::Skill))
            .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
            .cloned()
            .unwrap();
        let ev_before = break_battle.events().len();
        break_battle.apply(&cmd).expect("step break");
        if break_battle.events()[ev_before..]
            .iter()
            .any(|ev| ev.kind == EventKind::WeaknessBroken)
        {
            broke = true;
            break;
        }
    }
    assert!(broke, "Fire team must Weakness Break Eater");
    assert_eq!(
        unit_by_id(&break_battle.snapshot(), &devoured_id).max_hp,
        20_000,
        "Weakness Breaking Eater must immediately release devour and restore full MaxHP"
    );
}

#[test]
fn w5_snakeman_venom_ultra_disable_paralyze_and_break_cleanse() {
    // Snakeman (162 SPD) acts first: Turn 1 Action 1 = Skill02 (8-hit Blast Wind + 200% BeastVenom/兽毒 75% Fatigue + Ultra disable),
    // Action 2 = Skill03 (Charge).
    let team = vec![
        hook("h1", 100_000_000, 50_000, 1_000),
        pela("h2", 95_000_000, 50_000, 1_000),
    ];
    let prepared = prepare_encounter(&team, vec![enemy("snake", "5033010", 80)], 3);
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let cmd = choose_action(&battle, "h1", Action::Basic, Some("snake"));
    battle.apply(&cmd).expect("h1 basic under venom");
    let cmd = choose_action(&battle, "h2", Action::Basic, Some("snake"));
    battle.apply(&cmd).expect("h2 basic under venom");

    for _ in 0..4 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let cmd = first_basic_command(&battle);
        battle.apply(&cmd).expect("step snakeman");
    }

    let events = battle.events();
    assert!(
        events.iter().any(|ev| {
            ev.source_id.as_deref() == Some("snake")
                && ev.kind == EventKind::StatusApplied(StatusKind::Weaken)
        }),
        "5033010 Skill02 must apply BeastVenom (Weaken)"
    );
    assert!(
        events.iter().any(|ev| {
            ev.source_id.as_deref() == Some("snake")
                && ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "5033010 Skill03 must apply Charge (EnemyEnhanced)"
    );
    assert!(
        events.iter().any(|ev| {
            ev.source_id.as_deref() == Some("snake")
                && ev.kind == EventKind::StatusApplied(StatusKind::Imprisoned)
        }),
        "5033010 Skill04 must upgrade BeastVenom into BeastParalyze (Imprisoned)"
    );

    // Verify Weakness Breaking 5033010 cleanses BeastVenom from allies.
    let break_team = vec![
        hook("h1", 100_000_000, 50_000, 500),
        arlan("h2", 99_000_000, 50_000, 500),
        pela("h3", 98_000_000, 50_000, 500),
    ];
    let prepared_break = prepare_encounter(&break_team, vec![enemy("snake", "5033010", 80)], 5);
    let mut break_battle = Battle::start(&prepared_break, LogMode::Detailed);
    let mut broke = false;
    for _ in 0..50 {
        if break_battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = break_battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| {
                c.actor_id == "h1" && (c.action == Action::Ultimate || c.action == Action::Skill)
            })
            .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
            .cloned()
            .unwrap();
        let ev_before = break_battle.events().len();
        break_battle.apply(&cmd).expect("step break");
        if break_battle.events()[ev_before..]
            .iter()
            .any(|ev| ev.kind == EventKind::WeaknessBroken)
        {
            broke = true;
            break;
        }
    }
    assert!(broke, "Fire team must Weakness Break 5033010");
    assert!(
        break_battle.events().iter().any(|ev| {
            ev.source_id.as_deref() == Some("snake")
                && ev.kind == EventKind::StatusExpired(StatusKind::Weaken)
        }),
        "Weakness Breaking 5033010 must cleanse BeastVenom from allies"
    );
}

#[test]
fn w4_claymore04_beacon_summon_guardian_honor_charge_and_defeated() {
    // Beacon (172.8 SPD) acts first: Turn 1 Action 1 = Skill02 (summons 4x 8032040 千星戍卫 with delays [0, 0.2, 0.6, 1.0]),
    // Action 2 = Skill03 (Charge: 12 Honor layers, Weakness Lock + 60% DR on all enemies).
    let team = vec![
        hook("h1", 120_000_000, 80_000, 1_000),
        arlan("h2", 118_000_000, 80_000, 1_000),
        pela("h3", 116_000_000, 80_000, 1_000),
        yao_guang("h4", 114_000_000, 80_000, 1_000),
    ];
    let prepared = prepare_encounter(&team, vec![enemy("beacon", "8033020", 80)], 13);
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let snap = battle.snapshot();
    let summons: Vec<_> = snap
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("beacon:summon:") && u.hp > 0)
        .collect();
    assert_eq!(
        summons.len(),
        4,
        "8033020 Skill02 must summon 4x 8032040 千星戍卫 when alone"
    );
    assert_eq!(summons[0].max_toughness, 30);

    // While Beacon is in Charge, its toughness is locked: Fire Basic must NOT reduce toughness!
    let before_tough = unit_by_id(&snap, "beacon").toughness;
    let cmd = choose_action(&battle, "h1", Action::Basic, Some("beacon"));
    battle.apply(&cmd).expect("h1 basic on charged beacon");
    assert_eq!(
        unit_by_id(&battle.snapshot(), "beacon").toughness,
        before_tough,
        "Beacon Charge must lock Weakness (toughness unchanged under Fire hit)"
    );

    for _ in 0..16 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("beacon"))
            .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
            .cloned()
            .unwrap();
        battle.apply(&cmd).expect("attack beacon");
    }

    let events = battle.events();
    assert!(
        events.iter().any(|ev| {
            ev.source_id.as_deref() == Some("beacon")
                && ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "Beacon Skill03 must apply Charge (EnemyEnhanced)"
    );
    assert!(
        events.iter().any(|ev| {
            ev.source_id
                .as_deref()
                .is_some_and(|id| id.starts_with("beacon:summon:"))
                && ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "8032040 千星戍卫 must enter 正义执行 (EnemyEnhanced) after Skill01"
    );
}

#[test]
fn w4_claymore04_beacon_zero_honor_triggers_defeated_vulnerability() {
    // Fast 4-ally team focuses Beacon during Charge (using Basics + Ultimates) to deplete all 12 Honor layers before Skill04!
    let team = vec![
        hook("h1", 500_000_000, 80_000, 200),
        arlan("h2", 498_000_000, 80_000, 200),
        pela("h3", 496_000_000, 80_000, 200),
        yao_guang("h4", 494_000_000, 80_000, 200),
    ];
    let prepared = prepare_encounter(&team, vec![enemy("beacon", "8033020", 80)], 21);
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    for _ in 0..45 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Ultimate && c.target_id.as_deref() == Some("beacon"))
            .or_else(|| {
                legal
                    .iter()
                    .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("beacon"))
            })
            .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
            .cloned()
            .unwrap();
        battle.apply(&cmd).expect("focus beacon");
    }

    assert!(
        battle.events().iter().any(|ev| {
            ev.source_id.as_deref() == Some("beacon")
                && ev.kind == EventKind::StatusApplied(StatusKind::Vulnerability)
        }),
        "Depleting Beacon Honor to 0 must apply Defeated (+100% Vulnerability) to enemies"
    );
}

#[test]
fn batch18_log_mode_off_vs_detailed_determinism() {
    for enemy_id in ["5023010", "5023020", "5033010", "8033020"] {
        let team = vec![
            yao_guang("yg", 130_000_000, 60_000, 2_000),
            hook("hook", 125_000_000, 60_000, 2_500),
            arlan("arlan", 120_000_000, 60_000, 2_200),
        ];
        let prepared = prepare_encounter(&team, vec![enemy("boss", enemy_id, 80)], 99);
        let mut detailed = Battle::start(&prepared, LogMode::Detailed);
        let mut off = Battle::start(&prepared, LogMode::Off);

        for _ in 0..24 {
            if detailed.outcome() != Outcome::Ongoing {
                break;
            }
            let d_actions = detailed.legal_actions();
            let o_actions = off.legal_actions();
            assert_eq!(
                d_actions, o_actions,
                "legal actions mismatch for {enemy_id}"
            );
            let cmd = first_basic_command(&detailed);
            detailed.apply(&cmd).expect("detailed step");
            off.apply(&cmd).expect("off step");
        }

        assert_eq!(
            detailed.outcome(),
            off.outcome(),
            "outcome mismatch for {enemy_id}"
        );
        assert_eq!(
            detailed.snapshot(),
            off.snapshot(),
            "snapshot mismatch for {enemy_id}"
        );
        assert!(!detailed.events().is_empty());
        assert!(off.events().is_empty());
    }
}
