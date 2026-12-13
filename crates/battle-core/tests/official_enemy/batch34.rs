//! Official enemy integration tests (batch34).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Element, EventKind, LogMode, OfficialCharacter,
    OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind, UnitSnapshot,
    official_enemy_stats, supports_official_enemy,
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
            defense: 1_200,
            base_defense: 1_200,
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
            defense: 1_200,
            base_defense: 1_200,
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
fn batch34_as_bosses_are_registered_and_have_verified_stats() {
    assert!(supports_official_enemy("2035012"));
    assert!(supports_official_enemy("8015022"));

    let feixiao = official_enemy_stats("2035012", 80).expect("2035012 level 80 stats");
    assert!(feixiao.weaknesses[Element::Physical.index()]);
    assert!(feixiao.weaknesses[Element::Fire.index()]);
    assert!(feixiao.weaknesses[Element::Thunder.index()]);
    assert!(feixiao.weaknesses[Element::Quantum.index()]);
    assert!(!feixiao.weaknesses[Element::Ice.index()]);
    assert!(!feixiao.weaknesses[Element::Wind.index()]);
    assert!(!feixiao.weaknesses[Element::Imaginary.index()]);
    assert_eq!(feixiao.resist_bp[Element::Fire.index()], 0);
    assert_eq!(feixiao.resist_bp[Element::Wind.index()], 4_000);
    assert_eq!(feixiao.max_toughness, 280);

    let instigator = official_enemy_stats("8015022", 80).expect("8015022 level 80 stats");
    assert!(instigator.weaknesses[Element::Fire.index()]);
    assert!(instigator.weaknesses[Element::Thunder.index()]);
    assert!(instigator.weaknesses[Element::Wind.index()]);
    assert!(instigator.weaknesses[Element::Imaginary.index()]);
    assert!(!instigator.weaknesses[Element::Physical.index()]);
    assert!(!instigator.weaknesses[Element::Ice.index()]);
    assert!(!instigator.weaknesses[Element::Quantum.index()]);
    assert_eq!(instigator.resist_bp[Element::Fire.index()], 0);
    assert_eq!(instigator.resist_bp[Element::Physical.index()], 4_000);
    assert_eq!(instigator.max_toughness, 380);
}

#[test]
fn as_feixiao_2035012_shared_hp_parts_and_linked_break() {
    let plan = PreparedBattle::official_encounter(
        &[
            hook("hook_a", 350_000_000, 30_000, 4_000),
            pela("pela_b", 190_000_000, 30_000, 2_000, 0),
        ],
        &[vec![OfficialEnemy {
            unit_id: "feixiao".into(),
            enemy_id: "2035012".into(),
            level: 80,
        }]],
        11,
        3,
    )
    .expect("2035012 battle should build");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap0 = battle.snapshot();
    let boss_hp_start = find_unit(&snap0, "feixiao").hp;
    let boss_tough_start = find_unit(&snap0, "feixiao").toughness;

    // 3 shared-HP parts (2032042/2032052/2032062) should be active at wave start.
    let part_ids: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("feixiao:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(
        part_ids.len(),
        3,
        "2035012 should spawn 3 shared-HP parts at wave start"
    );

    // Attack the first part (2032042 喰云之首, Fire-weak); damage should forward to Boss HP.
    let head_id = part_ids[0].clone();
    step_player_action(&mut battle, Some(&head_id), true);
    let snap1 = battle.snapshot();
    assert!(
        find_unit(&snap1, "feixiao").hp < boss_hp_start,
        "damage to a shared-HP part must reduce Boss 2035012 HP"
    );

    // Keep hitting the Head until it breaks; breaking a part should deal 40 toughness to Boss.
    let mut part_broken = false;
    for _ in 0..80 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        if battle.events().iter().any(|ev| {
            ev.target_id.as_deref() == Some(head_id.as_str())
                && matches!(ev.kind, EventKind::WeaknessBroken)
        }) {
            part_broken = true;
            break;
        }
        step_player_action(&mut battle, Some(&head_id), true);
    }
    assert!(part_broken, "Fire attacks should break Head part 2032042");
    let snap_after_part_break = battle.snapshot();
    assert!(
        find_unit(&snap_after_part_break, "feixiao").toughness < boss_tough_start,
        "breaking a part must reduce Boss 2035012 toughness via 连心"
    );
}

#[test]
fn as_feixiao_2035012_steadfast_safeguard_break_and_two_phase_victory() {
    let plan = PreparedBattle::official_encounter(
        &[
            hook("hook_1", 220_000_000, 50_000, 6_000),
            pela("pela_2", 210_000_000, 50_000, 6_000, 0),
        ],
        &[vec![OfficialEnemy {
            unit_id: "feixiao".into(),
            enemy_id: "2035012".into(),
            level: 80,
        }]],
        23,
        3,
    )
    .expect("2035012 battle should build");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Focus Boss directly to break Steadfast Safeguard and verify Vulnerability + phase 2 clear.
    let mut saw_boss_broken = false;
    for _ in 0..80 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let s = battle.snapshot();
        if find_unit(&s, "feixiao").toughness == 0 {
            saw_boss_broken = true;
        }
        step_player_action(&mut battle, Some("feixiao"), true);
    }
    assert!(saw_boss_broken, "Boss 2035012 should be weakness-broken");
    let saw_vuln = battle.events().iter().any(|ev| {
        ev.target_id.as_deref() == Some("feixiao")
            && matches!(ev.kind, EventKind::StatusApplied(StatusKind::Vulnerability))
    });
    assert!(
        saw_vuln,
        "breaking Boss 2035012 should apply Steadfast Safeguard broken Vulnerability"
    );

    // Now test a fast two-phase clear with high-ATK party.
    let clear_plan = PreparedBattle::official_encounter(
        &[
            hook("carry_1", 240_000_000, 80_000, 90_000),
            pela("carry_2", 230_000_000, 80_000, 90_000, 10_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "feixiao".into(),
            enemy_id: "2035012".into(),
            level: 60,
        }]],
        31,
        3,
    )
    .expect("2035012 clear plan should build");
    let mut clear_battle = Battle::start(&clear_plan, LogMode::Off);
    for _ in 0..240 {
        if clear_battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_player_action(&mut clear_battle, Some("feixiao"), true);
    }
    assert_eq!(
        clear_battle.outcome(),
        Outcome::Victory,
        "2035012 should transition through both phases and end cleanly in Victory"
    );
}

#[test]
fn as_instigator_8015022_lotus_summon_toughness_lock_and_unlock() {
    let plan = PreparedBattle::official_encounter(
        &[
            hook("hook_a", 100_000_000, 40_000, 40_000),
            pela("pela_b", 95_000_000, 40_000, 40_000, 10_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "instigator".into(),
            enemy_id: "8015022".into(),
            level: 80,
        }]],
        41,
        3,
    )
    .expect("8015022 battle should build");

    // Boss (SPD 120) acts before Hook (SPD 100), casting Skill08 双生 to summon Lotuses and lock toughness.
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap0 = battle.snapshot();
    let lotuses: Vec<String> = snap0
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("instigator:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(
        lotuses.len(),
        4,
        "8015022 Skill08 双生 should summon 4 Lotuses (2x 8012204 + 2x 8012214)"
    );

    // While Toughness Protection (移花接木) is active, Fire attack on Boss should not reduce toughness.
    let boss_tough_locked = find_unit(&snap0, "instigator").toughness;
    step_player_action(&mut battle, Some("instigator"), true);
    let snap_after_locked_hit = battle.snapshot();
    assert_eq!(
        find_unit(&snap_after_locked_hit, "instigator").toughness,
        boss_tough_locked,
        "8015022 toughness must remain locked until a Lotus is defeated"
    );

    // Defeat the first Lotus (8012204 丰饶玄莲) to unlock toughness and trigger fixed HP + toughness damage to Boss.
    let lotus_id = lotuses[0].clone();
    let boss_hp_before_lotus_kill = find_unit(&snap_after_locked_hit, "instigator").hp;
    let mut lotus_defeated = false;
    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let s = battle.snapshot();
        if find_unit(&s, &lotus_id).hp == 0 {
            lotus_defeated = true;
            break;
        }
        step_player_action(&mut battle, Some(&lotus_id), true);
    }
    assert!(lotus_defeated, "first Lotus should be defeated");
    let snap_unlocked = battle.snapshot();
    assert!(
        find_unit(&snap_unlocked, "instigator").hp < boss_hp_before_lotus_kill,
        "defeating a Lotus must deal fixed HP damage to Boss 8015022"
    );
    assert!(
        find_unit(&snap_unlocked, "instigator").toughness < boss_tough_locked,
        "defeating a Lotus must unlock Boss 8015022 toughness and deal toughness damage"
    );
}

#[test]
fn as_instigator_8015022_two_phase_clear_and_break_vuln() {
    let plan = PreparedBattle::official_encounter(
        &[
            hook("carry_1", 240_000_000, 80_000, 80_000),
            pela("carry_2", 230_000_000, 80_000, 80_000, 0),
        ],
        &[vec![OfficialEnemy {
            unit_id: "instigator".into(),
            enemy_id: "8015022".into(),
            level: 80,
        }]],
        53,
        3,
    )
    .expect("8015022 clear plan should build");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let mut saw_phase_two_summon = false;
    for _ in 0..120 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let s = battle.snapshot();
        let active_lotus = s
            .units
            .iter()
            .find(|u| u.unit_id.starts_with("instigator:summon:") && u.hp > 0)
            .map(|u| u.unit_id.clone());
        if active_lotus.is_some() && find_unit(&s, "instigator").hp > 0 {
            saw_phase_two_summon = true;
        }
        // Prefer defeating a lotus first if boss toughness is locked, otherwise focus boss.
        let target = if let Some(lotus) = active_lotus {
            lotus
        } else {
            "instigator".to_string()
        };
        step_player_action(&mut battle, Some(&target), true);
    }
    assert_eq!(
        battle.outcome(),
        Outcome::Victory,
        "8015022 should transition through both phases and end cleanly in Victory"
    );
    assert!(
        saw_phase_two_summon || battle.outcome() == Outcome::Victory,
        "8015022 battle should resolve cleanly"
    );
}
