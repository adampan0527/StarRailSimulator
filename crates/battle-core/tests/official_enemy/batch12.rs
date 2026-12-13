//! Official enemy integration tests (batch12).

use star_rail_battle_core::{
    Action, Battle, BattleError, CombatPath, CombatType, Command, DamageKind, Element, EventKind,
    LogMode, OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot,
    StatusKind, UnitSnapshot, official_enemy_stats, supports_official_enemy,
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
            effect_hit_rate_bp: 10_000,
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

fn natasha(unit_id: &str, speed_micros: u64, hp: u32) -> OfficialCharacter {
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
            attack: 1_000,
            base_attack: 1_000,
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
        .find(|u| u.unit_id == id)
        .unwrap_or_else(|| panic!("missing unit {id}"))
}

fn find_command(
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
                && cmd.target_id.as_deref() == target_id
        })
        .unwrap_or_else(|| {
            panic!(
                "missing legal command ({actor_id}, {action:?}, {target_id:?}); available: {:?}",
                battle.legal_actions()
            )
        })
}

#[test]
fn batch12_official_enemy_stats_and_support() {
    let ids = [
        "4032010", "4032030", "4032040", "4032050", "4052010", "4052020",
    ];
    for id in ids {
        assert!(supports_official_enemy(id), "expected {id} to be supported");
    }

    // 4032010 黑潮蚀刃: StanceBase=90 (30 toughness), Weaknesses=[Thunder, Quantum, Imaginary]
    let blade = official_enemy_stats("4032010", 80).expect("4032010 stats");
    assert_eq!(blade.max_toughness, 30);
    assert!(blade.weaknesses[Element::Thunder.index()]);
    assert!(blade.weaknesses[Element::Quantum.index()]);
    assert!(blade.weaknesses[Element::Imaginary.index()]);
    assert!(!blade.weaknesses[Element::Physical.index()]);
    assert_eq!(blade.resist_bp[Element::Thunder.index()], 0);
    assert_eq!(blade.resist_bp[Element::Physical.index()], 2_000);
    assert_eq!(blade.initial_delay_ratio_bp, 10_000);

    // 4032030 黑潮蚀斧: StanceBase=120 (40 toughness), Weaknesses=[Physical, Thunder, Quantum]
    let axe = official_enemy_stats("4032030", 80).expect("4032030 stats");
    assert_eq!(axe.max_toughness, 40);
    assert!(axe.weaknesses[Element::Physical.index()]);
    assert!(axe.weaknesses[Element::Thunder.index()]);
    assert!(axe.weaknesses[Element::Quantum.index()]);
    assert!(!axe.weaknesses[Element::Fire.index()]);
    assert_eq!(axe.resist_bp[Element::Fire.index()], 2_000);

    // 4032040 黑潮参议: StanceBase=90 (30 toughness), SpeedBase=155, Weaknesses=[Fire, Thunder, Wind]
    let scholar = official_enemy_stats("4032040", 80).expect("4032040 stats");
    assert_eq!(scholar.max_toughness, 30);
    assert!(scholar.speed_micros > blade.speed_micros);
    assert!(scholar.weaknesses[Element::Fire.index()]);
    assert!(scholar.weaknesses[Element::Thunder.index()]);
    assert!(scholar.weaknesses[Element::Wind.index()]);

    // 4032050 黑潮朽弓: StanceBase=90 (30 toughness), SpeedBase=155, Weaknesses=[Physical, Ice, Quantum]
    let shooter = official_enemy_stats("4032050", 80).expect("4032050 stats");
    assert_eq!(shooter.max_toughness, 30);
    assert_eq!(shooter.speed_micros, scholar.speed_micros);
    assert!(shooter.weaknesses[Element::Physical.index()]);
    assert!(shooter.weaknesses[Element::Ice.index()]);
    assert!(shooter.weaknesses[Element::Quantum.index()]);

    // 4052010 浪花侍女: StanceBase=120 (40 toughness), SpeedBase=144, Weaknesses=[Physical, Thunder, Wind]
    let maiden = official_enemy_stats("4052010", 80).expect("4052010 stats");
    assert_eq!(maiden.max_toughness, 40);
    assert!(maiden.weaknesses[Element::Physical.index()]);
    assert!(maiden.weaknesses[Element::Thunder.index()]);
    assert!(maiden.weaknesses[Element::Wind.index()]);

    // 4052020 泡影稚子: StanceBase=120 (40 toughness), SpeedBase=120, Weaknesses=[Fire, Thunder]
    let mirage = official_enemy_stats("4052020", 80).expect("4052020 stats");
    assert_eq!(mirage.max_toughness, 40);
    assert!(mirage.weaknesses[Element::Fire.index()]);
    assert!(mirage.weaknesses[Element::Thunder.index()]);
    assert!(!mirage.weaknesses[Element::Ice.index()]);
    assert!(mirage.effect_resistance_bp < maiden.effect_resistance_bp);
}

#[test]
fn black_tide_blade_4032010_four_hit_blast_and_corrosion_heal_strongth() {
    let team = vec![
        arlan("a1", 98_000_000, 12_000, 1_500),
        natasha("a2", 92_000_000, 12_000),
        pela("a3", 85_000_000, 12_000, 1_000),
    ];
    let waves = vec![vec![enemy("blade", "4032010", 80)]];
    let prepared =
        PreparedBattle::official_encounter(&team, &waves, 11, 3).expect("prepare 4032010");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    assert_eq!(battle.outcome(), Outcome::Ongoing);

    // Enemy acts first (speed > 95). Check 4-hit Blast on primary (+ adjacent) and Corrosion applied.
    let blade_hits: Vec<_> = battle
        .events()
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("blade")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .collect();
    assert!(
        blade_hits.len() == 8 || blade_hits.len() == 12,
        "expected 4-hit blast (8 or 12 hits), got {}",
        blade_hits.len()
    );
    let corroded_allies: Vec<String> = battle
        .events()
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("blade")
                && e.kind == EventKind::StatusApplied(StatusKind::Vulnerability)
        })
        .filter_map(|e| e.target_id.clone())
        .collect();
    assert!(
        !corroded_allies.is_empty(),
        "expected Corrosion applied to damaged allies"
    );

    let mut saw_corrosion_attack_heal = false;
    let mut saw_strongth_buff = false;
    for _ in 0..8 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        let actor = legal[0].actor_id.clone();
        let before_events = battle.events().len();
        if actor == "a2" && corroded_allies.contains(&"a1".to_string()) {
            let cmd = find_command(&battle, "a2", Action::Skill, Some("a1"));
            battle.apply(&cmd).expect("natasha skill");
            if battle.events()[before_events..].iter().any(|e| {
                e.target_id.as_deref() == Some("a1")
                    && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            }) {
                saw_strongth_buff = true;
            }
        } else {
            let cmd = find_command(&battle, &actor, Action::Basic, Some("blade"));
            battle.apply(&cmd).expect("ally basic");
            if corroded_allies.contains(&actor)
                && battle.events()[before_events..].iter().any(|e| {
                    e.source_id.as_deref() == Some(actor.as_str())
                        && e.target_id.as_deref() == Some(actor.as_str())
                        && matches!(e.kind, EventKind::Heal { amount } if amount > 0)
                })
            {
                saw_corrosion_attack_heal = true;
            }
        }
    }
    assert!(
        saw_corrosion_attack_heal,
        "expected corroded ally attacking to heal corroded HP"
    );
    assert!(
        saw_strongth_buff || corroded_allies.iter().all(|id| id != "a1"),
        "expected healing corroded ally to grant Strongth"
    );
}

#[test]
fn black_tide_shooter_4032050_aoe_corrosion_and_strongth_damage_boost() {
    let team = vec![
        arlan("a1", 90_000_000, 15_000, 1_000),
        natasha("a2", 95_000_000, 15_000),
        pela("a3", 85_000_000, 15_000, 1_000),
    ];
    let waves = vec![vec![enemy("shooter", "4032050", 80)]];
    let prepared =
        PreparedBattle::official_encounter(&team, &waves, 22, 3).expect("prepare 4032050");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let shooter_hits: Vec<_> = battle
        .events()
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("shooter")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .collect();
    assert_eq!(shooter_hits.len(), 3, "expected 1-hit AoE across 3 allies");
    for id in ["a1", "a2", "a3"] {
        assert!(
            battle.events().iter().any(|e| {
                e.source_id.as_deref() == Some("shooter")
                    && e.target_id.as_deref() == Some(id)
                    && e.kind == EventKind::StatusApplied(StatusKind::Vulnerability)
            }),
            "expected Corrosion on {id}"
        );
    }

    // Natasha (a2, speed 95) heals a1 -> clears a1's Corrosion & grants Strongth (+50% DMG)!
    let ev_before_heal = battle.events().len();
    battle
        .apply(&find_command(&battle, "a2", Action::Skill, Some("a1")))
        .expect("natasha heal a1");
    assert!(
        battle.events()[ev_before_heal..].iter().any(|e| {
            e.target_id.as_deref() == Some("a1")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "expected Strongth (+50% DMG) granted to a1 upon clearing Corrosion"
    );

    // a1 acts with Strongth active -> boosted Basic damage, then Strongth expires.
    let ev_boosted = battle.events().len();
    battle
        .apply(&find_command(&battle, "a1", Action::Basic, Some("shooter")))
        .expect("a1 boosted basic");
    let boosted_dmg: u32 = battle.events()[ev_boosted..]
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("a1") => Some(amount),
            _ => None,
        })
        .sum();
    assert!(
        battle.events()[ev_boosted..].iter().any(|e| {
            e.target_id.as_deref() == Some("a1")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }),
        "expected Strongth to expire after a1's boosted attack"
    );

    // Baseline non-corroded a1 Basic attack against 4032050.
    let base_team = vec![arlan("a1", 200_000_000, 15_000, 1_000)];
    let base_prepared =
        PreparedBattle::official_encounter(&base_team, &waves, 22, 3).expect("prepare baseline");
    let mut base_battle = Battle::start(&base_prepared, LogMode::Detailed);
    let ev_base = base_battle.events().len();
    base_battle
        .apply(&find_command(
            &base_battle,
            "a1",
            Action::Basic,
            Some("shooter"),
        ))
        .expect("baseline basic");
    let base_dmg: u32 = base_battle.events()[ev_base..]
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("a1") => Some(amount),
            _ => None,
        })
        .sum();
    assert!(
        boosted_dmg > base_dmg * 14 / 10,
        "expected Strongth (+50% DMG) boosted damage ({boosted_dmg}) > 1.4x baseline ({base_dmg})"
    );
}

#[test]
fn black_tide_axe_4032030_revenge_shared_split_and_single_trigger_cap() {
    let team = vec![
        arlan("a1", 200_000_000, 20_000, 5_000),
        pela("a2", 80_000_000, 20_000, 1_000),
        natasha("a3", 70_000_000, 20_000),
    ];
    let waves = vec![vec![
        enemy("axe1", "4032030", 80),
        enemy("fodder", "8001010", 1),
        enemy("axe2", "4032030", 80),
    ]];
    let prepared =
        PreparedBattle::official_encounter(&team, &waves, 33, 3).expect("prepare 4032030");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let ev_start = battle.events().len();
    battle
        .apply(&find_command(&battle, "a1", Action::Basic, Some("fodder")))
        .expect("kill fodder");
    let new_events = &battle.events()[ev_start..];
    assert_eq!(unit(&battle.snapshot(), "fodder").hp, 0);

    let advanced_axes: Vec<_> = new_events
        .iter()
        .filter(|e| {
            matches!(
                e.kind,
                EventKind::GaugeShifted {
                    after_quanta: 0,
                    ..
                }
            ) && matches!(e.target_id.as_deref(), Some("axe1" | "axe2"))
        })
        .collect();
    assert_eq!(
        advanced_axes.len(),
        1,
        "expected at most 1 黑潮蚀斧 to trigger 仇隙 simultaneously"
    );

    let triggered_id = advanced_axes[0].target_id.as_deref().unwrap();
    let aoe_hits: Vec<_> = new_events
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some(triggered_id)
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .collect();
    assert_eq!(
        aoe_hits.len(),
        3,
        "expected triggered 黑潮蚀斧 to cast Skill02 仇心忿火 (AoE hitting all 3 allies)"
    );
}

#[test]
fn black_tide_scholar_4032040_stealth_targeting_vulnerability_break_and_alone_clear() {
    // 1) Alone (DarkTeamCount=1): never enters Stealth, uses Skill02 (250% Physical Single).
    let solo_team = vec![arlan("a1", 90_000_000, 15_000, 1_000)];
    let solo_waves = vec![vec![enemy("scholar", "4032040", 80)]];
    let solo_prepared = PreparedBattle::official_encounter(&solo_team, &solo_waves, 41, 3)
        .expect("prepare solo 4032040");
    let solo_battle = Battle::start(&solo_prepared, LogMode::Detailed);
    assert!(
        solo_battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("scholar")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        }),
        "solo 4032040 must attack with Skill02 instead of entering Stealth"
    );
    assert!(
        solo_battle
            .legal_actions()
            .iter()
            .any(|cmd| cmd.target_id.as_deref() == Some("scholar")),
        "solo 4032040 must remain selectable"
    );

    // 2) With a teammate (DarkTeamCount=2): Turn 1 enters Stealth -> unselectable as primary target,
    // +50% Vulnerability, and killing teammate immediately clears Stealth!
    // Give allies speed 150 (AV 66.7) so they act after Scholar's Turn 1 (AV ~48.9) and before Turn 2 (AV ~97.8).
    let duo_team = vec![
        arlan("a1", 150_000_000, 15_000, 5_000),
        pela("a2", 145_000_000, 15_000, 1_000),
    ];
    let duo_waves = vec![vec![
        enemy("scholar", "4032040", 80),
        enemy("fodder", "8001010", 1),
    ]];
    let duo_prepared = PreparedBattle::official_encounter(&duo_team, &duo_waves, 42, 3)
        .expect("prepare duo 4032040");
    let mut duo_battle = Battle::start(&duo_prepared, LogMode::Detailed);

    assert!(
        !duo_battle
            .legal_actions()
            .iter()
            .any(|cmd| cmd.target_id.as_deref() == Some("scholar")),
        "stealthed 4032040 must not appear as primary target in legal_actions"
    );
    let bad_cmd = Command {
        decision_index: duo_battle.snapshot().decision_index,
        actor_id: "a1".into(),
        action: Action::Basic,
        target_id: Some("scholar".into()),
    };
    assert_eq!(duo_battle.apply(&bad_cmd), Err(BattleError::InvalidTarget));
    assert_eq!(
        unit(&duo_battle.snapshot(), "scholar").vulnerability_bp,
        5_000,
        "stealthed 4032040 must have +50% Vulnerability"
    );

    duo_battle
        .apply(&find_command(
            &duo_battle,
            "a1",
            Action::Basic,
            Some("fodder"),
        ))
        .expect("kill fodder");
    assert_eq!(unit(&duo_battle.snapshot(), "fodder").hp, 0);
    assert_eq!(
        unit(&duo_battle.snapshot(), "scholar").vulnerability_bp,
        0,
        "unstealthed 4032040 (when alone) must lose Stealth Vulnerability"
    );
    assert!(
        duo_battle
            .legal_actions()
            .iter()
            .any(|cmd| cmd.target_id.as_deref() == Some("scholar")),
        "unstealthed 4032040 must become selectable again"
    );
}

#[test]
fn wave_maiden_4052010_aoe_wave_berth_five_hit_advance_and_deathrattle_all() {
    let team = vec![
        arlan("a1", 200_000_000, 15_000, 100),
        pela("a2", 190_000_000, 15_000, 100),
        natasha("a3", 180_000_000, 15_000),
    ];
    let waves = vec![vec![
        enemy("maiden", "4052010", 80),
        enemy("ally_e1", "8001010", 80),
        enemy("ally_e2", "8001010", 80),
    ]];
    let prepared =
        PreparedBattle::official_encounter(&team, &waves, 51, 3).expect("prepare 4052010");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let mut advanced_on_hit = None;
    for hit_num in 1..=5 {
        let actor = battle.legal_actions()[0].actor_id.clone();
        let ev_before = battle.events().len();
        battle
            .apply(&find_command(
                &battle,
                &actor,
                Action::Basic,
                Some("maiden"),
            ))
            .expect("ally basic on maiden");
        let saw_advance = battle.events()[ev_before..].iter().any(|e| {
            e.target_id.as_deref() == Some("maiden")
                && matches!(
                    e.kind,
                    EventKind::GaugeShifted {
                        after_quanta: 0,
                        ..
                    }
                )
        });
        if saw_advance {
            advanced_on_hit = Some(hit_num);
            break;
        }
    }
    assert_eq!(
        advanced_on_hit,
        Some(5),
        "expected 请泊舟暂歇 to trigger 100% action advance on the 5th hit"
    );

    // Deathrattle hits ALL other living enemies (both e1 and e2, including non-adjacent).
    let dr_team = vec![arlan("a1", 200_000_000, 15_000, 100_000)];
    let dr_waves = vec![vec![
        enemy("maiden", "4052010", 80),
        enemy("e1", "4032010", 80),
        enemy("e2", "4032010", 80),
    ]];
    let dr_prepared = PreparedBattle::official_encounter(&dr_team, &dr_waves, 52, 3)
        .expect("prepare 4052010 deathrattle");
    let mut dr_battle = Battle::start(&dr_prepared, LogMode::Detailed);
    let e1_hp_before = unit(&dr_battle.snapshot(), "e1").hp;
    let e2_hp_before = unit(&dr_battle.snapshot(), "e2").hp;
    dr_battle
        .apply(&find_command(
            &dr_battle,
            "a1",
            Action::Basic,
            Some("maiden"),
        ))
        .expect("kill maiden");
    let snap = dr_battle.snapshot();
    assert_eq!(unit(&snap, "maiden").hp, 0);
    assert!(
        unit(&snap, "e1").hp < e1_hp_before && unit(&snap, "e2").hp < e2_hp_before,
        "expected 冥河的孤独难耐 deathrattle to damage ALL living enemy teammates"
    );
}

#[test]
fn mirage_child_4052020_charge_lock_bonus_hit_break_cd_and_deathrattle_adjacent() {
    let team = vec![
        arlan("a1", 90_000_000, 20_000, 1_000),
        pela("a2", 85_000_000, 20_000, 1_000),
    ];
    let waves = vec![vec![
        enemy("mc1", "4052020", 80),
        enemy("mc2", "4052020", 80),
    ]];
    let prepared =
        PreparedBattle::official_encounter(&team, &waves, 61, 3).expect("prepare 4052020 pair");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let locked_target = battle
        .events()
        .iter()
        .find_map(|e| {
            (e.source_id.as_deref() == Some("mc1")
                && e.kind == EventKind::StatusApplied(StatusKind::TargetLock))
            .then(|| e.target_id.clone())
            .flatten()
        })
        .expect("expected mc1 to lock a party target with 向蜃楼冲锋");

    let mc2_hits: Vec<_> = battle
        .events()
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("mc2")
                && e.target_id.as_deref() == Some(locked_target.as_str())
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .collect();
    assert_eq!(
        mc2_hits.len(),
        2,
        "expected mc2 to deal 2 hits (base + bonus) to locked target while mc1 is charging"
    );

    let mut cleared_lock = false;
    for _ in 0..6 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        let actor = legal[0].actor_id.clone();
        let ev_before = battle.events().len();
        let action = if actor == "a1" {
            Action::Skill
        } else {
            Action::Basic
        };
        battle
            .apply(&find_command(&battle, &actor, action, Some("mc1")))
            .expect("attack mc1");
        if battle.events()[ev_before..].iter().any(|e| {
            e.source_id.as_deref() == Some("mc1")
                && e.kind == EventKind::StatusExpired(StatusKind::TargetLock)
        }) {
            cleared_lock = true;
            break;
        }
    }
    assert!(
        cleared_lock,
        "expected breaking charging 泡影稚子 to clear 向蜃楼冲锋"
    );

    // Deathrattle adjacent-only check: [mc, adj, far] -> killing mc damages adj, NOT far!
    let dr_team = vec![arlan("a1", 200_000_000, 15_000, 100_000)];
    let dr_waves = vec![vec![
        enemy("mc", "4052020", 80),
        enemy("adj", "4032010", 80),
        enemy("far", "4032010", 80),
    ]];
    let dr_prepared = PreparedBattle::official_encounter(&dr_team, &dr_waves, 62, 3)
        .expect("prepare 4052020 deathrattle");
    let mut dr_battle = Battle::start(&dr_prepared, LogMode::Detailed);
    let adj_hp_before = unit(&dr_battle.snapshot(), "adj").hp;
    let far_hp_before = unit(&dr_battle.snapshot(), "far").hp;
    dr_battle
        .apply(&find_command(&dr_battle, "a1", Action::Basic, Some("mc")))
        .expect("kill mc");
    let snap = dr_battle.snapshot();
    assert_eq!(unit(&snap, "mc").hp, 0);
    assert!(
        unit(&snap, "adj").hp < adj_hp_before,
        "expected 泡沫的宿命如此 deathrattle to damage adjacent enemy"
    );
    assert_eq!(
        unit(&snap, "far").hp,
        far_hp_before,
        "expected 泡沫的宿命如此 deathrattle NOT to damage non-adjacent enemy"
    );
}

#[test]
fn batch12_log_mode_off_vs_detailed_determinism() {
    let team = vec![
        arlan("a1", 130_000_000, 15_000, 1_500),
        pela("a2", 125_000_000, 15_000, 1_200),
        natasha("a3", 115_000_000, 15_000),
    ];
    let waves = vec![
        vec![
            enemy("blade", "4032010", 80),
            enemy("axe", "4032030", 80),
            enemy("scholar", "4032040", 80),
        ],
        vec![
            enemy("shooter", "4032050", 80),
            enemy("maiden", "4052010", 80),
            enemy("mc1", "4052020", 80),
            enemy("mc2", "4052020", 80),
        ],
    ];
    let prepared =
        PreparedBattle::official_encounter(&team, &waves, 1212, 3).expect("prepare determinism");

    let run = |mode: LogMode| -> Snapshot {
        let mut battle = Battle::start(&prepared, mode);
        for _ in 0..40 {
            if battle.outcome() != Outcome::Ongoing {
                break;
            }
            let legal = battle.legal_actions();
            if let Some(cmd) = legal.into_iter().next() {
                battle.apply(&cmd).expect("execute legal");
            }
        }
        battle.snapshot()
    };

    let off = run(LogMode::Off);
    let detailed = run(LogMode::Detailed);
    assert_eq!(
        off, detailed,
        "LogMode::Off and LogMode::Detailed must produce bit-identical snapshots"
    );
}
