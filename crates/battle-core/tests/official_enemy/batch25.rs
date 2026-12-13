//! Official enemy integration tests (batch25).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, DamageKind, Element, EventKind, LogMode,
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

fn natasha(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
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
            ("skill.110501".into(), vec![1.0]),
            ("skill.110502".into(), vec![0.105, 0.072, 2.0, 280.0, 192.0]),
            ("skill.110503".into(), vec![0.138, 368.0]),
            ("skill.110504".into(), vec![0.3, 0.5]),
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
fn batch25_enemies_are_verified_and_stats_match_470() {
    assert!(supports_official_enemy("4014010"));
    assert!(supports_official_enemy("4014030"));

    let nikador = official_enemy_stats("4014010", 80).expect("4014010 stats");
    assert_eq!(nikador.max_toughness, 240);
    assert!(nikador.weaknesses[Element::Ice.index()]);
    assert!(nikador.weaknesses[Element::Thunder.index()]);
    assert!(nikador.weaknesses[Element::Quantum.index()]);
    assert!(!nikador.weaknesses[Element::Fire.index()]);
    assert_eq!(nikador.resist_bp[Element::Imaginary.index()], 2_000);

    let pollux = official_enemy_stats("4014030", 80).expect("4014030 stats");
    assert_eq!(pollux.max_toughness, 180);
    assert!(pollux.weaknesses[Element::Wind.index()]);
    assert!(pollux.weaknesses[Element::Quantum.index()]);
    assert!(pollux.weaknesses[Element::Imaginary.index()]);
    assert!(!pollux.weaknesses[Element::Ice.index()]);
    assert_eq!(pollux.resist_bp[Element::Fire.index()], 2_000);
}

#[test]
fn nikador_war_armor_7_layers_break_post_break_bonus_and_turn_end_restore() {
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a1", 400_000_000, 80_000, 1_000),
            pela("ally.a2", 395_000_000, 80_000, 1_000),
            natasha("ally.a3", 390_000_000, 80_000, 1_000),
            hook("ally.a4", 385_000_000, 80_000, 1_000),
        ],
        &[vec![enemy("enemy.nikador", "4014010", 80)]],
        42,
        3,
    )
    .expect("valid nikador encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Perform 7 attacks before Nikador acts: 7th attack breaks War Armor (7 layers -> 0).
    let mut break_true_damage = 0_u32;
    let mut break_expired_seen = false;
    for hit in 1..=7 {
        let cmd = battle
            .legal_actions()
            .into_iter()
            .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.nikador"))
            .expect("basic attack on nikador");
        let events_before = battle.events().len();
        battle.apply(&cmd).expect("step");
        let new_events = &battle.events()[events_before..];
        let td: u32 = new_events
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::Damage {
                    kind: DamageKind::TrueDamage,
                    amount,
                    ..
                } if e.target_id.as_deref() == Some("enemy.nikador") => Some(amount),
                _ => None,
            })
            .sum();
        if hit < 7 {
            assert_eq!(td, 0, "War Armor should not break on hit {hit}");
        } else {
            break_true_damage = td;
            break_expired_seen = new_events.iter().any(|e| {
                e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                    && e.target_id.as_deref() == Some("enemy.nikador")
            });
        }
    }
    assert!(break_expired_seen, "7th hit must break Nikador War Armor");
    assert!(
        break_true_damage > 10_000,
        "Breaking 7-layer War Armor must deal 15% Max HP true damage (got {break_true_damage})"
    );

    // 8th hit while War Armor is broken must trigger 1% Max HP post-break bonus true damage.
    let cmd8 = battle
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.nikador"))
        .expect("8th hit on nikador");
    let before8 = battle.events().len();
    battle.apply(&cmd8).expect("8th step");
    let post_break_td: u32 = battle.events()[before8..]
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::TrueDamage,
                amount,
                ..
            } if e.target_id.as_deref() == Some("enemy.nikador") => Some(amount),
            _ => None,
        })
        .sum();
    assert!(
        post_break_td > 0 && post_break_td < break_true_damage,
        "Post-break hit should deal 1% Max HP bonus damage (got {post_break_td})"
    );

    // Advance until Nikador completes a turn and restores War Armor.
    let mut restored = false;
    for _ in 0..12 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let before = battle.events().len();
        let cmd = battle
            .legal_actions()
            .into_iter()
            .find(|c| c.action == Action::Basic)
            .expect("basic");
        battle.apply(&cmd).expect("step");
        if battle.events()[before..].iter().any(|e| {
            e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                && e.source_id.as_deref() == Some("enemy.nikador")
                && e.target_id.as_deref() == Some("enemy.nikador")
        }) {
            restored = true;
            break;
        }
    }
    assert!(restored, "Nikador must restore War Armor at end of turn");
}

#[test]
fn nikador_calamity_titan_body_imprisonment_and_glory_break() {
    // 1) Non-break path: slow allies let Nikador act 3 times (Turn 1: Skill01+Skill03,
    // Turn 2: Skill04+Skill05 Calamity -> Titan Body active, Turn 3: Skill02 -> Imprisonment!).
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a1", 50_000_000, 80_000, 1_000),
            pela("ally.a2", 45_000_000, 80_000, 1_000),
        ],
        &[vec![enemy("enemy.nikador", "4014010", 80)]],
        7,
        3,
    )
    .expect("valid encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Nikador acts multiple times before slow allies; verify Skill05 grants Titan Body and next attack inflicts Imprisonment.
    for _ in 0..4 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let cmd = battle
            .legal_actions()
            .into_iter()
            .find(|c| c.action == Action::Basic)
            .expect("basic");
        battle.apply(&cmd).expect("step");
    }
    let imprisoned_seen = battle
        .events()
        .iter()
        .any(|e| e.kind == EventKind::StatusApplied(StatusKind::Imprisoned));
    assert!(
        imprisoned_seen,
        "Unbroken Titan Body must inflict Imprisonment on Nikador's next attack"
    );

    // 2) Glory stacking & Titan Body break path: fast allies act right after Skill05 and shatter 12 layers.
    let plan2 = PreparedBattle::official_encounter(
        &[
            arlan("ally.a1", 260_000_000, 80_000, 1_200),
            pela("ally.a2", 250_000_000, 80_000, 1_200),
            natasha("ally.a3", 240_000_000, 80_000, 1_200),
            hook("ally.a4", 230_000_000, 80_000, 1_200),
        ],
        &[vec![enemy("enemy.nikador", "4014010", 80)]],
        19,
        5,
    )
    .expect("valid encounter");
    let mut battle2 = Battle::start(&plan2, LogMode::Detailed);

    let mut titan_broken_team_energy = false;
    for _ in 0..40 {
        if battle2.outcome() != Outcome::Ongoing {
            break;
        }
        let commands = battle2.legal_actions();
        let cmd = commands
            .iter()
            .find(|c| c.action == Action::Skill && c.target_id.as_deref() == Some("enemy.nikador"))
            .or_else(|| {
                commands.iter().find(|c| {
                    c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.nikador")
                })
            })
            .or_else(|| commands.first())
            .cloned()
            .expect("command");
        let before = battle2.events().len();
        battle2.apply(&cmd).expect("step");
        let slice = &battle2.events()[before..];
        let energy_recipients = slice
            .iter()
            .filter(|e| {
                matches!(e.kind, EventKind::Energy { .. })
                    && e.source_id.as_deref() == Some("enemy.nikador")
            })
            .count();
        if energy_recipients >= 3 {
            titan_broken_team_energy = true;
            break;
        }
    }
    assert!(
        titan_broken_team_energy,
        "Breaking Nikador's Titan Body with Glory stacks must restore Energy to all living allies"
    );
}

#[test]
fn nikador_phase2_transition_and_determinism() {
    let run = || {
        let plan = PreparedBattle::official_encounter(
            &[
                arlan("ally.a1", 190_000_000, 90_000, 45_000),
                pela("ally.a2", 185_000_000, 90_000, 45_000),
                hook("ally.a3", 180_000_000, 90_000, 45_000),
                natasha("ally.a4", 175_000_000, 90_000, 45_000),
            ],
            &[vec![enemy("enemy.nikador", "4014010", 80)]],
            99,
            5,
        )
        .expect("valid encounter");
        let mut battle = Battle::start(&plan, LogMode::Detailed);
        let mut saw_phase2_full_heal = false;
        for _ in 0..30 {
            if battle.outcome() != Outcome::Ongoing {
                break;
            }
            let before = battle.events().len();
            let commands = battle.legal_actions();
            let cmd = commands
                .iter()
                .find(|c| {
                    c.action == Action::Skill && c.target_id.as_deref() == Some("enemy.nikador")
                })
                .or_else(|| {
                    commands.iter().find(|c| {
                        c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.nikador")
                    })
                })
                .cloned()
                .expect("cmd");
            battle.apply(&cmd).expect("step");
            if battle.events()[before..].iter().any(|e| {
                matches!(e.kind, EventKind::Heal { amount } if amount > 100_000)
                    && e.target_id.as_deref() == Some("enemy.nikador")
            }) {
                saw_phase2_full_heal = true;
            }
        }
        (saw_phase2_full_heal, battle.outcome(), battle.snapshot())
    };
    let (p2_a, out_a, snap_a) = run();
    let (p2_b, out_b, snap_b) = run();
    assert!(
        p2_a,
        "Nikador must transition to Phase 2 with full HP restore"
    );
    assert_eq!(out_a, Outcome::Victory);
    assert_eq!(p2_a, p2_b);
    assert_eq!(out_a, out_b);
    assert_eq!(snap_a, snap_b);
}

#[test]
fn pollux_spawns_shared_hp_arms_and_90pct_initial_dr() {
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a1", 200_000_000, 100_000, 10_000),
            pela("ally.a2", 190_000_000, 100_000, 10_000),
        ],
        &[vec![enemy("enemy.pollux", "4014030", 80)]],
        11,
        3,
    )
    .expect("valid pollux encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let snap = battle.snapshot();
    let arms: Vec<&UnitSnapshot> = snap
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("enemy.pollux:summon:") && u.hp > 0)
        .collect();
    assert_eq!(
        arms.len(),
        2,
        "Pollux must spawn 2 living 哀悯长臂 arms at wave start"
    );
    let arm_id = arms[0].unit_id.clone();

    let boss_hp_before = unit(&snap, "enemy.pollux").hp;
    let cmd = battle
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some(arm_id.as_str()))
        .expect("basic on pollux arm");
    battle.apply(&cmd).expect("attack arm");

    let snap_after = battle.snapshot();
    let boss_hp_after = unit(&snap_after, "enemy.pollux").hp;
    assert!(
        boss_hp_after < boss_hp_before,
        "Damage dealt to 哀悯长臂 must redirect to Pollux via shared HP"
    );
    let dmg_under_90_dr = boss_hp_before - boss_hp_after;
    assert!(
        dmg_under_90_dr < 2_500,
        "Pollux's initial 90% DR must heavily reduce incoming damage (got {dmg_under_90_dr})"
    );
}

#[test]
fn pollux_thirst_blood_non_lethal_dot_blood_pool_and_fragrance_exit() {
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a1", 130_000_000, 20_000, 10_000),
            natasha("ally.a2", 125_000_000, 20_000, 10_000),
        ],
        &[vec![enemy("enemy.pollux", "4014030", 80)]],
        23,
        5,
    )
    .expect("valid pollux encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let mut saw_thirst_dot = false;
    let mut saw_fragrance_enter = false;
    let mut saw_slumber = false;
    let mut saw_fragrance_exit = false;
    let mut saw_exit_self_damage = false;

    for _ in 0..40 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let before = battle.events().len();
        let commands = battle.legal_actions();
        // Use Arlan Skill (consumes 15% HP!) to help fill Pollux's BloodPool rapidly, else Basic.
        let cmd = commands
            .iter()
            .find(|c| {
                c.actor_id == "ally.a1"
                    && c.action == Action::Skill
                    && c.target_id.as_deref() == Some("enemy.pollux")
            })
            .or_else(|| {
                commands.iter().find(|c| {
                    c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.pollux")
                })
            })
            .or_else(|| commands.first())
            .cloned()
            .expect("cmd");
        battle.apply(&cmd).expect("step");
        let slice = &battle.events()[before..];
        for ev in slice {
            match ev.kind {
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    ..
                } if ev.source_id.as_deref() == Some("enemy.pollux") => {
                    saw_thirst_dot = true;
                }
                EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                    if ev.source_id.as_deref() == Some("enemy.pollux")
                        && ev.target_id.as_deref() == Some("enemy.pollux") =>
                {
                    saw_fragrance_enter = true;
                }
                EventKind::StatusApplied(StatusKind::Weaken)
                    if ev.source_id.as_deref() == Some("enemy.pollux") =>
                {
                    saw_slumber = true;
                }
                EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                    if ev.target_id.as_deref() == Some("enemy.pollux") =>
                {
                    saw_fragrance_exit = true;
                }
                EventKind::Damage {
                    kind: DamageKind::TrueDamage,
                    amount,
                    ..
                } if ev.target_id.as_deref() == Some("enemy.pollux") && amount > 10_000 => {
                    saw_exit_self_damage = true;
                }
                _ => {}
            }
        }
        if saw_fragrance_exit {
            break;
        }
    }

    assert!(
        saw_thirst_dot,
        "Pollux must inflict 觐见死神 turn-start DoT"
    );
    assert!(
        saw_fragrance_enter,
        "Ally HP loss must fill 濒死梦泡 and trigger 死亡的芬芳"
    );
    assert!(
        saw_slumber,
        "Skill05 于痛苦的芬芳中死去 must inflict 沉沦于长眠"
    );
    assert!(
        saw_fragrance_exit,
        "Attacking Pollux/Arms 5 times during 死亡的芬芳 must deplete 濒死梦泡 and exit"
    );
    assert!(
        saw_exit_self_damage,
        "Exiting 死亡的芬芳 must deal self-damage to Pollux"
    );
}

#[test]
fn pollux_phase2_defeat_cleans_up_arms_and_is_deterministic() {
    let run = || {
        let plan = PreparedBattle::official_encounter(
            &[
                arlan("ally.a1", 360_000_000, 90_000, 48_000),
                pela("ally.a2", 350_000_000, 90_000, 48_000),
                hook("ally.a3", 340_000_000, 90_000, 48_000),
                natasha("ally.a4", 330_000_000, 90_000, 48_000),
            ],
            &[vec![enemy("enemy.pollux", "4014030", 80)]],
            77,
            5,
        )
        .expect("valid pollux encounter");
        let mut battle = Battle::start(&plan, LogMode::Detailed);
        let mut saw_phase2 = false;
        for _ in 0..200 {
            if battle.outcome() != Outcome::Ongoing {
                break;
            }
            let before = battle.events().len();
            let commands = battle.legal_actions();
            let cmd = commands
                .iter()
                .find(|c| c.action == Action::Ultimate)
                .or_else(|| {
                    commands.iter().find(|c| {
                        c.action == Action::Skill && c.target_id.as_deref() == Some("enemy.pollux")
                    })
                })
                .or_else(|| {
                    commands.iter().find(|c| {
                        c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.pollux")
                    })
                })
                .or_else(|| commands.first())
                .cloned()
                .expect("cmd");
            battle.apply(&cmd).expect("step");
            if battle.events()[before..].iter().any(|e| {
                matches!(e.kind, EventKind::Heal { amount } if amount > 100_000)
                    && e.target_id.as_deref() == Some("enemy.pollux")
            }) {
                saw_phase2 = true;
            }
        }
        (saw_phase2, battle.outcome(), battle.snapshot())
    };
    let (p2_a, out_a, snap_a) = run();
    let (p2_b, out_b, snap_b) = run();
    assert!(p2_a, "Pollux must transition to Phase 2 before defeat");
    assert_eq!(out_a, Outcome::Victory);
    assert!(
        snap_a
            .units
            .iter()
            .filter(|u| u.unit_id.starts_with("enemy.pollux:summon:"))
            .all(|u| u.hp == 0),
        "Defeating Pollux must also defeat both 哀悯长臂 arms"
    );
    assert_eq!(p2_a, p2_b);
    assert_eq!(out_a, out_b);
    assert_eq!(snap_a, snap_b);
}
