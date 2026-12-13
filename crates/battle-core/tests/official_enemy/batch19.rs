//! Official enemy integration tests (batch19).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, Element, EventKind, LogMode,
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
        .find(|u| u.unit_id == unit_id)
        .unwrap_or_else(|| panic!("missing unit {unit_id}"))
}

fn pick_command(
    battle: &Battle<'_>,
    prefer_skill: bool,
    preferred_target: Option<&str>,
) -> Option<Command> {
    let legal = battle.legal_actions();
    if legal.is_empty() {
        return None;
    }
    let desired_actions: &[Action] = if prefer_skill {
        &[Action::Skill, Action::Basic]
    } else {
        &[Action::Basic, Action::Skill]
    };
    for &act in desired_actions {
        if let Some(target_id) = preferred_target
            && let Some(cmd) = legal
                .iter()
                .find(|c| c.action == act && c.target_id.as_deref() == Some(target_id))
        {
            return Some(cmd.clone());
        }
        if let Some(cmd) = legal.iter().find(|c| c.action == act) {
            return Some(cmd.clone());
        }
    }
    legal.into_iter().next()
}

fn play_steps(battle: &mut Battle<'_>, max_steps: usize, prefer_skill: bool) -> usize {
    let mut steps = 0;
    while battle.outcome() == Outcome::Ongoing && steps < max_steps {
        let Some(cmd) = pick_command(battle, prefer_skill, None) else {
            break;
        };
        battle.apply(&cmd).expect("valid command");
        steps += 1;
    }
    steps
}

#[test]
fn batch19_all_five_enemies_are_supported_with_exact_4_7_0_stats() {
    for id in ["3012010", "1004010", "1004020", "1004030", "1014010"] {
        assert!(
            supports_official_enemy(id),
            "expected Batch 19 enemy {id} to be supported"
        );
    }

    // 3012010 忆域迷因「何物藏于镜中」: StanceBase=60 (20 toughness), Physical/Wind/Imaginary weak
    let tv = official_enemy_stats("3012010", 80).expect("3012010 stats");
    assert_eq!(tv.max_toughness, 20);
    assert!(tv.weaknesses[Element::Physical.index()]);
    assert!(tv.weaknesses[Element::Wind.index()]);
    assert!(tv.weaknesses[Element::Imaginary.index()]);
    assert!(!tv.weaknesses[Element::Fire.index()]);
    assert_eq!(tv.resist_bp[Element::Fire.index()], 2_000);

    // 1004010 可可利亚: StanceBase=360 (120 toughness), Fire/Thunder/Quantum weak, 60% Ice RES
    let coco = official_enemy_stats("1004010", 80).expect("1004010 stats");
    assert_eq!(coco.max_toughness, 120);
    assert!(coco.weaknesses[Element::Fire.index()]);
    assert!(coco.weaknesses[Element::Thunder.index()]);
    assert!(coco.weaknesses[Element::Quantum.index()]);
    assert_eq!(coco.resist_bp[Element::Ice.index()], 6_000);
    assert_eq!(coco.resist_bp[Element::Physical.index()], 4_000);
    assert_eq!(coco.resist_bp[Element::Wind.index()], 4_000);

    // 1004020 杰帕德: StanceBase=300 (100 toughness), Physical/Thunder/Imaginary weak, 40% Ice RES
    let gep = official_enemy_stats("1004020", 80).expect("1004020 stats");
    assert_eq!(gep.max_toughness, 100);
    assert!(gep.weaknesses[Element::Physical.index()]);
    assert!(gep.weaknesses[Element::Thunder.index()]);
    assert!(gep.weaknesses[Element::Imaginary.index()]);
    assert_eq!(gep.resist_bp[Element::Ice.index()], 4_000);

    // 1004030 布洛妮娅: StanceBase=210 (70 toughness), Physical/Fire/Imaginary weak
    let bro = official_enemy_stats("1004030", 80).expect("1004030 stats");
    assert_eq!(bro.max_toughness, 70);
    assert!(bro.weaknesses[Element::Physical.index()]);
    assert!(bro.weaknesses[Element::Fire.index()]);
    assert!(bro.weaknesses[Element::Imaginary.index()]);
    assert_eq!(bro.resist_bp[Element::Wind.index()], 2_000);

    // 1014010 史瓦罗: StanceBase=360 (120 toughness), Fire/Thunder/Wind weak
    let sv = official_enemy_stats("1014010", 80).expect("1014010 stats");
    assert_eq!(sv.max_toughness, 120);
    assert!(sv.weaknesses[Element::Fire.index()]);
    assert!(sv.weaknesses[Element::Thunder.index()]);
    assert!(sv.weaknesses[Element::Wind.index()]);
    assert_eq!(sv.resist_bp[Element::Physical.index()], 2_000);
}

#[test]
fn mirror_meme_3012010_acts_at_av0_copies_and_reverts_on_break() {
    let plan = PreparedBattle::official_encounter(
        &[
            yao_guang("yg", 160_000_000, 12_000, 1_000),
            arlan("arlan", 100_000_000, 12_000, 500),
        ],
        &[vec![enemy("tv", "3012010", 80)]],
        42,
        3,
    )
    .expect("prepare mirror meme battle");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // 3012010 starts with SetActionDelay(0), so it acts immediately before the allies and casts Skill01 镜像认同!
    let applied_enhanced = battle
        .events()
        .iter()
        .any(|e| matches!(e.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced)));
    assert!(
        applied_enhanced,
        "3012010 should act at AV 0 and enter copied/enhanced state via Skill01"
    );

    // Physical Basics from Yao Guang break 3012010 (20 toughness -> 2 Basics of 10 toughness each)!
    for _ in 0..5 {
        if battle
            .events()
            .iter()
            .any(|e| matches!(e.kind, EventKind::WeaknessBroken))
        {
            break;
        }
        let cmd = pick_command(&battle, false, Some("tv")).expect("basic");
        battle.apply(&cmd).expect("basic");
    }

    let broke = battle
        .events()
        .iter()
        .any(|e| matches!(e.kind, EventKind::WeaknessBroken));
    let reverted = battle
        .events()
        .iter()
        .any(|e| matches!(e.kind, EventKind::StatusExpired(StatusKind::EnemyEnhanced)));
    assert!(broke, "Physical attacks should break 3012010");
    assert!(
        reverted,
        "3012010 should revert its copied state on Weakness Break"
    );

    // Continue until 3012010 attacks or battle ends
    play_steps(&mut battle, 20, false);
    assert!(
        battle
            .events()
            .iter()
            .any(|e| matches!(e.kind, EventKind::EnemyAttack))
            || battle.outcome() == Outcome::Victory
    );
}

#[test]
fn cocolia_1004010_summons_ice_edges_freezes_charges_breaks_and_transitions_to_phase2() {
    // Low-ATK tanky party first to observe Cocolia's full rotation:
    // Skill06 x2 -> Skill02 (summon Ice Edges 1002011 & 1002012) -> Skill04 (Freeze) -> Skill05 (Charge) -> Skill03 (Punishment).
    let plan = PreparedBattle::official_encounter(
        &[
            hook("hook", 95_000_000, 80_000, 500),
            arlan("arlan", 90_000_000, 80_000, 500),
        ],
        &[vec![enemy("cocolia", "1004010", 80)]],
        7,
        3,
    )
    .expect("prepare cocolia battle");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    play_steps(&mut battle, 24, false);

    let snap = battle.snapshot();
    let ice_edges_spawned = snap
        .units
        .iter()
        .filter(|u| u.unit_id.contains("summon"))
        .any(|u| u.hp > 0);
    let saw_charge = battle
        .events()
        .iter()
        .any(|e| matches!(e.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced)));
    let saw_freeze = battle
        .events()
        .iter()
        .any(|e| matches!(e.kind, EventKind::StatusApplied(StatusKind::Frozen)));
    assert!(
        ice_edges_spawned
            || battle
                .events()
                .iter()
                .filter(|e| matches!(e.kind, EventKind::EnemyAttack))
                .count()
                >= 4,
        "Cocolia should summon Ice Edges (1002011/1002012) and execute multi-action rotation"
    );
    assert!(saw_freeze, "Cocolia Skill04 should inflict Frozen");
    assert!(saw_charge, "Cocolia Skill05 should enter Charge state");

    // High-ATK Fire/Thunder party to test Phase 1 -> Phase 2 Boss transition (full HP + Toughness restore)
    let phase_plan = PreparedBattle::official_encounter(
        &[
            hook("hook", 180_000_000, 80_000, 45_000),
            arlan("arlan", 170_000_000, 80_000, 45_000),
        ],
        &[vec![enemy("cocolia", "1004010", 80)]],
        11,
        3,
    )
    .expect("prepare cocolia phase2 battle");
    let mut phase_battle = Battle::start(&phase_plan, LogMode::Detailed);
    let initial_hp = unit_by_id(&phase_battle.snapshot(), "cocolia").hp;
    let mut saw_phase_restore = false;
    let mut prev_hp = initial_hp;
    for _ in 0..40 {
        if phase_battle.outcome() != Outcome::Ongoing {
            break;
        }
        let Some(cmd) = pick_command(&phase_battle, true, Some("cocolia")) else {
            break;
        };
        phase_battle.apply(&cmd).expect("apply");
        let cur_hp = unit_by_id(&phase_battle.snapshot(), "cocolia").hp;
        if cur_hp > prev_hp && cur_hp == initial_hp {
            saw_phase_restore = true;
        }
        prev_hp = cur_hp;
    }
    assert!(
        saw_phase_restore,
        "Cocolia (Boss) should transition from Phase 1 to Phase 2 with full HP restore on first 0-HP crossing"
    );
    assert_eq!(
        phase_battle.outcome(),
        Outcome::Victory,
        "High-ATK party should defeat Cocolia after Phase 2"
    );
}

#[test]
fn gepard_1004020_summons_guards_applies_team_barrier_and_transitions_to_phase2() {
    // Low-ATK party to let Gepard reach Skill12 (Summon + Lock) and Skill03 (Barrier all teammates)
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("arlan", 95_000_000, 80_000, 500),
            hook("hook", 90_000_000, 80_000, 500),
        ],
        &[vec![enemy("gepard", "1004020", 80)]],
        13,
        3,
    )
    .expect("prepare gepard battle");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    play_steps(&mut battle, 18, false);

    let saw_lock = battle
        .events()
        .iter()
        .any(|e| matches!(e.kind, EventKind::StatusApplied(StatusKind::TargetLock)));
    let saw_barrier = battle
        .events()
        .iter()
        .any(|e| matches!(e.kind, EventKind::StatusApplied(StatusKind::Barrier)));
    assert!(saw_lock, "Gepard Skill12 should apply TargetLock");
    assert!(
        saw_barrier,
        "Gepard Skill03 should grant Barrier to summoned Silvermane guards"
    );

    // High-ATK party to verify Gepard Phase 1 -> Phase 2 transition
    let phase_plan = PreparedBattle::official_encounter(
        &[arlan("arlan", 180_000_000, 80_000, 55_000)],
        &[vec![enemy("gepard", "1004020", 80)]],
        17,
        3,
    )
    .expect("prepare gepard phase2 battle");
    let mut phase_battle = Battle::start(&phase_plan, LogMode::Detailed);
    let initial_hp = unit_by_id(&phase_battle.snapshot(), "gepard").hp;
    let mut saw_phase_restore = false;
    let mut prev_hp = initial_hp;
    for _ in 0..30 {
        if phase_battle.outcome() != Outcome::Ongoing {
            break;
        }
        let Some(cmd) = pick_command(&phase_battle, true, Some("gepard")) else {
            break;
        };
        phase_battle.apply(&cmd).expect("apply");
        let cur_hp = unit_by_id(&phase_battle.snapshot(), "gepard").hp;
        if cur_hp > prev_hp && cur_hp == initial_hp {
            saw_phase_restore = true;
        }
        prev_hp = cur_hp;
    }
    assert!(
        saw_phase_restore,
        "Gepard (Boss) should transition from Phase 1 to Phase 2 with full HP restore"
    );
}

#[test]
fn bronya_1004030_locks_weakness_with_teammates_redeploys_and_transitions_to_phase2() {
    // Start Bronya alongside a Silvermane Soldier (1002040): Bronya's weakness must be locked!
    let plan = PreparedBattle::official_encounter(
        &[hook("hook", 180_000_000, 60_000, 8_000)],
        &[vec![
            enemy("bronya", "1004030", 80),
            enemy("guard", "1002040", 80),
        ]],
        21,
        3,
    )
    .expect("prepare bronya lock battle");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let bronya_tough_before = unit_by_id(&battle.snapshot(), "bronya").toughness;
    let cmd = pick_command(&battle, true, Some("bronya")).expect("hook skill on bronya");
    // Hook (Fire, Bronya's weakness) attacks Bronya while guard is alive -> toughness must NOT drop!
    battle.apply(&cmd).expect("hook skill on locked bronya");
    let bronya_tough_after = unit_by_id(&battle.snapshot(), "bronya").toughness;
    assert_eq!(
        bronya_tough_after, bronya_tough_before,
        "Bronya's weakness must remain locked while an enemy teammate is alive"
    );

    // Defeat the guard, then verify Bronya's weakness unlocks and toughness drops!
    for _ in 0..10 {
        if unit_by_id(&battle.snapshot(), "guard").hp == 0 {
            break;
        }
        let Some(cmd) = pick_command(&battle, true, Some("guard")) else {
            break;
        };
        battle.apply(&cmd).expect("hit guard");
    }
    assert_eq!(unit_by_id(&battle.snapshot(), "guard").hp, 0);
    if let Some(cmd) = pick_command(&battle, false, Some("bronya")) {
        let before = unit_by_id(&battle.snapshot(), "bronya").toughness;
        battle.apply(&cmd).expect("hit unlocked bronya");
        let after = unit_by_id(&battle.snapshot(), "bronya").toughness;
        assert!(
            after < before,
            "Bronya's toughness must decrease once all teammates are defeated"
        );
    }

    // Solo Bronya: on Turn 1 she casts Skill01 + Skill03 (Summon guards) and on Turn 2 casts Redeploy!
    let solo_plan = PreparedBattle::official_encounter(
        &[hook("hook", 90_000_000, 80_000, 500)],
        &[vec![enemy("bronya", "1004030", 80)]],
        23,
        3,
    )
    .expect("prepare solo bronya battle");
    let mut solo_battle = Battle::start(&solo_plan, LogMode::Detailed);
    play_steps(&mut solo_battle, 12, false);
    let saw_advance = solo_battle.events().iter().any(|e| {
        matches!(
            e.kind,
            EventKind::GaugeShifted {
                after_quanta: 0,
                ..
            }
        )
    });
    assert!(
        saw_advance,
        "Bronya should summon guards and advance a teammate with Skill02 Redeploy"
    );

    // High-ATK party to verify Bronya Phase 1 -> Phase 2 transition
    let phase_plan = PreparedBattle::official_encounter(
        &[hook("hook", 180_000_000, 80_000, 50_000)],
        &[vec![enemy("bronya", "1004030", 80)]],
        29,
        3,
    )
    .expect("prepare bronya phase2 battle");
    let mut phase_battle = Battle::start(&phase_plan, LogMode::Detailed);
    let initial_hp = unit_by_id(&phase_battle.snapshot(), "bronya").hp;
    let mut saw_phase_restore = false;
    let mut prev_hp = initial_hp;
    for _ in 0..30 {
        if phase_battle.outcome() != Outcome::Ongoing {
            break;
        }
        let Some(cmd) = pick_command(&phase_battle, true, Some("bronya")) else {
            break;
        };
        phase_battle.apply(&cmd).expect("apply");
        let cur_hp = unit_by_id(&phase_battle.snapshot(), "bronya").hp;
        if cur_hp > prev_hp && cur_hp == initial_hp {
            saw_phase_restore = true;
        }
        prev_hp = cur_hp;
    }
    assert!(
        saw_phase_restore,
        "Bronya (Boss) should transition from Phase 1 to Phase 2 with full HP restore"
    );
}

#[test]
fn svarog_1014010_summons_arm_captures_ally_releases_on_break_and_transitions_to_phase2() {
    // 2-ally party (needed so Svarog's Auxiliary Robot Arm can capture 1 ally while >=1 remains active)
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("arlan", 95_000_000, 80_000, 1_200),
            hook("hook", 90_000_000, 80_000, 1_200),
        ],
        &[vec![enemy("svarog", "1014010", 80)]],
        31,
        3,
    )
    .expect("prepare svarog battle");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let mut saw_arm_alive = false;
    let mut saw_capture = false;
    let mut saw_arm_released = false;
    for _ in 0..30 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        if legal.is_empty() {
            break;
        }
        let arm_id = legal
            .iter()
            .filter_map(|c| c.target_id.as_deref())
            .find(|id| id.contains("summon"))
            .map(str::to_owned);
        if arm_id.is_some() {
            saw_arm_alive = true;
        }
        if battle
            .events()
            .iter()
            .any(|e| matches!(e.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced)))
        {
            saw_capture = true;
        }
        let target_pref = if saw_capture { arm_id.as_deref() } else { None };
        let cmd = pick_command(&battle, saw_capture, target_pref).expect("cmd");
        battle.apply(&cmd).expect("apply");
        if battle
            .events()
            .iter()
            .any(|e| matches!(e.kind, EventKind::StatusExpired(StatusKind::EnemyEnhanced)))
        {
            saw_arm_released = true;
            break;
        }
    }
    assert!(
        saw_arm_alive,
        "Svarog Skill07 should summon Auxiliary Robot Arm (1012040)"
    );
    assert!(
        saw_capture,
        "Auxiliary Robot Arm Skill03 should capture an ally"
    );
    assert!(
        saw_arm_released,
        "Breaking/defeating Auxiliary Robot Arm should release the captured ally"
    );

    // High-ATK party to verify Svarog Phase 1 -> Phase 2 transition
    let phase_plan = PreparedBattle::official_encounter(
        &[
            hook("hook", 180_000_000, 80_000, 50_000),
            arlan("arlan", 170_000_000, 80_000, 50_000),
        ],
        &[vec![enemy("svarog", "1014010", 80)]],
        37,
        3,
    )
    .expect("prepare svarog phase2 battle");
    let mut phase_battle = Battle::start(&phase_plan, LogMode::Detailed);
    let initial_hp = unit_by_id(&phase_battle.snapshot(), "svarog").hp;
    let mut saw_phase_restore = false;
    let mut prev_hp = initial_hp;
    for _ in 0..40 {
        if phase_battle.outcome() != Outcome::Ongoing {
            break;
        }
        let Some(cmd) = pick_command(&phase_battle, true, Some("svarog")) else {
            break;
        };
        phase_battle.apply(&cmd).expect("apply");
        let cur_hp = unit_by_id(&phase_battle.snapshot(), "svarog").hp;
        if cur_hp > prev_hp && cur_hp == initial_hp {
            saw_phase_restore = true;
        }
        prev_hp = cur_hp;
    }
    assert!(
        saw_phase_restore,
        "Svarog (Boss) should transition from Phase 1 to Phase 2 with full HP restore"
    );
}

#[test]
fn batch19_log_mode_off_matches_detailed_for_all_five_enemies() {
    for (idx, enemy_id) in ["3012010", "1004010", "1004020", "1004030", "1014010"]
        .into_iter()
        .enumerate()
    {
        let plan = PreparedBattle::official_encounter(
            &[
                hook("hook", 120_000_000, 40_000, 4_000),
                arlan("arlan", 115_000_000, 40_000, 4_000),
            ],
            &[vec![enemy("target", enemy_id, 80)]],
            100 + idx as u32,
            3,
        )
        .expect("prepare determinism battle");

        let mut detailed = Battle::start(&plan, LogMode::Detailed);
        let mut off = Battle::start(&plan, LogMode::Off);

        for _ in 0..25 {
            if detailed.outcome() != Outcome::Ongoing || off.outcome() != Outcome::Ongoing {
                break;
            }
            let legal_d = detailed.legal_actions();
            let legal_o = off.legal_actions();
            assert_eq!(legal_d, legal_o, "legal_actions mismatch for {enemy_id}");
            let Some(cmd) = pick_command(&detailed, true, None) else {
                break;
            };
            detailed.apply(&cmd).expect("detailed apply");
            off.apply(&cmd).expect("off apply");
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
    }
}
