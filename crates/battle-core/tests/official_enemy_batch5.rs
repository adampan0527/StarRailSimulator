use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, DamageKind, Element, EventKind, LogMode,
    OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, StatusKind,
    official_enemy_stats, supports_official_enemy,
};

fn arlan(unit_id: &str, speed_micros: u64, hp: u32, aggro: u16) -> OfficialCharacter {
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
            attack: 2_000,
            base_attack: 2_000,
            defense: 1_000,
            base_defense: 1_000,
            base_aggro: aggro,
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
            ("skill.100801".into(), vec![0.5]),
            ("skill.100802".into(), vec![0.15, 1.2]),
            ("skill.100803".into(), vec![1.92, 0.96]),
            ("skill.100804".into(), vec![0.36]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn serval(unit_id: &str, speed_micros: u64, hp: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1103".into(),
        combat_type: CombatType {
            path: CombatPath::Erudition,
            element: Element::Thunder,
        },
        energy_capacity: 100,
        level: 80,
        stats: OfficialStats {
            hp,
            base_hp: hp,
            attack: 2_000,
            base_attack: 2_000,
            defense: 1_000,
            base_defense: 1_000,
            base_aggro: 75,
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
            ("skill.110301".into(), vec![1.0]),
            ("skill.110302".into(), vec![1.4, 0.6, 0.8, 2.0, 1.04]),
            ("skill.110303".into(), vec![1.8, 2.0]),
            ("skill.110304".into(), vec![0.72]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn herta(unit_id: &str, speed_micros: u64, hp: u32, aggro: u16) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1013".into(),
        combat_type: CombatType {
            path: CombatPath::Erudition,
            element: Element::Ice,
        },
        energy_capacity: 110,
        level: 80,
        stats: OfficialStats {
            hp,
            base_hp: hp,
            attack: 1_500,
            base_attack: 1_500,
            defense: 1_000,
            base_defense: 1_000,
            base_aggro: aggro,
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
            ("skill.101301".into(), vec![1.0]),
            ("skill.101302".into(), vec![1.0, 0.5, 0.2]),
            ("skill.101303".into(), vec![2.0]),
            ("skill.101304".into(), vec![0.5, 0.4]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn pela(unit_id: &str, speed_micros: u64, hp: u32) -> OfficialCharacter {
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
            attack: 1_500,
            base_attack: 1_500,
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

fn march_7th(unit_id: &str, speed_micros: u64, hp: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "march_7th.preservation".into(),
        combat_type: CombatType {
            path: CombatPath::Preservation,
            element: Element::Ice,
        },
        energy_capacity: 120,
        level: 80,
        stats: OfficialStats {
            hp,
            base_hp: hp,
            attack: 1_200,
            base_attack: 1_200,
            defense: 1_000,
            base_defense: 1_000,
            base_aggro: 150,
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
            ("skill.100101".into(), vec![1.0]),
            ("skill.100102".into(), vec![0.57, 3.0, 0.3, 760.0, 5.0]),
            ("skill.100103".into(), vec![1.5, 0.5, 1.0, 0.6]),
            ("skill.100104".into(), vec![1.0, 2.0]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn hook(unit_id: &str, speed_micros: u64, hp: u32) -> OfficialCharacter {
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
            attack: 1_500,
            base_attack: 1_500,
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
            effect_hit_rate_bp: 20_000,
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

fn natasha(unit_id: &str, speed_micros: u64, hp: u32, cleanse: bool) -> OfficialCharacter {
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
        enabled_trace_ids: if cleanse {
            vec!["trace.1105101".into()]
        } else {
            Vec::new()
        },
    }
}

fn bailu(unit_id: &str, speed_micros: u64, hp: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1211".into(),
        combat_type: CombatType {
            path: CombatPath::Abundance,
            element: Element::Thunder,
        },
        energy_capacity: 100,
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
            ("skill.121101".into(), vec![1.0]),
            ("skill.121102".into(), vec![0.117, 312.0, 0.15, 2.0]),
            ("skill.121103".into(), vec![0.135, 360.0, 2.0]),
            ("skill.121104".into(), vec![0.054, 144.0, 0.18, 480.0, 2.0]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn tingyun(unit_id: &str, speed_micros: u64, hp: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1202".into(),
        combat_type: CombatType {
            path: CombatPath::Harmony,
            element: Element::Thunder,
        },
        energy_capacity: 130,
        level: 80,
        stats: OfficialStats {
            hp,
            base_hp: hp,
            attack: 1_500,
            base_attack: 1_500,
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
            ("skill.120201".into(), vec![1.0]),
            ("skill.120202".into(), vec![0.4, 0.5, 3.0, 0.25]),
            ("skill.120203".into(), vec![50.0, 2.0, 0.5]),
            ("skill.120204".into(), vec![0.6]),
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

fn unit<'a>(
    snapshot: &'a star_rail_battle_core::Snapshot,
    id: &str,
) -> &'a star_rail_battle_core::UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|entry| entry.unit_id == id)
        .expect("unit in snapshot")
}

#[test]
fn batch5_penacony_elites_are_supported_and_match_4_7_0_stats() {
    let expected = [
        (
            "3003010",
            160_u16,
            [Element::Fire, Element::Thunder, Element::Wind],
        ),
        (
            "3003030",
            100_u16,
            [Element::Fire, Element::Thunder, Element::Imaginary],
        ),
        (
            "3003050",
            100_u16,
            [Element::Physical, Element::Fire, Element::Imaginary],
        ),
        (
            "3013010",
            120_u16,
            [Element::Thunder, Element::Quantum, Element::Imaginary],
        ),
    ];

    for (id, toughness, weaknesses) in expected {
        assert!(supports_official_enemy(id), "{id} should be verified");
        let stats = official_enemy_stats(id, 80).unwrap();
        assert_eq!(stats.max_toughness, toughness, "{id} toughness");
        for element in weaknesses {
            assert!(
                stats.weaknesses[element.index()],
                "{id} should be weak to {element:?}"
            );
        }

        let plan = PreparedBattle::official_encounter(
            &[herta("ally.herta", 100_000_000, 30_000, 75)],
            &[vec![enemy("enemy.elite", id, 80)]],
            17,
            3,
        )
        .unwrap();
        let detailed = Battle::start(&plan, LogMode::Detailed);
        let silent = Battle::start(&plan, LogMode::Off);
        assert_eq!(detailed.outcome(), Outcome::Ongoing);
        assert_eq!(detailed.snapshot(), silent.snapshot());
    }
}

#[test]
#[expect(clippy::too_many_lines)]
fn beyond_overcooked_stove_heating_ignites_and_branches_to_aoe_or_kitchen_mishap() {
    // Branch A: 6 non-weakness attacks in Calm ignite Stove Heating -> enters Fury (1 action/turn);
    // failing to reach 6 more stacks before its next turn unleashes 烈焰爆炒 (620% Fire AoE, +20 SP, Slow).
    let plan_aoe = PreparedBattle::official_encounter(
        &[
            herta("ally.herta", 160_000_000, 50_000, 75),
            natasha("ally.nat", 155_000_000, 50_000, false),
            bailu("ally.bailu", 150_000_000, 50_000),
            tingyun("ally.tingyun", 145_000_000, 50_000),
        ],
        &[vec![enemy("enemy.dino", "3003010", 80)]],
        31,
        5,
    )
    .unwrap();
    let mut battle = Battle::start(&plan_aoe, LogMode::Detailed);
    for step in 0..6 {
        let actor = battle.ordinary_actor().unwrap().to_owned();
        battle
            .apply(&Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.dino".into()),
            })
            .unwrap();
    }
    assert!(
        battle.events().iter().any(|event| {
            event.target_id.as_deref() == Some("enemy.dino")
                && event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "6 hits in Calm must immediately ignite Stove Heating (Fury)"
    );

    // Let Dino act in Fury without hitting it 6 more times: Natasha/Bailu/Tingyun use non-attack skills.
    let events_before_aoe = battle.events().len();
    let mut step = 6;
    while step < 20 {
        let actor = battle.ordinary_actor().unwrap().to_owned();
        let command = if matches!(actor.as_str(), "ally.nat" | "ally.bailu" | "ally.tingyun")
            && battle.snapshot().skill_points > 0
        {
            Command {
                decision_index: step,
                actor_id: actor.clone(),
                action: Action::Skill,
                target_id: Some(actor),
            }
        } else {
            Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.dino".into()),
            }
        };
        battle.apply(&command).unwrap();
        step += 1;
        if battle.events()[events_before_aoe..].iter().any(|event| {
            event.target_id.as_deref() == Some("enemy.dino")
                && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }) {
            break;
        }
    }
    let aoe_events = &battle.events()[events_before_aoe..];
    let aoe_direct_hits = aoe_events
        .iter()
        .filter(|event| {
            event.source_id.as_deref() == Some("enemy.dino")
                && matches!(
                    event.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .count();
    assert_eq!(
        aoe_direct_hits, 4,
        "烈焰爆炒 must hit all 4 allies with a 620% Fire AoE (no Kitchen Mishap)"
    );
    assert!(
        !aoe_events.iter().any(|event| {
            event.source_id.as_deref() == Some("enemy.dino")
                && event.target_id.as_deref() == Some("enemy.dino")
                && matches!(
                    event.kind,
                    EventKind::Damage {
                        kind: DamageKind::Additional,
                        ..
                    }
                )
        }),
        "under-threshold Fury must cast 烈焰爆炒 rather than Kitchen Mishap"
    );

    // Branch B: Reaching 6 hits in Fury triggers 厨房事故 immediately:
    // 30% Dino MaxHP self-damage, 5% Dino MaxHP to teammate Flamespawn, permanent -50% DEF on Dino.
    let plan_mishap = PreparedBattle::official_encounter(
        &[
            herta("ally.herta", 240_000_000, 50_000, 75),
            pela("ally.pela", 230_000_000, 50_000),
            natasha("ally.nat", 220_000_000, 50_000, false),
            march_7th("ally.march", 210_000_000, 50_000),
        ],
        &[vec![
            enemy("enemy.dino", "3003010", 80),
            enemy("enemy.flame", "8001010", 80),
        ]],
        33,
        5,
    )
    .unwrap();
    let mut mishap = Battle::start(&plan_mishap, LogMode::Detailed);
    let dino_max_hp = unit(&mishap.snapshot(), "enemy.dino").max_hp;
    let expected_self_dmg = u32::try_from(u64::from(dino_max_hp) * 3_000 / 10_000).unwrap();
    let expected_mate_dmg = u32::try_from(u64::from(dino_max_hp) * 500 / 10_000).unwrap();

    // Record Herta's first Basic damage before DefenseDown.
    mishap
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.dino".into()),
        })
        .unwrap();
    let dmg_before_def_down = mishap
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("ally.herta")
                && event.target_id.as_deref() == Some("enemy.dino") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .expect("direct damage before def down");

    // 11 more Basic attacks (total 12 hits: 6 to ignite, 6 in Fury to trigger 厨房事故).
    for step in 1..12 {
        let actor = mishap.ordinary_actor().unwrap().to_owned();
        mishap
            .apply(&Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.dino".into()),
            })
            .unwrap();
    }
    let self_mishap = mishap.events().iter().find_map(|event| match event.kind {
        EventKind::Damage {
            kind: DamageKind::Additional,
            amount,
            ..
        } if event.source_id.as_deref() == Some("enemy.dino")
            && event.target_id.as_deref() == Some("enemy.dino") =>
        {
            Some(amount)
        }
        _ => None,
    });
    let mate_mishap = mishap.events().iter().find_map(|event| match event.kind {
        EventKind::Damage {
            kind: DamageKind::Additional,
            amount,
            ..
        } if event.source_id.as_deref() == Some("enemy.dino")
            && event.target_id.as_deref() == Some("enemy.flame") =>
        {
            Some(amount)
        }
        _ => None,
    });
    assert_eq!(self_mishap, Some(expected_self_dmg));
    assert_eq!(mate_mishap, Some(expected_mate_dmg));
    assert!(mishap.events().iter().any(|event| {
        event.source_id.as_deref() == Some("enemy.dino")
            && event.target_id.as_deref() == Some("enemy.dino")
            && event.kind == EventKind::StatusApplied(StatusKind::DefenseDown)
    }));

    // Next Herta Basic deals noticeably higher damage due to permanent -50% DEF on Dino.
    let mut step = 12;
    while mishap.ordinary_actor() != Some("ally.herta") {
        let actor = mishap.ordinary_actor().unwrap().to_owned();
        mishap
            .apply(&Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.dino".into()),
            })
            .unwrap();
        step += 1;
    }
    let before_after_hit = mishap.events().len();
    mishap
        .apply(&Command {
            decision_index: step,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.dino".into()),
        })
        .unwrap();
    let dmg_after_def_down = mishap.events()[before_after_hit..]
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("ally.herta")
                && event.target_id.as_deref() == Some("enemy.dino") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .expect("direct damage after def down");
    assert!(
        dmg_after_def_down > dmg_before_def_down * 13 / 10,
        "permanent -50% DEF must significantly boost damage ({dmg_before_def_down} -> {dmg_after_def_down})"
    );

    // Branch C: DoT ticks also increment Stove Heating stacks (Hook Skill applies Fire Burn).
    let plan_dot = PreparedBattle::official_encounter(
        &[
            hook("ally.hook", 160_000_000, 50_000),
            herta("ally.herta", 150_000_000, 50_000, 75),
            pela("ally.pela", 140_000_000, 50_000),
            natasha("ally.nat", 130_000_000, 50_000, false),
        ],
        &[vec![enemy("enemy.dino", "3003010", 80)]],
        37,
        5,
    )
    .unwrap();
    let mut dot_battle = Battle::start(&plan_dot, LogMode::Detailed);
    // 1 Hook Skill (applies Burn) + 4 Basics = 5 direct attacks (NOT 6!).
    dot_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.hook".into(),
            action: Action::Skill,
            target_id: Some("enemy.dino".into()),
        })
        .unwrap();
    for step in 1..5 {
        let actor = dot_battle.ordinary_actor().unwrap().to_owned();
        dot_battle
            .apply(&Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.dino".into()),
            })
            .unwrap();
    }
    assert!(
        dot_battle.events().iter().any(|event| {
            event.target_id.as_deref() == Some("enemy.dino")
                && event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "Burn DoT tick must provide the 6th Stove Heating stack and ignite Fury"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn past_confined_and_caged_splits_evangelism_across_locked_targets_and_break_interrupts() {
    // Compare two identical branches from the moment Skill04 (使者带锁链) locks 1 random ally:
    // - b1: no other ally attacks during charge -> Skill05 hits 1 locked ally for 1500% Physical.
    // - b2: all 4 allies attack during charge -> all 4 are locked and split 1500% -> 375% each.
    let four_supports = PreparedBattle::official_encounter(
        &[
            natasha("ally.nat", 125_000_000, 80_000, false),
            bailu("ally.bailu", 120_000_000, 80_000),
            tingyun("ally.tingyun", 115_000_000, 80_000),
            march_7th("ally.march", 110_000_000, 80_000),
        ],
        &[vec![enemy("enemy.cage", "3003030", 80)]],
        43,
        5,
    )
    .unwrap();

    let mut b1 = Battle::start(&four_supports, LogMode::Detailed);
    let mut s1 = 0;
    while !b1.events().iter().any(|event| {
        event.target_id.as_deref() == Some("enemy.cage")
            && event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    }) {
        let actor = b1.ordinary_actor().unwrap().to_owned();
        // Use non-shield/non-reduction skills before charge; alternate Basic to keep SP stocked,
        // avoiding Bailu's Invigoration / March's Shield so raw Physical damage compares cleanly.
        let action = if actor == "ally.nat" && b1.snapshot().skill_points > 2 {
            Action::Skill
        } else {
            Action::Basic
        };
        let target_id = if action == Action::Skill {
            Some(actor.clone())
        } else {
            Some("enemy.cage".into())
        };
        b1.apply(&Command {
            decision_index: s1,
            actor_id: actor,
            action,
            target_id,
        })
        .unwrap();
        s1 += 1;
    }
    let idx1 = b1.events().len();
    let mut b2 = b1.clone();
    let mut s2 = s1;

    // In b1: all allies use non-attacking Skills during charge (Natasha/Bailu/Tingyun/March target themselves,
    // wait: March shields herself so only compare Natasha/Bailu/Tingyun without shield!).
    while !b1.events()[idx1..].iter().any(|event| {
        event.target_id.as_deref() == Some("enemy.cage")
            && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
    }) {
        let actor = b1.ordinary_actor().unwrap().to_owned();
        b1.apply(&Command {
            decision_index: s1,
            actor_id: actor.clone(),
            action: Action::Skill,
            target_id: Some(actor),
        })
        .unwrap();
        s1 += 1;
    }
    // In b2: all 4 allies Basic-attack `enemy.cage` during charge -> all 4 become TargetLocked and split 1500% -> 375% each!
    while !b2.events()[idx1..].iter().any(|event| {
        event.target_id.as_deref() == Some("enemy.cage")
            && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
    }) {
        let actor = b2.ordinary_actor().unwrap().to_owned();
        b2.apply(&Command {
            decision_index: s2,
            actor_id: actor,
            action: Action::Basic,
            target_id: Some("enemy.cage".into()),
        })
        .unwrap();
        s2 += 1;
    }

    let collect_evangelism_hits = |events: &[star_rail_battle_core::Event]| -> Vec<u32> {
        let mut hits = Vec::new();
        for event in events {
            if event.target_id.as_deref() == Some("enemy.cage")
                && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            {
                break;
            }
            if event.source_id.as_deref() == Some("enemy.cage")
                && let EventKind::Damage {
                    kind: DamageKind::Direct,
                    amount,
                    ..
                } = event.kind
            {
                hits.push(amount);
            }
        }
        hits
    };

    let solo_hits = collect_evangelism_hits(&b1.events()[idx1..]);
    let split_hits = collect_evangelism_hits(&b2.events()[idx1..]);
    assert_eq!(
        solo_hits.len(),
        1,
        "unshared Evangelism hits only 1 locked ally"
    );
    assert_eq!(
        split_hits.len(),
        4,
        "4 attacking allies split Evangelism 4 ways"
    );
    assert!(
        (i64::from(solo_hits[0]) - i64::from(split_hits[0] * 4)).abs() <= 4,
        "4-way split damage should be 1/4 of solo damage ({solo_hits:?} vs {split_hits:?})"
    );

    // Branch B: Breaking `enemy.cage` during `IsAiming` interrupts `Skill05` and adds 50% extra delay (75% total break delay).
    let break_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.arlan", 125_000_000, 80_000, 100),
            serval("ally.serval", 120_000_000, 80_000),
            natasha("ally.nat", 115_000_000, 80_000, false),
            bailu("ally.bailu", 110_000_000, 80_000),
        ],
        &[vec![enemy("enemy.cage", "3003030", 80)]],
        47,
        5,
    )
    .unwrap();
    let mut break_battle = Battle::start(&break_plan, LogMode::Detailed);
    let mut step = 0;
    while !break_battle.events().iter().any(|event| {
        event.target_id.as_deref() == Some("enemy.cage")
            && event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    }) {
        let actor = break_battle.ordinary_actor().unwrap().to_owned();
        let toughness = unit(&break_battle.snapshot(), "enemy.cage").toughness;
        let command = if matches!(actor.as_str(), "ally.arlan" | "ally.serval") && toughness > 20 {
            Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Skill,
                target_id: Some("enemy.cage".into()),
            }
        } else if matches!(actor.as_str(), "ally.nat" | "ally.bailu")
            && break_battle.snapshot().skill_points > 0
        {
            Command {
                decision_index: step,
                actor_id: actor.clone(),
                action: Action::Skill,
                target_id: Some(actor),
            }
        } else {
            Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.cage".into()),
            }
        };
        break_battle.apply(&command).unwrap();
        step += 1;
    }
    let before_break_events = break_battle.events().len();
    let gauge_before_break = unit(&break_battle.snapshot(), "enemy.cage").gauge_quanta;
    while unit(&break_battle.snapshot(), "enemy.cage").toughness > 0 {
        let actor = break_battle.ordinary_actor().unwrap().to_owned();
        let action = if matches!(actor.as_str(), "ally.arlan" | "ally.serval") {
            Action::Skill
        } else {
            Action::Basic
        };
        break_battle
            .apply(&Command {
                decision_index: step,
                actor_id: actor,
                action,
                target_id: Some("enemy.cage".into()),
            })
            .unwrap();
        step += 1;
    }
    let break_events = &break_battle.events()[before_break_events..];
    assert!(break_events.iter().any(|event| {
        event.target_id.as_deref() == Some("enemy.cage")
            && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
    }));
    let total_gauge_delay: u64 = break_events
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::GaugeShifted {
                before_quanta,
                after_quanta,
            } if event.target_id.as_deref() == Some("enemy.cage")
                && after_quanta > before_quanta =>
            {
                Some(after_quanta - before_quanta)
            }
            _ => None,
        })
        .sum();
    assert_eq!(
        total_gauge_delay, 7_500_000_000_000_000,
        "break during charge must apply 25% base + 50% extra delay (gauge before={gauge_before_break})"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn present_inebriated_in_revelry_inflicts_dots_detonates_at_125_percent_and_cancels_on_cleanse_or_break()
 {
    // Branch A: Slow ally lets 3003050 act Turn 1 (Skill02 + Skill04 -> Wind Shear + Shock + Charge)
    // and Turn 2 (Skill05 -> 125% DoT detonation + clears all DoTs).
    let plan_detonate = PreparedBattle::official_encounter(
        &[herta("ally.herta", 65_000_000, 80_000, 75)],
        &[vec![enemy("enemy.wine", "3003050", 80)]],
        53,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan_detonate, LogMode::Detailed);
    // Lv80 SPD of 3003050 = 158.4 -> Turn 1 AV 63.1, Turn 2 AV 126.3; Herta SPD 65 -> Turn 1 AV 153.8.
    // Count DoT detonation events occurring right before `StatusExpired(EnemyEnhanced)` (Skill05).
    let expire_idx = battle
        .events()
        .iter()
        .position(|event| {
            event.target_id.as_deref() == Some("enemy.wine")
                && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        })
        .expect("Skill05 must expire EnemyEnhanced");
    let detonation_hits: Vec<u32> = battle.events()[..expire_idx]
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                amount,
                ..
            } if event.target_id.as_deref() == Some("ally.herta") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        detonation_hits.len(),
        2,
        "Skill05 must detonate both Wind Shear and Shock DoTs applied by Turn 1 Skill02+Skill04"
    );
    // Because Skill02 applied 1 stack of Wind Shear or Shock and Skill04 applied 1 stack of each,
    // one DoT is at 2 stacks (2 * 120% * 125% = 300% ATK) and the other at 1 stack (120% * 125% = 150% ATK).
    let max_hit = *detonation_hits.iter().max().unwrap();
    let min_hit = *detonation_hits.iter().min().unwrap();
    assert!(
        (i64::from(max_hit) - i64::from(min_hit * 2)).abs() <= 2,
        "2-stack DoT detonation should be 2x the 1-stack DoT detonation ({detonation_hits:?})"
    );

    // Branch B: Cleansing all ally DoTs after Skill04 immediately cancels DotChargeMonitor (no Skill05 detonation).
    // At SPD 260 vs 3003050's 158.4: Natasha acts at AV 38.5 (before Turn 1), AV 76.9 (cleanses DoT #1),
    // and AV 115.4 (cleanses DoT #2) before 3003050's Turn 2 at AV 126.3.
    let plan_cleanse_cancel = PreparedBattle::official_encounter(
        &[natasha("ally.nat", 260_000_000, 80_000, true)],
        &[vec![enemy("enemy.wine", "3003050", 80)]],
        61,
        5,
    )
    .unwrap();
    let mut cb = Battle::start(&plan_cleanse_cancel, LogMode::Detailed);
    cb.apply(&Command {
        decision_index: 0,
        actor_id: "ally.nat".into(),
        action: Action::Basic,
        target_id: Some("enemy.wine".into()),
    })
    .unwrap();
    assert!(cb.events().iter().any(|event| {
        event.target_id.as_deref() == Some("enemy.wine")
            && event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    }));
    let after_charge = cb.events().len();
    cb.apply(&Command {
        decision_index: 1,
        actor_id: "ally.nat".into(),
        action: Action::Skill,
        target_id: Some("ally.nat".into()),
    })
    .unwrap();
    cb.apply(&Command {
        decision_index: 2,
        actor_id: "ally.nat".into(),
        action: Action::Skill,
        target_id: Some("ally.nat".into()),
    })
    .unwrap();
    assert!(
        cb.events()[after_charge..].iter().any(|event| {
            event.target_id.as_deref() == Some("enemy.wine")
                && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }),
        "cleansing all ally DoTs must immediately cancel 3003050's charged detonation"
    );

    // Branch C: Weakness Break also cancels 3003050's charge.
    let plan_break = PreparedBattle::official_encounter(
        &[
            hook("ally.hook", 220_000_000, 80_000),
            natasha("ally.nat", 210_000_000, 80_000, false),
            herta("ally.herta", 200_000_000, 80_000, 75),
            pela("ally.pela", 190_000_000, 80_000),
        ],
        &[vec![enemy("enemy.wine", "3003050", 80)]],
        67,
        5,
    )
    .unwrap();
    let mut bb = Battle::start(&plan_break, LogMode::Detailed);
    // Whittle toughness (100) down with Hook Fire Skills (20) + Natasha Physical Basics (10) while keeping >0 before charge.
    let mut step = 0;
    while !bb.events().iter().any(|event| {
        event.target_id.as_deref() == Some("enemy.wine")
            && event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    }) {
        let actor = bb.ordinary_actor().unwrap().to_owned();
        let toughness = unit(&bb.snapshot(), "enemy.wine").toughness;
        let command = if actor == "ally.hook" && toughness > 20 && bb.snapshot().skill_points > 0 {
            Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Skill,
                target_id: Some("enemy.wine".into()),
            }
        } else if actor == "ally.nat" && toughness <= 20 && bb.snapshot().skill_points > 0 {
            Command {
                decision_index: step,
                actor_id: actor.clone(),
                action: Action::Skill,
                target_id: Some(actor),
            }
        } else {
            Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.wine".into()),
            }
        };
        bb.apply(&command).unwrap();
        step += 1;
    }
    let before_break = bb.events().len();
    while unit(&bb.snapshot(), "enemy.wine").toughness > 0 {
        let actor = bb.ordinary_actor().unwrap().to_owned();
        let action = if actor == "ally.hook" && bb.snapshot().skill_points > 0 {
            Action::Skill
        } else {
            Action::Basic
        };
        bb.apply(&Command {
            decision_index: step,
            actor_id: actor,
            action,
            target_id: Some("enemy.wine".into()),
        })
        .unwrap();
        step += 1;
    }
    assert!(bb.events()[before_break..].iter().any(|event| {
        event.target_id.as_deref() == Some("enemy.wine")
            && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
    }));
}

#[test]
#[expect(clippy::too_many_lines)]
fn shell_of_faded_rage_safeguard_and_unmingled_flame_bounce_scaling_and_break_reset() {
    // Branch A: Safeguard (-60% unbroken DMG taken, +75% extra break delay, +50% broken vulnerability).
    let plan = PreparedBattle::official_encounter(
        &[
            herta("ally.herta", 200_000_000, 80_000, 75),
            arlan("ally.arlan", 195_000_000, 80_000, 100),
            serval("ally.serval", 190_000_000, 80_000),
            bailu("ally.bailu", 185_000_000, 80_000),
        ],
        &[vec![enemy("enemy.shell", "3013010", 80)]],
        71,
        5,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    assert_eq!(unit(&battle.snapshot(), "enemy.shell").vulnerability_bp, 0);

    // Step 0: Herta Ice Basic while Shell is unbroken (toughness 120, Safeguard -60% active).
    battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.shell".into()),
        })
        .unwrap();
    let dmg_unbroken = battle
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("ally.herta") => Some(amount),
            _ => None,
        })
        .expect("unbroken damage");

    // Break Shell (120 toughness) with Thunder allies (Arlan/Serval Skills = 20, Bailu Basic = 10).
    let mut step = 1;
    let mut break_event_start = 0;
    while unit(&battle.snapshot(), "enemy.shell").toughness > 0 {
        let actor = battle.ordinary_actor().unwrap().to_owned();
        if unit(&battle.snapshot(), "enemy.shell").toughness <= 20
            && matches!(actor.as_str(), "ally.arlan" | "ally.serval" | "ally.bailu")
        {
            break_event_start = battle.events().len();
        }
        let action = if matches!(actor.as_str(), "ally.arlan" | "ally.serval")
            && battle.snapshot().skill_points > 0
        {
            Action::Skill
        } else {
            Action::Basic
        };
        battle
            .apply(&Command {
                decision_index: step,
                actor_id: actor,
                action,
                target_id: Some("enemy.shell".into()),
            })
            .unwrap();
        step += 1;
    }

    assert_eq!(
        unit(&battle.snapshot(), "enemy.shell").vulnerability_bp,
        5_000
    );
    let total_break_delay: u64 = battle.events()[break_event_start..]
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::GaugeShifted {
                before_quanta,
                after_quanta,
            } if event.target_id.as_deref() == Some("enemy.shell")
                && after_quanta > before_quanta =>
            {
                Some(after_quanta - before_quanta)
            }
            _ => None,
        })
        .sum();
    assert_eq!(
        total_break_delay, 10_000_000_000_000_000,
        "Safeguard break must apply 25% base + 75% extra delay = 100% GAUGE_FULL"
    );

    // Next Herta Basic while Shell is broken (no 10% toughness reduction, no 60% Safeguard, +50% Vuln -> ~4.167x).
    while battle.ordinary_actor() != Some("ally.herta") {
        let actor = battle.ordinary_actor().unwrap().to_owned();
        battle
            .apply(&Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.shell".into()),
            })
            .unwrap();
        step += 1;
    }
    let before_broken_herta = battle.events().len();
    battle
        .apply(&Command {
            decision_index: step,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.shell".into()),
        })
        .unwrap();
    let dmg_broken = battle.events()[before_broken_herta..]
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("ally.herta") => Some(amount),
            _ => None,
        })
        .expect("broken damage");
    let expected_broken = u32::try_from(u64::from(dmg_unbroken) * 150 / 36).unwrap();
    assert!(
        (i64::from(dmg_broken) - i64::from(expected_broken)).abs() <= 5,
        "broken damage {dmg_broken} should be ~4.167x unbroken damage {dmg_unbroken} (expected ~{expected_broken})"
    );

    // Branch B: 无明火 stacks scale Skill07 bounce hits (Turn 1: 4 hits, Turn 2: 5 hits, Turn 3: 8 hits)
    // and consecutive hits never repeat the same ally when 2 allies are alive.
    let bounce_plan = PreparedBattle::official_encounter(
        &[
            herta("ally.herta", 40_000_000, 100_000, 75),
            pela("ally.pela", 39_000_000, 100_000),
        ],
        &[vec![enemy("enemy.shell", "3013010", 80)]],
        73,
        3,
    )
    .unwrap();
    let bounce_battle = Battle::start(&bounce_plan, LogMode::Detailed);
    let mut enemy_attack_segments: Vec<Vec<String>> = Vec::new();
    for event in bounce_battle.events() {
        if event.source_id.as_deref() == Some("enemy.shell") {
            match event.kind {
                EventKind::EnemyAttack => enemy_attack_segments.push(Vec::new()),
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    ..
                } => {
                    if let Some(seg) = enemy_attack_segments.last_mut()
                        && let Some(target) = &event.target_id
                    {
                        seg.push(target.clone());
                    }
                }
                _ => {}
            }
        }
    }
    assert!(
        enemy_attack_segments.len() >= 5,
        "expected at least 5 enemy attack segments in 3 Shell turns, got {enemy_attack_segments:?}"
    );
    assert_eq!(
        enemy_attack_segments[0].len(),
        1,
        "Turn 1 Skill01 single hit"
    );
    assert_eq!(
        enemy_attack_segments[1].len(),
        4,
        "Turn 1 Skill07 = 3+1 hits"
    );
    assert_eq!(
        enemy_attack_segments[2].len(),
        2,
        "Turn 2 Skill06 AoE 2 allies"
    );
    assert_eq!(
        enemy_attack_segments[3].len(),
        5,
        "Turn 2 Skill07 = 3+2 hits"
    );
    assert_eq!(
        enemy_attack_segments[4].len(),
        8,
        "Turn 3 Skill07 = 3+5 hits"
    );
    for seg_idx in [1, 3, 4] {
        for pair in enemy_attack_segments[seg_idx].windows(2) {
            assert_ne!(
                pair[0], pair[1],
                "Skill07 consecutive hits must not repeat same target when >=2 allies live: {:?}",
                enemy_attack_segments[seg_idx]
            );
        }
    }
}
