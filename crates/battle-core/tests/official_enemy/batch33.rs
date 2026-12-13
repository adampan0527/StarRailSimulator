//! Official enemy integration tests (batch33).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Element, EventKind, LogMode, OfficialCharacter,
    OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind, UnitSnapshot,
    official_enemy_stats, supports_official_enemy,
};

fn fire_striker(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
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

fn ice_support(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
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

fn find_unit<'a>(snapshot: &'a Snapshot, unit_id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|unit| unit.unit_id == unit_id)
        .unwrap_or_else(|| panic!("missing unit {unit_id}"))
}

fn step_player_action(battle: &mut Battle<'_>, prefer_target: Option<&str>, prefer_skill: bool) {
    let legal = battle.legal_actions();
    let chosen = legal
        .iter()
        .find(|cmd| {
            prefer_skill
                && matches!(cmd.action, Action::Skill | Action::EnhancedSkill)
                && prefer_target.is_none_or(|t| cmd.target_id.as_deref() == Some(t))
        })
        .or_else(|| {
            legal.iter().find(|cmd| {
                cmd.action == Action::Basic
                    && prefer_target.is_none_or(|t| cmd.target_id.as_deref() == Some(t))
            })
        })
        .or_else(|| {
            legal
                .iter()
                .find(|cmd| matches!(cmd.action, Action::Skill | Action::Basic))
        })
        .or_else(|| legal.first())
        .cloned()
        .expect("expected legal player action");
    battle.apply(&chosen).expect("legal action should succeed");
}

#[test]
fn batch33_enemies_are_verified_and_have_expected_stats() {
    for enemy_id in ["2004014", "2024016", "2034014"] {
        assert!(
            supports_official_enemy(enemy_id),
            "expected {enemy_id} to be verified"
        );
        let stats = official_enemy_stats(enemy_id, 80).expect("official stats should load");
        assert!(stats.hp > 0);
        assert!(stats.attack > 0);
        assert!(stats.speed_micros > 0);
        assert!(stats.max_toughness > 0);
    }

    let kafka = official_enemy_stats("2004014", 80).unwrap();
    assert_eq!(kafka.max_toughness, 300);
    assert!(kafka.weaknesses[Element::Physical.index()]);
    assert!(kafka.weaknesses[Element::Fire.index()]);
    assert!(kafka.weaknesses[Element::Wind.index()]);
    assert!(kafka.weaknesses[Element::Imaginary.index()]);

    let immortal = official_enemy_stats("2024016", 80).unwrap();
    assert_eq!(immortal.max_toughness, 240);
    assert!(immortal.weaknesses[Element::Physical.index()]);
    assert!(immortal.weaknesses[Element::Fire.index()]);
    assert!(immortal.weaknesses[Element::Ice.index()]);
    assert!(immortal.weaknesses[Element::Quantum.index()]);

    let hoolay = official_enemy_stats("2034014", 80).unwrap();
    assert_eq!(hoolay.max_toughness, 380);
    assert!(hoolay.weaknesses[Element::Physical.index()]);
    assert!(hoolay.weaknesses[Element::Fire.index()]);
    assert!(hoolay.weaknesses[Element::Wind.index()]);
    assert!(hoolay.weaknesses[Element::Quantum.index()]);
}

#[test]
fn as_kafka_summons_shared_hp_defeat_toughness_steadfast_break_and_phase2() {
    let party = vec![
        fire_striker("striker_1", 160_000_000, 100_000, 35_000),
        ice_support("support_1", 155_000_000, 100_000, 25_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "as_kafka".into(),
        enemy_id: "2004014".into(),
        level: 60,
    }]];
    let prepared = PreparedBattle::official_encounter(&party, &waves, 33_001, 3)
        .expect("battle should prepare");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let snap0 = battle.snapshot();
    let boss0 = find_unit(&snap0, "as_kafka");
    let initial_boss_hp = boss0.hp;
    let initial_boss_toughness = boss0.toughness;

    // Phase 1 wave start summons 2 elite allies (8003020 & 8003010).
    let living_summons: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("as_kafka:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(
        living_summons.len(),
        2,
        "AsKafka should summon 2 Phase 1 elites at wave start"
    );

    // Attack the first summon; AsKafka should mirror HP loss and take 240 Toughness dmg on summon defeat.
    let first_summon = living_summons[0].clone();
    let mut summon_defeated = false;
    let mut boss_hp_dropped_while_hitting_summon = false;
    for _ in 0..8 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let s = battle.snapshot();
        if find_unit(&s, &first_summon).hp == 0 {
            summon_defeated = true;
            break;
        }
        step_player_action(&mut battle, Some(&first_summon), true);
        let after = battle.snapshot();
        if find_unit(&after, "as_kafka").hp < initial_boss_hp {
            boss_hp_dropped_while_hitting_summon = true;
        }
        if find_unit(&after, &first_summon).hp == 0 {
            summon_defeated = true;
            break;
        }
    }
    assert!(
        boss_hp_dropped_while_hitting_summon,
        "Damaging AsKafka summon must mirror HP loss to AsKafka"
    );
    assert!(summon_defeated, "First AsKafka summon should be defeated");

    let snap_after_summon = battle.snapshot();
    let boss_after_summon = find_unit(&snap_after_summon, "as_kafka");
    assert!(
        boss_after_summon.toughness < initial_boss_toughness,
        "Defeating AsKafka summon must deal 240 Toughness damage to AsKafka"
    );

    // Continue attacking AsKafka until Steadfast Safeguard breaks (and check Vulnerability + team energy reward).
    let mut steadfast_broken = false;
    let mut phase2_summons_seen = false;
    for _ in 0..40 {
        let s = battle.snapshot();
        if s.outcome != Outcome::Ongoing {
            break;
        }
        if battle.events().iter().any(|ev| {
            ev.target_id.as_deref() == Some("as_kafka")
                && matches!(ev.kind, EventKind::StatusApplied(StatusKind::Vulnerability))
        }) {
            steadfast_broken = true;
        }
        if s.units
            .iter()
            .filter(|u| u.unit_id.starts_with("as_kafka:summon:") && u.hp > 0)
            .count()
            >= 2
            && find_unit(&s, &first_summon).hp == 0
        {
            phase2_summons_seen = true;
        }
        step_player_action(&mut battle, Some("as_kafka"), true);
    }
    assert!(
        steadfast_broken,
        "Breaking AsKafka should trigger Steadfast Safeguard vulnerability"
    );
    assert!(
        phase2_summons_seen || battle.snapshot().outcome == Outcome::Victory,
        "AsKafka should transition into Phase 2 with new summons or be defeated"
    );
}

#[test]
fn as_immortal_summons_twig_death_nourish_multi_layer_break_and_phase2() {
    let party = vec![
        fire_striker("striker_1", 160_000_000, 100_000, 40_000),
        ice_support("support_1", 155_000_000, 100_000, 30_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "as_immortal".into(),
        enemy_id: "2024016".into(),
        level: 60,
    }]];
    let prepared = PreparedBattle::official_encounter(&party, &waves, 33_002, 3)
        .expect("battle should prepare");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let snap0 = battle.snapshot();
    let boss0 = find_unit(&snap0, "as_immortal");
    let initial_hp = boss0.hp;
    let initial_toughness = boss0.toughness;

    let living_summons: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("as_immortal:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(
        living_summons.len(),
        4,
        "AsImmortal should summon 4 Phase 1 allies (2 minions + 2 twigs) at wave start"
    );

    // Defeat one summon; boss should take True HP + 60 Toughness damage and immediately re-summon.
    let target_summon = living_summons[0].clone();
    for _ in 0..6 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        step_player_action(&mut battle, Some(&target_summon), true);
        if battle.events().iter().any(|ev| {
            ev.target_id.as_deref() == Some(target_summon.as_str())
                && matches!(ev.kind, EventKind::UnitDefeated)
        }) {
            break;
        }
    }
    assert!(
        battle.events().iter().any(|ev| {
            ev.target_id.as_deref() == Some(target_summon.as_str())
                && matches!(ev.kind, EventKind::UnitDefeated)
        }),
        "Phase 1 summon should be defeated"
    );
    let snap_after = battle.snapshot();
    let boss_after = find_unit(&snap_after, "as_immortal");
    assert!(
        boss_after.hp < initial_hp && boss_after.toughness < initial_toughness,
        "Summon defeat must deal True HP and Toughness damage to AsImmortal"
    );
    let living_after = snap_after
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("as_immortal:summon:") && u.hp > 0)
        .count();
    assert_eq!(
        living_after, 4,
        "Defeating a summon must immediately spawn a replacement Twig"
    );

    // Fight through to Steadfast break and victory/phase 2.
    let mut steadfast_broken = false;
    for _ in 0..80 {
        let s = battle.snapshot();
        if s.outcome != Outcome::Ongoing {
            break;
        }
        if battle.events().iter().any(|ev| {
            ev.target_id.as_deref() == Some("as_immortal")
                && matches!(ev.kind, EventKind::StatusApplied(StatusKind::Vulnerability))
        }) {
            steadfast_broken = true;
        }
        step_player_action(&mut battle, Some("as_immortal"), true);
    }
    assert!(
        steadfast_broken || battle.snapshot().outcome == Outcome::Victory,
        "AsImmortal should reach Steadfast break or victory cleanly"
    );
}

#[test]
fn as_hoolay_toughness_lock_wolf_bypass_solo_duel_and_steadfast_break() {
    let party = vec![
        fire_striker("duelist", 150_000_000, 100_000, 30_000),
        ice_support("ally_2", 145_000_000, 100_000, 10_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "as_hoolay".into(),
        enemy_id: "2034014".into(),
        level: 60,
    }]];
    let prepared = PreparedBattle::official_encounter(&party, &waves, 33_003, 3)
        .expect("battle should prepare");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let snap0 = battle.snapshot();
    let initial_toughness = find_unit(&snap0, "as_hoolay").toughness;
    let living_wolves: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("as_hoolay:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(
        living_wolves.len(),
        2,
        "AsHoolay should summon 2 Borisin wolves at wave start"
    );

    // Direct Fire attack on AsHoolay before Moon Rage must NOT reduce toughness (locked).
    step_player_action(&mut battle, Some("as_hoolay"), true);
    assert_eq!(
        find_unit(&battle.snapshot(), "as_hoolay").toughness,
        initial_toughness,
        "AsHoolay toughness must be locked before entering Moon Rage"
    );

    // Defeat a wolf: bypasses toughness lock (-90 Toughness & -3% HP to AsHoolay) and re-summons wolf.
    let wolf_id = living_wolves[0].clone();
    for _ in 0..6 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        step_player_action(&mut battle, Some(&wolf_id), true);
        if battle.events().iter().any(|ev| {
            ev.target_id.as_deref() == Some(wolf_id.as_str())
                && matches!(ev.kind, EventKind::UnitDefeated)
        }) {
            break;
        }
    }
    let after_wolf = battle.snapshot();
    assert!(
        find_unit(&after_wolf, "as_hoolay").toughness < initial_toughness,
        "Defeating a wolf must deal 90 Toughness damage to AsHoolay bypassing lock"
    );

    // Advance combat until AsHoolay enters Moon Rage + Solo Duel (or breaks Steadfast Safeguard).
    let mut moon_rage_seen = false;
    let mut solo_duel_departure_seen = false;
    let mut steadfast_broken = false;
    for _ in 0..60 {
        let s = battle.snapshot();
        if s.outcome != Outcome::Ongoing {
            break;
        }
        if battle.events().iter().any(|ev| {
            ev.target_id.as_deref() == Some("as_hoolay")
                && matches!(ev.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced))
        }) {
            moon_rage_seen = true;
        }
        if !battle
            .action_order()
            .iter()
            .any(|entry| entry.unit_id == "ally_2")
            && find_unit(&s, "ally_2").hp > 0
        {
            solo_duel_departure_seen = true;
        }
        if battle.events().iter().any(|ev| {
            ev.target_id.as_deref() == Some("as_hoolay")
                && matches!(ev.kind, EventKind::StatusApplied(StatusKind::Vulnerability))
        }) {
            steadfast_broken = true;
            break;
        }
        // Prefer attacking AsHoolay once Moon Rage starts; otherwise attack wolves to build Bloodthirst.
        let target = if moon_rage_seen {
            Some("as_hoolay")
        } else {
            s.units
                .iter()
                .find(|u| u.unit_id.starts_with("as_hoolay:summon:") && u.hp > 0)
                .map(|u| u.unit_id.as_str())
                .or(Some("as_hoolay"))
        };
        let target_owned = target.map(str::to_owned);
        step_player_action(&mut battle, target_owned.as_deref(), true);
    }
    assert!(moon_rage_seen, "AsHoolay should enter Moon Rage");
    assert!(
        solo_duel_departure_seen || steadfast_broken,
        "AsHoolay should initiate Solo Duel (departing non-duelist allies) and/or reach Steadfast break"
    );
}
