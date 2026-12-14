//! Official enemy integration tests (batch35: Penacony Apocalyptic Shadow bosses).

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
fn batch35_penacony_as_bosses_are_registered_with_verified_stats() {
    for id in ["3004021", "3024013", "3025013", "8034012"] {
        assert!(supports_official_enemy(id), "{id} should be supported");
    }
    let bana = official_enemy_stats("3004021", 80).expect("3004021 stats");
    assert_eq!(bana.max_toughness, 130);

    let argenti = official_enemy_stats("3024013", 80).expect("3024013 stats");
    assert!(argenti.weaknesses[Element::Physical.index()]);
    assert!(argenti.weaknesses[Element::Fire.index()]);
    assert!(argenti.weaknesses[Element::Ice.index()]);
    assert!(argenti.weaknesses[Element::Imaginary.index()]);
    assert_eq!(argenti.max_toughness, 270);

    let sunday = official_enemy_stats("3025013", 80).expect("3025013 stats");
    assert!(sunday.weaknesses[Element::Fire.index()]);
    assert!(sunday.weaknesses[Element::Thunder.index()]);
    assert!(sunday.weaknesses[Element::Quantum.index()]);
    assert!(sunday.weaknesses[Element::Imaginary.index()]);
    assert_eq!(sunday.max_toughness, 80);

    let aven = official_enemy_stats("8034012", 80).expect("8034012 stats");
    assert!(aven.weaknesses[Element::Physical.index()]);
    assert!(aven.weaknesses[Element::Ice.index()]);
    assert!(aven.weaknesses[Element::Thunder.index()]);
    assert!(aven.weaknesses[Element::Wind.index()]);
    assert_eq!(aven.max_toughness, 190);
}

#[test]
fn as_banacademic_3004021_shared_hp_and_channel_flip_toughness() {
    let plan = PreparedBattle::official_encounter(
        &[
            fighter("hook", Element::Fire, 350_000_000, 40_000, 4_000),
            fighter("pela", Element::Ice, 220_000_000, 40_000, 2_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "bana".into(),
            enemy_id: "3004021".into(),
            level: 80,
        }]],
        35,
        3,
    )
    .expect("3004021 battle should build");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap0 = battle.snapshot();
    let staff: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("bana:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(staff.len(), 4, "3004021 should spawn 4 Banacademic staff");
    let boss_hp0 = find_unit(&snap0, "bana").hp;
    let boss_t0 = find_unit(&snap0, "bana").toughness;
    // Attack the 4th staff (3002042, hit threshold = 3) 3 times to trigger channel flip.
    let target = staff[3].clone();
    for _ in 0..3 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_player(&mut battle, Some(&target), false);
    }
    let snap1 = battle.snapshot();
    assert!(
        find_unit(&snap1, "bana").hp < boss_hp0,
        "shared HP damage should forward from staff to boss"
    );
    assert!(
        find_unit(&snap1, "bana").toughness < boss_t0,
        "channel flip should reduce boss toughness"
    );
}

#[test]
fn as_argenti_3024013_summons_statues_and_runs_multi_turn_combat() {
    let plan = PreparedBattle::official_encounter(
        &[
            fighter("hook", Element::Fire, 120_000_000, 80_000, 4_000),
            fighter("pela", Element::Ice, 110_000_000, 80_000, 2_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "argenti".into(),
            enemy_id: "3024013".into(),
            level: 80,
        }]],
        36,
        3,
    )
    .expect("3024013 battle should build");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    for _ in 0..6 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_player(&mut battle, Some("argenti"), true);
    }
    let snap = battle.snapshot();
    let statues = snap
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("argenti:summon:"))
        .count();
    assert!(statues >= 4, "3024013 should summon stance statues");
}

#[test]
fn as_sunday_3025013_spawns_echoes_and_forwards_shared_hp() {
    let plan = PreparedBattle::official_encounter(
        &[
            fighter("hook", Element::Fire, 350_000_000, 60_000, 5_000),
            fighter("pela", Element::Ice, 200_000_000, 60_000, 2_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "sunday".into(),
            enemy_id: "3025013".into(),
            level: 80,
        }]],
        37,
        3,
    )
    .expect("3025013 battle should build");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap0 = battle.snapshot();
    let echoes: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("sunday:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(
        echoes.len(),
        4,
        "3025013 should spawn 4 echoes at wave start"
    );
    let hp0 = find_unit(&snap0, "sunday").hp;
    step_player(&mut battle, Some(&echoes[0]), true);
    let snap1 = battle.snapshot();
    assert!(
        find_unit(&snap1, "sunday").hp < hp0,
        "damage to echo should forward to Sunday boss HP"
    );
}

#[test]
fn as_aventurine_8034012_dice_defeat_unlocks_toughness_and_reduces_boss() {
    let plan = PreparedBattle::official_encounter(
        &[
            fighter("pela", Element::Ice, 350_000_000, 60_000, 80_000),
            fighter("hook", Element::Fire, 200_000_000, 60_000, 40_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "aven".into(),
            enemy_id: "8034012".into(),
            level: 80,
        }]],
        38,
        3,
    )
    .expect("8034012 battle should build");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap0 = battle.snapshot();
    let dice: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("aven:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(dice.len(), 4, "8034012 should spawn 4 dice at wave start");
    let boss_hp0 = find_unit(&snap0, "aven").hp;
    let boss_t0 = find_unit(&snap0, "aven").toughness;
    // Defeat 3 dice to reach >= 49 party points (3 * 17 = 51) and reduce boss HP/toughness.
    for die in dice.iter().take(3) {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_player(&mut battle, Some(die), true);
    }
    let snap1 = battle.snapshot();
    assert!(
        find_unit(&snap1, "aven").hp < boss_hp0,
        "defeating dice should reduce Aventurine boss HP"
    );
    assert!(
        find_unit(&snap1, "aven").toughness < boss_t0,
        "defeating dice should reduce Aventurine boss toughness"
    );
}
