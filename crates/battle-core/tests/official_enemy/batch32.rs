//! Official enemy integration tests (batch32).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Element, LogMode, OfficialCharacter, OfficialEnemy,
    OfficialStats, Outcome, PreparedBattle, Snapshot, UnitSnapshot, official_enemy_stats,
    supports_official_enemy,
};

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
            crit_rate_bp: 10_000,
            crit_damage_bp: 20_000,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            elation_bp: 0,
            effect_hit_rate_bp: 10_000,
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
            crit_rate_bp: 10_000,
            crit_damage_bp: 20_000,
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

fn find_unit<'a>(snapshot: &'a Snapshot, unit_id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|u| u.unit_id == unit_id)
        .unwrap_or_else(|| panic!("missing unit {unit_id}"))
}

fn step_with_action(battle: &mut Battle<'_>, action: Action, target_id: &str) {
    let options = battle.legal_actions();
    let chosen = options
        .iter()
        .find(|cmd| cmd.action == action && cmd.target_id.as_deref() == Some(target_id))
        .or_else(|| options.iter().find(|cmd| cmd.action == action))
        .or_else(|| {
            options.iter().find(|cmd| {
                cmd.action == Action::Basic && cmd.target_id.as_deref() == Some(target_id)
            })
        })
        .or_else(|| options.iter().find(|cmd| cmd.action == Action::Basic))
        .or_else(|| options.first())
        .cloned()
        .expect("expected legal action");
    battle.apply(&chosen).expect("apply should succeed");
}

#[test]
fn batch32_as_bosses_are_supported_and_stats_match_470() {
    for id in ["8015012", "8025011", "1004014"] {
        assert!(supports_official_enemy(id), "{id} must be supported");
        let stats = official_enemy_stats(id, 80).expect("Lv80 stats must resolve");
        assert!(stats.hp > 0);
        assert!(stats.max_toughness > 0);
    }

    let doomsday = official_enemy_stats("8015012", 80).unwrap();
    assert_eq!(doomsday.max_toughness, 100);
    let starcrusher = official_enemy_stats("8025011", 80).unwrap();
    assert_eq!(starcrusher.max_toughness, 200);
    let cocolia = official_enemy_stats("1004014", 80).unwrap();
    assert_eq!(cocolia.max_toughness, 100);
}

#[test]
fn as_doomsday_8015012_parts_shared_hp_expose_reward_and_phase2_revive() {
    let team = vec![
        hook("hook", 180_000_000, 100_000, 90_000),
        pela("pela", 160_000_000, 100_000, 90_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "boss".into(),
        enemy_id: "8015012".into(),
        level: 80,
    }]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 42, 1)
        .expect("8015012 encounter must build");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // Wave start: all 3 parts are alive and targetable; main body is untargetable.
    let snap0 = battle.snapshot();
    let boss_hp_start = find_unit(&snap0, "boss").hp;
    assert!(find_unit(&snap0, "boss:summon:1").hp > 0);
    assert!(find_unit(&snap0, "boss:summon:2").hp > 0);
    assert!(find_unit(&snap0, "boss:summon:3").hp > 0);
    assert!(
        !battle
            .legal_actions()
            .iter()
            .any(|cmd| cmd.target_id.as_deref() == Some("boss")),
        "body must be untargetable while parts are alive"
    );

    // Attack Right Hand (boss:summon:1): damage mirrors equally to boss HP.
    let p1_hp_before = find_unit(&snap0, "boss:summon:1").hp;
    step_with_action(&mut battle, Action::Basic, "boss:summon:1");
    let snap1 = battle.snapshot();
    let p1_loss = p1_hp_before - find_unit(&snap1, "boss:summon:1").hp;
    assert!(p1_loss > 0, "part must take damage");
    assert_eq!(
        boss_hp_start - find_unit(&snap1, "boss").hp,
        p1_loss,
        "damage to part must mirror to boss body HP"
    );

    // Defeat all 3 parts to expose & break the core, triggering AS Break Reward (full SP + full Energy).
    let mut exposed_observed = false;
    for _ in 0..60 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        let can_hit_boss = battle
            .legal_actions()
            .iter()
            .any(|cmd| cmd.target_id.as_deref() == Some("boss"));
        if can_hit_boss {
            if !exposed_observed {
                exposed_observed = true;
                assert_eq!(
                    find_unit(&snap, "boss").toughness,
                    0,
                    "exposed body must be weakness broken"
                );
                assert_eq!(snap.skill_points, 5, "exposing body must restore SP to cap");
                assert_eq!(
                    find_unit(&snap, "hook").energy_milli,
                    120_000,
                    "exposing body must fill ally energy to max"
                );
            }
            step_with_action(&mut battle, Action::Skill, "boss");
        } else if find_unit(&snap, "boss:summon:1").hp > 0 {
            step_with_action(&mut battle, Action::Basic, "boss:summon:1");
        } else if find_unit(&snap, "boss:summon:2").hp > 0 {
            step_with_action(&mut battle, Action::Basic, "boss:summon:2");
        } else if find_unit(&snap, "boss:summon:3").hp > 0 {
            step_with_action(&mut battle, Action::Basic, "boss:summon:3");
        } else {
            step_with_action(&mut battle, Action::Basic, "boss");
        }
    }
    assert!(
        exposed_observed,
        "body must become exposed once all 3 parts fall"
    );
    assert_eq!(battle.outcome(), Outcome::Victory);
}

#[test]
fn as_starcrusher_8025011_summons_on_hit_breaks_for_reward_and_phase2() {
    // Part 1: verify summon-on-hit and breaking all 3 toughness layers triggers AS Break Reward.
    let break_team = vec![
        pela("pela", 170_000_000, 100_000, 5_000),
        hook("hook", 150_000_000, 100_000, 5_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "boss".into(),
        enemy_id: "8025011".into(),
        level: 80,
    }]];
    let break_prepared = PreparedBattle::official_encounter(&break_team, &waves, 7, 2)
        .expect("8025011 encounter must build");
    let mut break_battle = Battle::start(&break_prepared, LogMode::Detailed);

    let snap0 = break_battle.snapshot();
    assert_eq!(
        snap0
            .units
            .iter()
            .filter(|u| u.unit_id.starts_with("boss:summon:") && u.hp > 0)
            .count(),
        0
    );
    step_with_action(&mut break_battle, Action::Skill, "boss");
    let snap1 = break_battle.snapshot();
    assert!(
        snap1
            .units
            .iter()
            .any(|u| u.unit_id.starts_with("boss:summon:") && u.hp > 0),
        "attacking unbroken 8025011 must summon a Swarm minion"
    );

    let mut saw_break_reward = false;
    for _ in 0..80 {
        if break_battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = break_battle.snapshot();
        if find_unit(&snap, "boss").toughness == 0 && snap.skill_points == 5 {
            saw_break_reward = true;
            break;
        }
        let opts = break_battle.legal_actions();
        let chosen = opts
            .iter()
            .find(|c| c.action == Action::Ultimate)
            .or_else(|| {
                opts.iter()
                    .find(|c| c.action == Action::Skill && c.target_id.as_deref() == Some("boss"))
            })
            .or_else(|| {
                opts.iter()
                    .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("boss"))
            })
            .or_else(|| opts.first())
            .cloned()
            .unwrap();
        break_battle.apply(&chosen).expect("apply must succeed");
    }
    assert!(
        saw_break_reward,
        "breaking all 3 toughness layers of 8025011 must trigger AS Break Reward"
    );

    // Part 2: clear full 2-phase encounter to Victory.
    let clear_team = vec![
        pela("pela", 170_000_000, 100_000, 90_000),
        hook("hook", 150_000_000, 100_000, 90_000),
    ];
    let prepared = PreparedBattle::official_encounter(&clear_team, &waves, 7, 2)
        .expect("8025011 encounter must build");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    for _ in 0..100 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let opts = battle.legal_actions();
        let chosen = opts
            .iter()
            .find(|c| c.action == Action::Ultimate)
            .or_else(|| {
                opts.iter()
                    .find(|c| c.action == Action::Skill && c.target_id.as_deref() == Some("boss"))
            })
            .or_else(|| {
                opts.iter()
                    .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("boss"))
            })
            .or_else(|| opts.first())
            .cloned()
            .unwrap();
        battle.apply(&chosen).expect("apply must succeed");
    }
    assert_eq!(battle.outcome(), Outcome::Victory);
}

#[test]
fn as_cocolia_1004014_gepard_ice_edge_weakness_transfer_and_phase2() {
    let team = vec![
        hook("hook", 140_000_000, 100_000, 90_000),
        pela("pela", 135_000_000, 100_000, 90_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "boss".into(),
        enemy_id: "1004014".into(),
        level: 80,
    }]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 99, 2)
        .expect("1004014 encounter must build");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // Wave start: Gepard (boss:summon:1) spawns immediately; Cocolia's initial delay (0.2) lets her act first
    // and summon Ice Edges (boss:summon:2 and boss:summon:3) with weakness transfer.
    let snap0 = battle.snapshot();
    assert!(
        find_unit(&snap0, "boss:summon:1").hp > 0,
        "Gepard (1004026) must join at battle start"
    );
    assert!(
        find_unit(&snap0, "boss:summon:2").hp > 0 && find_unit(&snap0, "boss:summon:3").hp > 0,
        "Cocolia opening turn must summon both Ice Edges (1002015 & 1002016)"
    );

    // While both Ice Edges are alive, Fire weakness is transferred to boss:summon:3,
    // so Hook attacking Cocolia must NOT reduce her toughness.
    let boss_toughness_before = find_unit(&snap0, "boss").toughness;
    step_with_action(&mut battle, Action::Basic, "boss");
    let snap1 = battle.snapshot();
    assert_eq!(
        find_unit(&snap1, "boss").toughness,
        boss_toughness_before,
        "transferred Fire weakness must prevent toughness reduction while Ice Edge lives"
    );

    // Defeat boss:summon:3 (Ice Edge 2): returns Fire/Quantum weakness AND deals 20 toughness damage to Cocolia!
    let boss_t_before_edge_kill = find_unit(&battle.snapshot(), "boss").toughness;
    for _ in 0..4 {
        if find_unit(&battle.snapshot(), "boss:summon:3").hp == 0 {
            break;
        }
        step_with_action(&mut battle, Action::Basic, "boss:summon:3");
    }
    assert_eq!(find_unit(&battle.snapshot(), "boss:summon:3").hp, 0);
    assert!(
        find_unit(&battle.snapshot(), "boss").toughness < boss_t_before_edge_kill,
        "defeating Ice Edge must deal extra toughness damage to Cocolia"
    );

    // Drive the full 2-phase encounter to Victory.
    for _ in 0..120 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        let is_alive = |id: &str| snap.units.iter().any(|u| u.unit_id == id && u.hp > 0);
        let target = if is_alive("boss:summon:2") {
            "boss:summon:2"
        } else if is_alive("boss:summon:3") {
            "boss:summon:3"
        } else if is_alive("boss") {
            "boss"
        } else {
            "boss:summon:1"
        };
        let opts = battle.legal_actions();
        let chosen = opts
            .iter()
            .find(|c| c.action == Action::Ultimate && c.target_id.as_deref() == Some(target))
            .or_else(|| opts.iter().find(|c| c.action == Action::Ultimate))
            .or_else(|| {
                opts.iter()
                    .find(|c| c.action == Action::Skill && c.target_id.as_deref() == Some(target))
            })
            .or_else(|| {
                opts.iter()
                    .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some(target))
            })
            .or_else(|| opts.first())
            .cloned()
            .unwrap();
        battle.apply(&chosen).expect("apply must succeed");
    }
    assert_eq!(battle.outcome(), Outcome::Victory);
}
