//! Official enemy integration tests (batch31).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, DamageKind, Element, EventKind, LogMode,
    OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind,
    UnitSnapshot, official_enemy_stats, supports_official_enemy,
};

fn pela(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    attack: u32,
    crit_rate_bp: u32,
) -> OfficialCharacter {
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
            crit_rate_bp,
            crit_damage_bp: 10_000,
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
        .or_else(|| legal.iter().find(|cmd| cmd.action == Action::Basic))
        .unwrap_or(&legal[0])
        .clone();
    battle
        .apply(&chosen)
        .expect("player command should execute cleanly");
}

#[test]
fn batch31_planarcadia_bosses_are_registered_and_have_verified_stats() {
    assert!(supports_official_enemy("5034010"));
    assert!(supports_official_enemy("8015030"));

    let apoli = official_enemy_stats("5034010", 80).expect("5034010 level 80 stats");
    assert!(apoli.weaknesses[Element::Ice.index()]);
    assert!(apoli.weaknesses[Element::Quantum.index()]);
    assert!(apoli.weaknesses[Element::Imaginary.index()]);
    assert!(!apoli.weaknesses[Element::Fire.index()]);
    assert_eq!(apoli.resist_bp[Element::Ice.index()], 0);
    assert_eq!(apoli.resist_bp[Element::Fire.index()], 2_000);
    assert!(apoli.hp > 0 && apoli.max_toughness > 0);

    let guiji = official_enemy_stats("8015030", 80).expect("8015030 level 80 stats");
    assert!(guiji.weaknesses[Element::Fire.index()]);
    assert!(guiji.weaknesses[Element::Wind.index()]);
    assert!(guiji.weaknesses[Element::Imaginary.index()]);
    assert!(!guiji.weaknesses[Element::Ice.index()]);
    assert_eq!(guiji.resist_bp[Element::Fire.index()], 0);
    assert_eq!(guiji.resist_bp[Element::Ice.index()], 2_000);
    assert!(guiji.hp > 0 && guiji.max_toughness > 0);
}

#[test]
fn apoli_5034010_mitosis_summons_sprouts_and_sprout_defeat_damages_boss() {
    let team = vec![
        pela("pela", 120_000_000, 100_000, 12_000, 0),
        hook("hook", 115_000_000, 100_000, 80_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "apoli".into(),
        enemy_id: "5034010".into(),
        level: 80,
    }]];
    let prepared =
        PreparedBattle::official_encounter(&team, &waves, 1, 3).expect("prepare Apoli battle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // Mitosis countdown (破胞分生) must be on the action bar from wave start.
    assert!(
        battle
            .action_order()
            .iter()
            .any(|entry| entry.unit_id == "countdown:apoli_mitosis"),
        "expected countdown:apoli_mitosis in initial action order"
    );

    // Step until mitosis spawns 狂兽的胚芽 (apoli:summon:1).
    let mut spawned = false;
    for _ in 0..20 {
        let snap = battle.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        if snap
            .units
            .iter()
            .any(|u| u.unit_id.starts_with("apoli:summon:") && u.hp > 0)
        {
            spawned = true;
            break;
        }
        step_player_action(&mut battle, Some("apoli"), false);
    }
    assert!(
        spawned,
        "apoli_mitosis countdown should summon 5032010 sprouts"
    );

    // Defeat a living sprout and verify Apoli takes additional HP loss (~2% max HP).
    let sprout_id = battle
        .snapshot()
        .units
        .iter()
        .find(|u| u.unit_id.starts_with("apoli:summon:") && u.hp > 0)
        .expect("living sprout")
        .unit_id
        .clone();
    let apoli_hp_before = find_unit(&battle.snapshot(), "apoli").hp;
    let events_before = battle.events().len();
    for _ in 0..10 {
        let snap = battle.snapshot();
        if find_unit(&snap, &sprout_id).hp == 0 || snap.outcome != Outcome::Ongoing {
            break;
        }
        step_player_action(&mut battle, Some(&sprout_id), true);
    }
    assert_eq!(find_unit(&battle.snapshot(), &sprout_id).hp, 0);
    let apoli_hp_after = find_unit(&battle.snapshot(), "apoli").hp;
    assert!(
        apoli_hp_after < apoli_hp_before,
        "killing a sprout should reduce Apoli's HP (before={apoli_hp_before}, after={apoli_hp_after})"
    );
    let has_additional_damage = battle.events()[events_before..].iter().any(|ev| {
        ev.target_id.as_deref() == Some("apoli")
            && matches!(
                ev.kind,
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    amount,
                    ..
                } if amount > 0
            )
    });
    assert!(
        has_additional_damage,
        "expected Additional damage event on Apoli when sprout is defeated"
    );
}

#[test]
fn apoli_5034010_blood_brain_barrier_locks_toughness_and_breaks_into_phase2_and_victory() {
    let team = vec![
        pela("pela", 160_000_000, 100_000, 30_000, 10_000),
        hook("hook", 155_000_000, 100_000, 30_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "apoli".into(),
        enemy_id: "5034010".into(),
        level: 80,
    }]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 7, 3)
        .expect("prepare Apoli barrier battle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let apoli_max_hp = find_unit(&battle.snapshot(), "apoli").max_hp;
    let mut saw_instability_countdown = false;
    let mut saw_phase2_heal = false;
    let mut saw_barrier_break_damage = false;
    let mut prev_apoli_hp = find_unit(&battle.snapshot(), "apoli").hp;

    for _ in 0..80 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        if battle
            .action_order()
            .iter()
            .any(|entry| entry.unit_id == "countdown:apoli_instability")
        {
            saw_instability_countdown = true;
        }
        let target = if find_unit(&battle.snapshot(), "apoli").hp > 0 {
            Some("apoli")
        } else {
            None
        };
        step_player_action(&mut battle, target, true);
        let cur_hp = find_unit(&battle.snapshot(), "apoli").hp;
        if cur_hp > prev_apoli_hp {
            saw_phase2_heal = true;
        }
        prev_apoli_hp = cur_hp;
    }

    for ev in battle.events() {
        if ev.target_id.as_deref() == Some("apoli")
            && matches!(
                ev.kind,
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    amount,
                    ..
                } if amount >= apoli_max_hp / 4
            )
        {
            saw_barrier_break_damage = true;
        }
    }

    assert!(
        saw_instability_countdown,
        "dropping Apoli <= 70% HP should activate Blood-Brain Barrier and add countdown:apoli_instability"
    );
    assert!(
        saw_barrier_break_damage,
        "breaking Blood-Brain Barrier should deal 30% max HP Additional damage to Apoli"
    );
    assert!(
        saw_phase2_heal,
        "Apoli should transition from Phase 1 to Phase 2 with full HP restoration"
    );
    assert_eq!(
        battle.snapshot().outcome,
        Outcome::Victory,
        "high-ATK party should defeat Apoli across both phases"
    );
}

#[test]
fn guiji_8015030_phase1_punchline_detonation_and_comedian_summons() {
    let team = vec![
        pela("pela", 100_000_000, 100_000, 10_000, 0),
        hook("hook", 95_000_000, 100_000, 90_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "guiji".into(),
        enemy_id: "8015030".into(),
        level: 50,
    }]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 11, 3)
        .expect("prepare Guiji Phase 1 battle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // Guest countdown (粉墨登场) must be on the action bar at start, while Showtime (好戏开场) is Phase 2+.
    let initial_order = battle.action_order();
    assert!(
        initial_order
            .iter()
            .any(|entry| entry.unit_id == "countdown:guiji_guest"),
        "expected countdown:guiji_guest in Phase 1"
    );
    assert!(
        !initial_order
            .iter()
            .any(|entry| entry.unit_id == "countdown:guiji_showtime"),
        "countdown:guiji_showtime must not appear before Phase 2"
    );

    let mut saw_comedian = false;
    let mut saw_prana_siphon = false;
    for _ in 0..24 {
        let snap = battle.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        if snap
            .units
            .iter()
            .any(|u| u.unit_id.starts_with("guiji:summon:") && u.hp > 0)
        {
            saw_comedian = true;
        }
        step_player_action(&mut battle, Some("guiji"), false);
    }

    for ev in battle.events() {
        if matches!(ev.kind, EventKind::StatusApplied(StatusKind::PranaSiphon)) {
            saw_prana_siphon = true;
        }
    }

    assert!(
        saw_comedian,
        "countdown:guiji_guest should summon 8012040 Comedians"
    );
    assert!(
        saw_prana_siphon,
        "Skill04 爆梗狂欢 should inflict PranaSiphon on unshielded allies when detonating 爆梗"
    );

    // Defeat a Comedian and verify 悲剧内核 (Vulnerability) is applied to allies.
    if let Some(comedian_id) = battle
        .snapshot()
        .units
        .iter()
        .find(|u| u.unit_id.starts_with("guiji:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
    {
        let events_before = battle.events().len();
        for _ in 0..25 {
            let snap = battle.snapshot();
            if find_unit(&snap, &comedian_id).hp == 0 || snap.outcome != Outcome::Ongoing {
                break;
            }
            step_player_action(&mut battle, Some(&comedian_id), true);
        }
        assert_eq!(find_unit(&battle.snapshot(), &comedian_id).hp, 0);
        let applied_vuln = battle.events()[events_before..].iter().any(|ev| {
            ev.source_id.as_deref() == Some(comedian_id.as_str())
                && matches!(ev.kind, EventKind::StatusApplied(StatusKind::Vulnerability))
        });
        assert!(
            applied_vuln,
            "defeating a 8012040 Comedian should apply 悲剧内核 (Vulnerability) to allies"
        );
    }
}

#[test]
fn guiji_8015030_three_phases_showtime_countdown_and_full_victory() {
    let team = vec![
        pela("pela", 170_000_000, 100_000, 95_000, 10_000),
        hook("hook", 165_000_000, 100_000, 95_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "guiji".into(),
        enemy_id: "8015030".into(),
        level: 50,
    }]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 23, 3)
        .expect("prepare Guiji 3-phase battle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let mut phase_transitions = 0_u32;
    let mut saw_showtime_countdown = false;
    let mut prev_hp = find_unit(&battle.snapshot(), "guiji").hp;

    for _ in 0..120 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        if battle
            .action_order()
            .iter()
            .any(|entry| entry.unit_id == "countdown:guiji_showtime")
        {
            saw_showtime_countdown = true;
        }
        let target = if find_unit(&battle.snapshot(), "guiji").hp > 0 {
            Some("guiji")
        } else {
            None
        };
        step_player_action(&mut battle, target, true);
        let cur_hp = find_unit(&battle.snapshot(), "guiji").hp;
        if cur_hp > prev_hp {
            phase_transitions += 1;
        }
        prev_hp = cur_hp;
    }

    assert_eq!(
        phase_transitions, 2,
        "8015030 万色返空主，归寂 is a 3-phase boss and must transition twice (P1->P2->P3)"
    );
    assert!(
        saw_showtime_countdown,
        "entering Phase 2 should add countdown:guiji_showtime (好戏开场) to the action bar"
    );
    assert_eq!(
        battle.snapshot().outcome,
        Outcome::Victory,
        "defeating all 3 phases of Guiji and its summons should end in Victory"
    );
}
