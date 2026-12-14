//! Official enemy integration tests (batch36: Amphoreus Apocalyptic Shadow bosses).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Element, LogMode, OfficialCharacter, OfficialEnemy,
    OfficialStats, Outcome, PreparedBattle, Snapshot, UnitSnapshot, official_enemy_stats,
    supports_official_enemy,
};

fn fighter(
    unit_id: &str,
    element: Element,
    speed_micros: u64,
    hp: u32,
    attack: u32,
) -> OfficialCharacter {
    let (form_id, path, energy_capacity, params) = match element {
        Element::Fire => (
            "character.1109",
            CombatPath::Destruction,
            120_u32,
            vec![
                ("skill.110901".into(), vec![1.0]),
                ("skill.110902".into(), vec![2.4, 0.0, 2.0, 0.65]),
                ("skill.110903".into(), vec![4.0]),
                ("skill.110904".into(), vec![1.0, 5.0]),
                ("skill.110909".into(), vec![2.8, 0.0, 2.0, 0.65, 0.8]),
            ],
        ),
        _ => (
            "character.1106",
            CombatPath::Nihility,
            110,
            vec![
                ("skill.110601".into(), vec![1.0]),
                ("skill.110602".into(), vec![2.1, 1.0]),
                ("skill.110603".into(), vec![1.0, 0.4, 2.0, 1.0]),
                ("skill.110604".into(), vec![10.0]),
            ],
        ),
    };
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: form_id.into(),
        combat_type: CombatType { path, element },
        energy_capacity,
        level: 80,
        stats: OfficialStats {
            hp,
            base_hp: hp,
            attack,
            base_attack: attack,
            defense: 1_200,
            base_defense: 1_200,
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
        skill_parameters: params.into_iter().collect(),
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

fn step_player(battle: &mut Battle<'_>, prefer_target: Option<&str>, prefer_skill: bool) {
    let legal = battle.legal_actions();
    let chosen = legal
        .iter()
        .find(|c| {
            prefer_skill
                && matches!(c.action, Action::Skill | Action::EnhancedSkill)
                && prefer_target.is_none_or(|t| c.target_id.as_deref() == Some(t))
        })
        .or_else(|| {
            legal.iter().find(|c| {
                c.action == Action::Basic
                    && prefer_target.is_none_or(|t| c.target_id.as_deref() == Some(t))
            })
        })
        .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
        .unwrap_or(&legal[0])
        .clone();
    battle
        .apply(&chosen)
        .expect("player command should execute");
}

#[test]
fn batch36_amphoreus_as_bosses_are_registered_with_verified_stats() {
    for id in ["4014013", "4014036", "4034013", "4064012"] {
        assert!(supports_official_enemy(id), "{id} should be supported");
    }
    let nikador = official_enemy_stats("4014013", 80).expect("4014013 stats");
    assert_eq!(nikador.max_toughness, 480);

    let pollux = official_enemy_stats("4014036", 80).expect("4014036 stats");
    assert_eq!(pollux.max_toughness, 800);

    let flame = official_enemy_stats("4034013", 80).expect("4034013 stats");
    assert_eq!(flame.max_toughness, 400);

    let judge = official_enemy_stats("4064012", 80).expect("4064012 stats");
    assert_eq!(judge.max_toughness, 120);
}

#[test]
fn as_nikador_4014013_spawns_conquered_and_defeating_reduces_boss() {
    let plan = PreparedBattle::official_encounter(
        &[
            fighter("hook", Element::Fire, 350_000_000, 60_000, 90_000),
            fighter("pela", Element::Ice, 200_000_000, 60_000, 40_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "nikador".into(),
            enemy_id: "4014013".into(),
            level: 80,
        }]],
        41,
        3,
    )
    .expect("4014013 battle should build");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap0 = battle.snapshot();
    let adds: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("nikador:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(adds.len(), 4, "4014013 should spawn 4 Conquered summons");
    let hp0 = find_unit(&snap0, "nikador").hp;
    let t0 = find_unit(&snap0, "nikador").toughness;
    for _ in 0..10 {
        if battle.outcome() != Outcome::Ongoing || find_unit(&battle.snapshot(), &adds[0]).hp == 0 {
            break;
        }
        step_player(&mut battle, Some(&adds[0]), true);
    }
    let snap1 = battle.snapshot();
    assert_eq!(
        find_unit(&snap1, &adds[0]).hp,
        0,
        "Conquered should be defeated"
    );
    assert!(find_unit(&snap1, "nikador").hp < hp0);
    assert!(find_unit(&snap1, "nikador").toughness < t0);
}

#[test]
fn as_pollux_4014036_spawns_shared_hp_arms_and_forwards_damage() {
    let plan = PreparedBattle::official_encounter(
        &[
            fighter("pela", Element::Ice, 350_000_000, 60_000, 20_000),
            fighter("hook", Element::Fire, 200_000_000, 60_000, 10_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "pollux".into(),
            enemy_id: "4014036".into(),
            level: 80,
        }]],
        42,
        3,
    )
    .expect("4014036 battle should build");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap0 = battle.snapshot();
    let arms: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("pollux:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(arms.len(), 2, "4014036 should spawn 2 shared-HP arms");
    let hp0 = find_unit(&snap0, "pollux").hp;
    step_player(&mut battle, Some(&arms[1]), true);
    let snap1 = battle.snapshot();
    assert!(find_unit(&snap1, "pollux").hp < hp0);
}

#[test]
fn as_flame_reaver_4034013_summons_vessels_on_attack() {
    let plan = PreparedBattle::official_encounter(
        &[
            fighter("pela", Element::Ice, 110_000_000, 80_000, 2_000),
            fighter("hook", Element::Fire, 100_000_000, 80_000, 2_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "flame".into(),
            enemy_id: "4034013".into(),
            level: 80,
        }]],
        43,
        3,
    )
    .expect("4034013 battle should build");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    for _ in 0..4 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_player(&mut battle, Some("flame"), true);
    }
    let snap = battle.snapshot();
    let vessels = snap
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("flame:summon:"))
        .count();
    assert!(vessels >= 1, "4034013 should summon vessels during combat");
}

#[test]
fn as_judge_4064012_defeating_pheasant_triggers_backlash_toughness() {
    let plan = PreparedBattle::official_encounter(
        &[
            fighter("hook", Element::Fire, 350_000_000, 60_000, 90_000),
            fighter("pela", Element::Ice, 200_000_000, 60_000, 40_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "judge".into(),
            enemy_id: "4064012".into(),
            level: 80,
        }]],
        44,
        3,
    )
    .expect("4064012 battle should build");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap0 = battle.snapshot();
    let pheasants: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("judge:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(pheasants.len(), 2, "4064012 should spawn 2 pheasants");
    let t0 = find_unit(&snap0, "judge").toughness;
    for _ in 0..10 {
        if battle.outcome() != Outcome::Ongoing
            || find_unit(&battle.snapshot(), &pheasants[0]).hp == 0
        {
            break;
        }
        step_player(&mut battle, Some(&pheasants[0]), true);
    }
    let snap1 = battle.snapshot();
    assert_eq!(
        find_unit(&snap1, &pheasants[0]).hp,
        0,
        "pheasant should be defeated"
    );
    assert!(
        find_unit(&snap1, "judge").toughness < t0,
        "defeating pheasant should trigger Barrier Backlash toughness damage"
    );
}
