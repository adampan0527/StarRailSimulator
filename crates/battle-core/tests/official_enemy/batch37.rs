//! Official enemy integration tests (batch37: Planarcadia Apocalyptic Shadow bosses).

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
fn batch37_planarcadia_as_bosses_are_registered_with_verified_stats() {
    assert!(supports_official_enemy("5014014"));
    assert!(supports_official_enemy("5014024"));

    let idol = official_enemy_stats("5014014", 80).expect("5014014 stats");
    assert_eq!(idol.max_toughness, 440);
    assert!(idol.weaknesses[Element::Physical.index()]);
    assert!(idol.weaknesses[Element::Fire.index()]);
    assert!(idol.weaknesses[Element::Quantum.index()]);
    assert!(idol.weaknesses[Element::Imaginary.index()]);

    let conductor = official_enemy_stats("5014024", 80).expect("5014024 stats");
    assert_eq!(conductor.max_toughness, 400);
    assert!(conductor.weaknesses[Element::Physical.index()]);
    assert!(conductor.weaknesses[Element::Fire.index()]);
    assert!(conductor.weaknesses[Element::Quantum.index()]);
    assert!(conductor.weaknesses[Element::Imaginary.index()]);
}

#[test]
fn as_sparkle_con_5014014_starts_pk_and_clearing_adds_reduces_boss_toughness() {
    let plan = PreparedBattle::official_encounter(
        &[
            fighter("hook", Element::Fire, 110_000_000, 80_000, 90_000),
            fighter("pela", Element::Ice, 100_000_000, 80_000, 40_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "idol".into(),
            enemy_id: "5014014".into(),
            level: 80,
        }]],
        45,
        3,
    )
    .expect("5014014 battle should build");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Let boss act to trigger Skill03 PK and summon adds.
    let mut pk_adds = Vec::new();
    for _ in 0..8 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        pk_adds = snap
            .units
            .iter()
            .filter(|u| u.unit_id.starts_with("idol:summon:") && u.hp > 0)
            .map(|u| u.unit_id.clone())
            .collect();
        if !pk_adds.is_empty() {
            break;
        }
        step_player(&mut battle, Some("idol"), false);
    }
    assert_eq!(pk_adds.len(), 2, "5014014 should summon 2 PK targets");
    let t0 = find_unit(&battle.snapshot(), "idol").toughness;
    for add in &pk_adds {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_player(&mut battle, Some(add), true);
    }
    let snap1 = battle.snapshot();
    assert!(
        find_unit(&snap1, "idol").toughness < t0,
        "clearing PK adds should unlock and reduce boss toughness"
    );
}

#[test]
fn as_pom_pom_5014024_defeating_dawn_rangers_reduces_boss_hp_and_toughness() {
    let plan = PreparedBattle::official_encounter(
        &[
            fighter("hook", Element::Fire, 350_000_000, 80_000, 90_000),
            fighter("pela", Element::Ice, 200_000_000, 80_000, 40_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "pom".into(),
            enemy_id: "5014024".into(),
            level: 80,
        }]],
        46,
        3,
    )
    .expect("5014024 battle should build");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap0 = battle.snapshot();
    let rangers: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("pom:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(rangers.len(), 2, "5014024 should spawn 2 Dawn Rangers");
    let hp0 = find_unit(&snap0, "pom").hp;
    let t0 = find_unit(&snap0, "pom").toughness;
    for _ in 0..16 {
        if battle.outcome() != Outcome::Ongoing
            || find_unit(&battle.snapshot(), &rangers[0]).hp == 0
        {
            break;
        }
        step_player(&mut battle, Some(&rangers[0]), true);
    }
    let snap1 = battle.snapshot();
    assert_eq!(
        find_unit(&snap1, &rangers[0]).hp,
        0,
        "Dawn Ranger should be defeated"
    );
    assert!(find_unit(&snap1, "pom").hp < hp0);
    assert!(find_unit(&snap1, "pom").toughness < t0);
}
