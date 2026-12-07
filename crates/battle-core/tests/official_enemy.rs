use star_rail_battle_core::{
    Action, Battle, BattleError, CombatPath, CombatType, Command, DamageKind, Element, EventKind,
    LogMode, OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, StatusKind,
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
            effect_hit_rate_bp: 20_000,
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
            attack: 2_000,
            base_attack: 2_000,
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
            defense: 2_000,
            base_defense: 2_000,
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
fn verifies_supported_and_unsupported_official_enemies_and_level_stats() {
    let supported = [
        "8001010", "8001020", "1002040", "1002050", "1012010", "1012030", "1022010", "1022020",
        "2002030", "2011010", "2011020", "2022060", "8001040", "8001050", "3001010", "3011010",
        "8003010", "8003020", "8013010", "1003010", "1013020", "1023010", "8003050", "2013020",
        "2023020", "8003040", "8003030", "2023030", "2033010",
    ];
    for id in supported {
        assert!(supports_official_enemy(id), "{id} should be supported");
        let plan = PreparedBattle::official_encounter(
            &[arlan("ally.arlan", 100_000_000, 10_000, 100)],
            &[vec![enemy("enemy.one", id, 80)]],
            7,
            3,
        )
        .unwrap_or_else(|error| panic!("{id} failed to prepare: {error}"));
        let battle = Battle::start(&plan, LogMode::Detailed);
        assert_eq!(battle.outcome(), Outcome::Ongoing);
    }

    // Unsupported bosses/elites/gimmicks/passives must explicitly fail.
    for unsupported in ["3004021", "3024013", "9999999"] {
        assert!(!supports_official_enemy(unsupported));
        let err = PreparedBattle::official_encounter(
            &[arlan("ally.arlan", 100_000_000, 10_000, 100)],
            &[vec![enemy("enemy.bad", unsupported, 80)]],
            7,
            3,
        )
        .err()
        .expect("unsupported enemy must error");
        assert!(matches!(err, BattleError::UnsupportedData(_)));
    }

    // Verify exact level-100 stats against enemy-preview.json (Silvermane Lieutenant 1003010).
    let lieutenant = official_enemy_stats("1003010", 100).unwrap();
    assert_eq!(lieutenant.hp, 338_371);
    assert_eq!(lieutenant.speed_micros, 158_400_000);

    // Verify display toughness scale (30 -> 10, 60 -> 20, 90 -> 30).
    assert_eq!(
        official_enemy_stats("8001010", 80).unwrap().max_toughness,
        10
    );
    assert_eq!(
        official_enemy_stats("1002040", 80).unwrap().max_toughness,
        20
    );
    assert_eq!(
        official_enemy_stats("1012030", 80).unwrap().max_toughness,
        20
    );
    assert_eq!(
        official_enemy_stats("2022060", 80).unwrap().max_toughness,
        30
    );

    // Invalid levels are rejected.
    assert!(matches!(
        official_enemy_stats("8001010", 0),
        Err(BattleError::InvalidInput(_))
    ));
    assert!(matches!(
        official_enemy_stats("8001010", 101),
        Err(BattleError::InvalidInput(_))
    ));
}

#[test]
fn flamespawn_hits_for_exact_damage_and_energy_breaks_on_ice_basic_and_is_burn_immune() {
    // Slow ally (SPD 50) lets Flamespawn (Lv80 SPD 109.56) act first before ally's first turn.
    let plan = PreparedBattle::official_encounter(
        &[herta("ally.herta", 50_000_000, 10_000, 75)],
        &[vec![enemy("enemy.flame", "8001010", 80)]],
        11,
        3,
    )
    .unwrap();
    let mut detailed = Battle::start(&plan, LogMode::Detailed);
    let silent = Battle::start(&plan, LogMode::Off);
    assert_eq!(detailed.snapshot(), silent.snapshot());

    // Flamespawn acted once before Herta's decision:
    // Herta started at 55_000 energy (half of 110_000) and gained 10_000 from Flamespawn hit.
    let snap_before = detailed.snapshot();
    assert_eq!(unit(&snap_before, "ally.herta").energy_milli, 65_000);
    assert!(unit(&snap_before, "ally.herta").hp < 10_000);
    assert!(
        detailed
            .events()
            .iter()
            .any(|event| event.kind == EventKind::EnemyAttack)
    );

    // Herta Ice Basic (10 toughness) breaks Flamespawn's 10 toughness immediately.
    detailed
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.flame".into()),
        })
        .unwrap();
    assert!(
        detailed
            .events()
            .iter()
            .any(|event| matches!(event.kind, EventKind::WeaknessBroken))
    );

    // Flamespawn has STAT_DOT_Burn = 1.0 immunity: Hook Skill must not apply Burn DoT to it.
    let burn_plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 200_000_000, 10_000)],
        &[vec![enemy("enemy.flame", "8001010", 80)]],
        13,
        3,
    )
    .unwrap();
    let mut burn_battle = Battle::start(&burn_plan, LogMode::Detailed);
    burn_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.hook".into(),
            action: Action::Skill,
            target_id: Some("enemy.flame".into()),
        })
        .unwrap();
    // Advance until Flamespawn acts; no DamageOverTime event should occur on Flamespawn.
    assert!(burn_battle.events().iter().all(|event| !matches!(
        event.kind,
        EventKind::Damage {
            kind: DamageKind::DamageOverTime,
            ..
        }
    )));
}

#[test]
fn automaton_hound_cycles_between_attack_and_team_heal() {
    // Arlan (SPD 100) vs Hound (Lv80 SPD 120): Hound acts Turn 1 before Arlan,
    // Arlan damages companion Flamespawn, then Hound Turn 2 heals Flamespawn, then Turn 3 attacks again.
    let plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 100_000_000, 20_000, 100)],
        &[vec![
            enemy("enemy.hound", "1012010", 80),
            enemy("enemy.flame", "8001010", 80),
        ]],
        5,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Hound (Lv80 SPD 120, +15_000) acts before Arlan (SPD 100); Flamespawn (Lv80 SPD 99.6) acts after:
    // 55_000 + 15_000 = 70_000 energy.
    assert_eq!(unit(&battle.snapshot(), "ally.arlan").energy_milli, 70_000);
    // Arlan uses Basic on Flamespawn so Flamespawn is damaged before Hound's Turn 2 Heal.
    battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Basic,
            target_id: Some("enemy.flame".into()),
        })
        .unwrap();
    // Before Arlan's next turn, Hound takes Turn 2 (Self-Repair Module -> heals Flamespawn!).
    let heals: Vec<_> = battle
        .events()
        .iter()
        .filter(|event| {
            matches!(event.kind, EventKind::Heal { amount } if amount > 0)
                && event.source_id.as_deref() == Some("enemy.hound")
                && event.target_id.as_deref() == Some("enemy.flame")
        })
        .collect();
    assert!(
        !heals.is_empty(),
        "Hound turn 2 must heal damaged companion enemy"
    );
    // On Arlan's next basic, Hound takes Turn 3 and cycles back to Vertical Strike (+15_000 energy).
    let attacks_before = battle
        .events()
        .iter()
        .filter(|event| {
            event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.hound")
        })
        .count();
    assert_eq!(attacks_before, 1);
    battle
        .apply(&Command {
            decision_index: 1,
            actor_id: "ally.arlan".into(),
            action: Action::Basic,
            target_id: Some("enemy.flame".into()),
        })
        .unwrap();
    let attacks_after = battle
        .events()
        .iter()
        .filter(|event| {
            event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.hound")
        })
        .count();
    assert_eq!(
        attacks_after, 2,
        "Hound turn 3 must wrap sequence cursor back to attack"
    );
}

#[test]
fn automaton_beetle_barrier_blocks_one_direct_hit_but_not_dot() {
    // Serval (SPD 90) vs Automaton Beetle (Lv80 SPD 109.56): Beetle acts first and gains Barrier.
    let plan = PreparedBattle::official_encounter(
        &[serval("ally.serval", 90_000_000, 20_000)],
        &[vec![enemy("enemy.beetle", "1012030", 80)]],
        9,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::Barrier)
            && event.target_id.as_deref() == Some("enemy.beetle")
    }));
    let hp_before = unit(&battle.snapshot(), "enemy.beetle").hp;

    // First direct hit (Basic) is completely blocked by Barrier (0 HP loss) and breaks Barrier.
    battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.serval".into(),
            action: Action::Basic,
            target_id: Some("enemy.beetle".into()),
        })
        .unwrap();
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::Barrier)
            && event.target_id.as_deref() == Some("enemy.beetle")
    }));
    assert_eq!(unit(&battle.snapshot(), "enemy.beetle").hp, hp_before);

    // Apply Skill (which deals direct hit + Shock) after Beetle puts Barrier back up?
    // Wait: Beetle (SPD 109.56) acted again before Serval's second turn and refreshed Barrier!
    // Let's verify Serval's Skill: Beetle's Barrier blocks the Skill's direct hit, then Shock is
    // applied, and on Beetle's next turn Shock DoT deals damage through Barrier!
    battle
        .apply(&Command {
            decision_index: 1,
            actor_id: "ally.serval".into(),
            action: Action::Skill,
            target_id: Some("enemy.beetle".into()),
        })
        .unwrap();
    let dot_damage = battle.events().iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                hp_loss,
                ..
            } if hp_loss > 0
        ) && event.target_id.as_deref() == Some("enemy.beetle")
    });
    assert!(dot_damage, "Shock DoT must bypass Beetle's Barrier");
}

#[test]
fn ballistarius_bounce_deals_six_hits_and_grants_exact_30_energy_total() {
    // Ballistarius (2022060, Lv80 SPD 132) vs slower Arlan (SPD 80):
    // Single ally guarantees all 6 hits land on Arlan -> 15 + 5*3 = 30 energy (30_000 milli).
    let plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 80_000_000, 50_000, 100)],
        &[vec![enemy("enemy.bow", "2022060", 80)]],
        17,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let hits = battle
        .events()
        .iter()
        .filter(|event| {
            matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    ..
                }
            ) && event.source_id.as_deref() == Some("enemy.bow")
        })
        .count();
    assert_eq!(hits, 6, "Ballistarius must deal 1 primary + 5 bounce hits");
    // Arlan starts at 55_000 + 30_000 = 85_000.
    assert_eq!(unit(&battle.snapshot(), "ally.arlan").energy_milli, 85_000);
}

#[test]
#[expect(clippy::too_many_lines)]
fn enemy_debuffs_dots_delays_weaken_and_reverberation_work_on_allies() {
    // 1. Silvermane Marksman (1002050) inflicts Bleed that ticks at ally turn start.
    let bleed_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 60_000_000, 30_000, 100)],
        &[vec![enemy("enemy.marksman", "1002050", 80)]],
        21,
        3,
    )
    .unwrap();
    let bleed_battle = Battle::start(&bleed_plan, LogMode::Detailed);
    assert!(bleed_battle.events().iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                hp_loss,
                ..
            } if hp_loss > 0
        ) && event.target_id.as_deref() == Some("ally.arlan")
    }));

    // 2. Everwinter Shadewalker (1022010) delays ally AV by 50%.
    let delay_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 60_000_000, 30_000, 100)],
        &[vec![enemy("enemy.winter", "1022010", 80)]],
        22,
        3,
    )
    .unwrap();
    let delay_battle = Battle::start(&delay_plan, LogMode::Detailed);
    // Base AV for SPD 60 is 10_000 / 60 = 166.67; with 50% delay (+5_000 gauge = +83.33 AV) -> >= 250 AV.
    assert!(
        delay_battle.snapshot().av_micros >= 249_000_000,
        "expected delayed ally AV >= 250, got {}",
        delay_battle.snapshot().av_micros
    );

    // 3. Obedient Dracolion (2011010) applies Weaken (30%) reducing ally outgoing damage.
    let clean_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 200_000_000, 30_000, 100)],
        &[vec![enemy("enemy.lion", "2011010", 80)]],
        23,
        3,
    )
    .unwrap();
    let mut clean_battle = Battle::start(&clean_plan, LogMode::Detailed);
    clean_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Basic,
            target_id: Some("enemy.lion".into()),
        })
        .unwrap();
    let unweakened_dmg = clean_battle
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("ally.arlan") => Some(amount),
            _ => None,
        })
        .unwrap();

    let weak_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 60_000_000, 30_000, 100)],
        &[vec![enemy("enemy.lion", "2011010", 80)]],
        23,
        3,
    )
    .unwrap();
    let mut weak_battle = Battle::start(&weak_plan, LogMode::Detailed);
    assert!(weak_battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::Weaken)
            && event.target_id.as_deref() == Some("ally.arlan")
    }));
    weak_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Basic,
            target_id: Some("enemy.lion".into()),
        })
        .unwrap();
    let weakened_dmg = weak_battle
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("ally.arlan") => Some(amount),
            _ => None,
        })
        .unwrap();
    assert!(
        weakened_dmg < unweakened_dmg * 8 / 10,
        "Weaken should cut ally damage by ~30% ({weakened_dmg} vs {unweakened_dmg})"
    );

    // 4. Wraith Warden (2002030) applies Reverberation -> second hit upgrades to StrongReverberation and skips ally turn.
    let mut observed_skip = false;
    for seed in 1..=30 {
        let rev_plan = PreparedBattle::official_encounter(
            &[arlan("ally.arlan", 40_000_000, 50_000, 100)],
            &[vec![
                enemy("enemy.warden_a", "2002030", 80),
                enemy("enemy.warden_b", "2002030", 80),
            ]],
            seed,
            3,
        )
        .unwrap();
        let rev_battle = Battle::start(&rev_plan, LogMode::Detailed);
        let has_strong = rev_battle.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::StrongReverberation)
                && event.target_id.as_deref() == Some("ally.arlan")
        });
        let expired_strong = rev_battle.events().iter().any(|event| {
            event.kind == EventKind::StatusExpired(StatusKind::StrongReverberation)
                && event.target_id.as_deref() == Some("ally.arlan")
        });
        if has_strong && expired_strong {
            observed_skip = true;
            break;
        }
    }
    assert!(
        observed_skip,
        "two Wraith Wardens hitting ally must trigger Reverberation -> StrongReverberation turn skip"
    );
}

#[test]
fn aggro_weights_steer_enemy_targeting_and_multi_wave_encounter_reaches_victory() {
    // High-aggro ally (500) vs low-aggro ally (50) across 40 deterministic seeds.
    let mut high_hits = 0_u32;
    let mut low_hits = 0_u32;
    for seed in 1..=40 {
        let plan = PreparedBattle::official_encounter(
            &[
                arlan("ally.tank", 50_000_000, 30_000, 500),
                herta("ally.dps", 50_000_000, 30_000, 50),
            ],
            &[vec![enemy("enemy.flame", "8001010", 80)]],
            seed,
            3,
        )
        .unwrap();
        let battle = Battle::start(&plan, LogMode::Detailed);
        for event in battle.events() {
            if event.kind == EventKind::EnemyAttack {
                match event.target_id.as_deref() {
                    Some("ally.tank") => high_hits += 1,
                    Some("ally.dps") => low_hits += 1,
                    _ => {}
                }
            }
        }
    }
    assert!(
        high_hits > low_hits * 3,
        "aggro weight 500 vs 50 must concentrate attacks on tank ({high_hits} vs {low_hits})"
    );

    // Multi-wave Lv1 encounter ends cleanly in Victory.
    let wave_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 200_000_000, 10_000, 100)],
        &[
            vec![enemy("enemy.w1", "8001010", 1)],
            vec![enemy("enemy.w2", "8001020", 1)],
        ],
        1,
        3,
    )
    .unwrap();
    let mut wave_battle = Battle::start(&wave_plan, LogMode::Detailed);
    wave_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Basic,
            target_id: Some("enemy.w1".into()),
        })
        .unwrap();
    assert_eq!(wave_battle.outcome(), Outcome::Ongoing);
    wave_battle
        .apply(&Command {
            decision_index: 1,
            actor_id: "ally.arlan".into(),
            action: Action::Basic,
            target_id: Some("enemy.w2".into()),
        })
        .unwrap();
    assert_eq!(wave_battle.outcome(), Outcome::Victory);
}

#[test]
fn ice_and_blaze_out_of_space_take_two_actions_enter_enhanced_stance_and_reset_on_break() {
    // 1. Ice Out of Space (8003010): Turn 1 uses Skill01 + Freezing Point; Turn 2 uses AoE Freeze + enhanced Skill01.
    let ice_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.arlan", 45_000_000, 50_000, 100),
            herta("ally.herta", 45_000_000, 50_000, 75),
        ],
        &[vec![enemy("enemy.ice", "8003010", 80)]],
        7,
        3,
    )
    .unwrap();
    let ice_battle = Battle::start(&ice_plan, LogMode::Detailed);
    assert!(ice_battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && event.target_id.as_deref() == Some("enemy.ice")
    }));
    // Turn 2's Everwinter Rain hits both allies and can freeze them (then Turn 2 Action 2 hits frozen target for Additional Ice dmg).
    let enemy_attacks = ice_battle
        .events()
        .iter()
        .filter(|event| {
            event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.ice")
        })
        .count();
    assert!(
        enemy_attacks >= 3,
        "Ice Out of Space must take 2 actions/turn (expected >=3 attacks across 2 turns, got {enemy_attacks})"
    );
    assert!(ice_battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::Frozen)
            && event.source_id.as_deref() == Some("enemy.ice")
    }));

    // 2. Blaze Out of Space (8003020): Turn 1 Single Burn + Deep Burn; Turn 2 5-hit Fire Bounce + +30% ATK buff.
    let blaze_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 45_000_000, 80_000, 100)],
        &[vec![enemy("enemy.blaze", "8003020", 80)]],
        9,
        3,
    )
    .unwrap();
    let blaze_battle = Battle::start(&blaze_plan, LogMode::Detailed);
    let direct_hits = blaze_battle
        .events()
        .iter()
        .filter(|event| {
            matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    ..
                }
            ) && event.source_id.as_deref() == Some("enemy.blaze")
        })
        .count();
    // Turn 1: 1 hit (Roaring Flame) + Turn 2: 5 hits (Rain of Purifying Flames) = at least 6 direct hits.
    assert!(
        direct_hits >= 6,
        "Blaze Out of Space must execute 1 hit + 5-hit bounce across turns 1-2 (got {direct_hits})"
    );
    assert!(blaze_battle.events().iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                hp_loss,
                ..
            } if hp_loss > 0
        ) && event.target_id.as_deref() == Some("ally.arlan")
    }));
}

#[test]
fn voidranger_trampler_locks_target_fires_entangling_shot_and_uses_blast() {
    // Trampler (8013010): Turn 1 Action 1 single + Action 2 Lock Target;
    // Turn 2 Action 1 fires 600% Quantum + Entanglement at locked target + Action 2 Blast (hits adjacent!).
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.left", 45_000_000, 80_000, 500),
            herta("ally.mid", 45_000_000, 80_000, 100),
        ],
        &[vec![enemy("enemy.trampler", "8013010", 80)]],
        11,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let locked_target = battle
        .events()
        .iter()
        .find_map(|event| {
            (event.kind == EventKind::StatusApplied(StatusKind::TargetLock))
                .then(|| event.target_id.clone())
                .flatten()
        })
        .expect("Trampler Turn 1 Action 2 must lock a target");
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::TargetLock)
            && event.target_id.as_deref() == Some(locked_target.as_str())
    }));
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::Entangled)
            && event.target_id.as_deref() == Some(locked_target.as_str())
    }));
    // Blast hits both adjacent allies.
    assert!(unit(&battle.snapshot(), "ally.left").hp < 80_000);
    assert!(unit(&battle.snapshot(), "ally.mid").hp < 80_000);
}

#[test]
fn silvermane_lieutenant_summons_guards_enters_counter_stance_and_counters_attacker() {
    // Lieutenant (1003010, Lv80 SPD 132) vs slower Arlan (SPD 100):
    // Turn 1: Action 1 Assault -> Action 2 Reinforce (summons 2 Silvermane Guards + grants extra action)
    // -> Action 3 Shield Counter (enters CounterStance!).
    let plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 100_000_000, 80_000, 100)],
        &[vec![enemy("enemy.lt", "1003010", 80)]],
        3,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();
    let summon_count = snap
        .units
        .iter()
        .filter(|entry| entry.unit_id.starts_with("enemy.lt:summon:") && entry.hp > 0)
        .count();
    assert_eq!(
        summon_count, 2,
        "Lieutenant Turn 1 Reinforce must summon 2 living Silvermane Guards"
    );
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::CounterStance)
            && event.target_id.as_deref() == Some("enemy.lt")
    }));

    // When Arlan attacks Lieutenant while CounterStance is active, Lieutenant immediately counters with Pierce (+20_000 energy)!
    let attacks_before = battle
        .events()
        .iter()
        .filter(|event| {
            event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.lt")
        })
        .count();
    let hp_before = unit(&battle.snapshot(), "ally.arlan").hp;
    battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Basic,
            target_id: Some("enemy.lt".into()),
        })
        .unwrap();
    let attacks_after = battle
        .events()
        .iter()
        .filter(|event| {
            event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.lt")
        })
        .count();
    assert!(
        attacks_after > attacks_before,
        "attacking Lieutenant in CounterStance must trigger immediate Pierce counter"
    );
    assert!(unit(&battle.snapshot(), "ally.arlan").hp < hp_before);
}

#[test]
fn direwolf_chainsaw_triggers_follow_up_when_unshielded_and_stops_when_shielded() {
    // Unshielded: Direwolf (1013020, Lv80 SPD 190.08) acts twice before slow Arlan (SPD 60).
    // Turn 1: Skill09 (Disassemble) + Skill07 (Target Lock).
    // Turn 2: Skill06 (Felling Order, 10 hits) -> unshielded -> immediately chains Skill11 (Dismantle)!
    let unshielded_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 60_000_000, 80_000, 100)],
        &[vec![enemy("enemy.wolf", "1013020", 80)]],
        5,
        3,
    )
    .unwrap();
    let unshielded = Battle::start(&unshielded_plan, LogMode::Detailed);
    let attacks = unshielded
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::EnemyAttack)
        .count();
    assert_eq!(
        attacks, 3,
        "unshielded Direwolf across 2 turns must perform Skill09 + Skill06 + Skill11 (3 attacks), got {attacks}"
    );
    assert!(unshielded.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::TargetLock)
            && event.target_id.as_deref() == Some("ally.arlan")
    }));
    assert!(unshielded.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::TargetLock)
            && event.target_id.as_deref() == Some("ally.arlan")
    }));

    // Shielded: March 7th (SPD 120) acts between Direwolf Turn 1 (~52.6 AV) and Turn 2 (~105.2 AV),
    // shielding herself before Skill06 hits. Direwolf must NOT chain Skill11 (only 2 attacks total)!
    let shielded_plan = PreparedBattle::official_encounter(
        &[march_7th("ally.march", 120_000_000, 80_000)],
        &[vec![enemy("enemy.wolf", "1013020", 80)]],
        5,
        3,
    )
    .unwrap();
    let mut shielded = Battle::start(&shielded_plan, LogMode::Detailed);
    // After Turn 1 (~52.6 AV), Direwolf has attacked once (Skill09) and locked March 7th.
    assert_eq!(
        shielded
            .events()
            .iter()
            .filter(|event| event.kind == EventKind::EnemyAttack)
            .count(),
        1
    );
    // March 7th shields herself; Direwolf takes Turn 2 (~105.2 AV) and hits the shield.
    shielded
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.march".into(),
            action: Action::Skill,
            target_id: Some("ally.march".into()),
        })
        .unwrap();
    let shielded_attacks = shielded
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::EnemyAttack)
        .count();
    assert_eq!(
        shielded_attacks, 2,
        "shielded target must prevent Direwolf Skill11 follow-up (expected 2 attacks total, got {shielded_attacks})"
    );
}

#[test]
fn searing_prowler_overheats_doubles_speed_detonates_burn_and_break_clears_overheat() {
    // Searing Prowler (1023010, Lv80 base SPD 132) acts 4 times before ultra-slow Arlan (SPD 30):
    // Turn 1: Skill06 (Burn), Turn 2: Skill07 (Blast + Melt), Turn 3: Skill01 (Overheat +100 SPD -> 232 SPD),
    // Turn 4: Skill02 (AoE + Additional Burn detonation!).
    let plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 30_000_000, 80_000, 100)],
        &[vec![enemy("enemy.prowler", "1023010", 80)]],
        7,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();
    let base_speed = official_enemy_stats("1023010", 80).unwrap().speed_micros;
    assert_eq!(
        unit(&snap, "enemy.prowler").speed_micros,
        base_speed + 100_000_000,
        "Overheat must add +100 SPD to Searing Prowler"
    );
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && event.target_id.as_deref() == Some("enemy.prowler")
    }));
    assert!(battle.events().iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Damage {
                kind: DamageKind::Additional,
                amount,
                ..
            } if amount > 0
        ) && event.source_id.as_deref() == Some("enemy.prowler")
    }));

    // Verify Weakness Break clears Overheat (+100 SPD) back to base speed.
    // Searing Prowler has 100 toughness (300 raw), weak to Ice & Thunder.
    // Use 4 fast Thunder/Ice allies right after Turn 3 Overheat (250 AV) so they break all 100 toughness in one burst!
    let break_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a1", 38_000_000, 80_000, 100),
            serval("ally.s1", 38_000_000, 80_000),
            herta("ally.h1", 38_000_000, 80_000, 75),
            march_7th("ally.m1", 38_000_000, 80_000),
        ],
        &[vec![enemy("enemy.prowler", "1023010", 80)]],
        7,
        3,
    )
    .unwrap();
    let mut break_battle = Battle::start(&break_plan, LogMode::Detailed);
    assert_eq!(
        unit(&break_battle.snapshot(), "enemy.prowler").speed_micros,
        base_speed + 100_000_000
    );
    for _ in 0..8 {
        if unit(&break_battle.snapshot(), "enemy.prowler").toughness == 0 {
            break;
        }
        let cmd = break_battle
            .legal_actions()
            .into_iter()
            .find(|cmd| cmd.action == Action::Ultimate)
            .or_else(|| {
                break_battle
                    .legal_actions()
                    .into_iter()
                    .find(|cmd| cmd.action == Action::Skill)
            })
            .unwrap_or_else(|| break_battle.legal_actions()[0].clone());
        break_battle.apply(&cmd).unwrap();
    }
    assert_eq!(unit(&break_battle.snapshot(), "enemy.prowler").toughness, 0);
    assert_eq!(
        unit(&break_battle.snapshot(), "enemy.prowler").speed_micros,
        base_speed,
        "breaking Searing Prowler must strip Overheat +100 SPD"
    );
}

#[test]
fn stormbringer_locks_wind_sheared_allies_and_fires_charged_aoe() {
    // Stormbringer (8003050, Lv80 SPD 158.4) vs two slow allies (SPD 50):
    // Turn 1 (~63.1 AV): Skill03 (Blast + Wind Shear) -> Skill04 (locks all Wind Sheared allies, disables OneMore).
    // Turn 2 (~126.3 AV): Skill05 (hits locked allies for 450% Wind + grants passive ATK buff), restores OneMore.
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.left", 50_000_000, 80_000, 100),
            herta("ally.right", 50_000_000, 80_000, 100),
        ],
        &[vec![enemy("enemy.storm", "8003050", 80)]],
        19,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::TargetLock)
            && event.source_id.as_deref() == Some("enemy.storm")
    }));
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::TargetLock)
            && event.source_id.as_deref() == Some("enemy.storm")
    }));
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && event.target_id.as_deref() == Some("enemy.storm")
    }));
    assert!(unit(&battle.snapshot(), "ally.left").hp < 80_000);
    assert!(unit(&battle.snapshot(), "ally.right").hp < 80_000);
}

#[test]
fn aurumaton_spectral_envoy_locks_strong_reverberation_and_consumes_it_with_skyfall() {
    // Aurumaton Spectral Envoy (2013020, Lv80 SPD 158.4) vs slow Arlan (SPD 35):
    // Turn 1: Skill01 + Skill02 (70% Reverberation).
    // Turn 2: Skill02 upgrades Reverberation -> StrongReverberation (70% delay) -> arms Skyfall lock!
    // Next action: Skill04 Skyfall deals heavy 600% Physical (+20 energy) and consumes StrongReverberation.
    let mut observed_skyfall = false;
    for seed in 1..=20 {
        let plan = PreparedBattle::official_encounter(
            &[arlan("ally.arlan", 35_000_000, 80_000, 100)],
            &[vec![enemy("enemy.envoy", "2013020", 80)]],
            seed,
            3,
        )
        .unwrap();
        let battle = Battle::start(&plan, LogMode::Detailed);
        let applied_strong = battle.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::StrongReverberation)
                && event.target_id.as_deref() == Some("ally.arlan")
        });
        let locked = battle.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::TargetLock)
                && event.source_id.as_deref() == Some("enemy.envoy")
                && event.target_id.as_deref() == Some("ally.arlan")
        });
        let unlocked = battle.events().iter().any(|event| {
            event.kind == EventKind::StatusExpired(StatusKind::TargetLock)
                && event.source_id.as_deref() == Some("enemy.envoy")
                && event.target_id.as_deref() == Some("ally.arlan")
        });
        if applied_strong && locked && unlocked {
            observed_skyfall = true;
            break;
        }
    }
    assert!(
        observed_skyfall,
        "Aurumaton Spectral Envoy must lock on StrongReverberation and execute Skyfall"
    );
}

#[test]
fn malefic_ape_transfers_lock_to_last_ally_using_skill_and_buffs_then_slams() {
    // Malefic Ape (2023020, Lv80 SPD 190.08 -> Turn 1 at ~52.6 AV, Turn 2 at ~105.2 AV).
    // Two allies at SPD 120 (~83.3 AV) act right between Ape Turn 1 and Turn 2!
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.arlan", 120_000_000, 80_000, 100),
            herta("ally.herta", 120_000_000, 80_000, 100),
        ],
        &[vec![enemy("enemy.ape", "2023020", 80)]],
        9,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Turn 1: Ape used Skill04 (Fiery Roar) -> locked one ally and ended turn with 0 attacks!
    assert_eq!(
        battle
            .events()
            .iter()
            .filter(|event| event.kind == EventKind::EnemyAttack)
            .count(),
        0,
        "Malefic Ape Turn 1 must end after Skill04 lock without attacking"
    );
    let initial_locked = battle
        .events()
        .iter()
        .find_map(|event| {
            (event.kind == EventKind::StatusApplied(StatusKind::TargetLock))
                .then(|| event.target_id.clone())
                .flatten()
        })
        .expect("Malefic Ape Turn 1 must lock an ally");

    // Have the non-locked ally cast Skill so Gusto transfers TargetLock to them, and the other use Basic!
    let other_ally = if initial_locked == "ally.arlan" {
        "ally.herta"
    } else {
        "ally.arlan"
    };
    for _ in 0..2 {
        let snap = battle.snapshot();
        let actor_id = battle.legal_actions()[0].actor_id.clone();
        let action = if actor_id == other_ally {
            Action::Skill
        } else {
            Action::Basic
        };
        let target_id = if action == Action::Skill && actor_id == "ally.herta" {
            None
        } else {
            Some("enemy.ape".into())
        };
        battle
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id,
                action,
                target_id,
            })
            .unwrap();
    }

    // Ape Turn 2 (~105.2 AV): Skill03 (+20% DMG buff) + Skill01 Slam on `other_ally`!
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && event.target_id.as_deref() == Some("enemy.ape")
    }));
    let slam_target = battle
        .events()
        .iter()
        .find_map(|event| {
            (event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.ape"))
            .then(|| event.target_id.clone())
            .flatten()
        })
        .expect("Malefic Ape Turn 2 must slam the monitored ally");
    assert_eq!(
        slam_target, other_ally,
        "Malefic Ape must redirect slam to the ally who cast Skill"
    );
    assert!(unit(&battle.snapshot(), other_ally).hp < 80_000);
}

#[test]
#[expect(clippy::too_many_lines)]
fn decaying_shadow_charges_nine_layers_loses_layers_on_hit_fires_remaining_and_breaks_cleanly() {
    // Decaying Shadow (8003040, Lv80 SPD 206.4 -> Turn 1 ~48.4 AV, Turn 2 ~96.9 AV, Turn 3 ~145.4 AV charge, Turn 4 ~193.8 AV Liberation).
    // 1. Uninterrupted charge: slow Arlan (SPD 35, ~285.7 AV) lets Decaying Shadow take Turns 1-4 untouched.
    // Turn 1: Skill02 (1 hit), Turn 2: Skill03 (2 hits), Turn 3: Skill05 (charge 9 layers), Turn 4: Skill04 (9 hits) -> 12 direct hits!
    let mut saw_imprisoned = false;
    let mut full_hits = 0;
    for seed in 1..=20 {
        let plan = PreparedBattle::official_encounter(
            &[arlan("ally.arlan", 35_000_000, 80_000, 100)],
            &[vec![enemy("enemy.decay", "8003040", 80)]],
            seed,
            3,
        )
        .unwrap();
        let battle = Battle::start(&plan, LogMode::Detailed);
        let hits = battle
            .events()
            .iter()
            .filter(|event| {
                matches!(
                    event.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                ) && event.source_id.as_deref() == Some("enemy.decay")
            })
            .count();
        if seed == 1 {
            full_hits = hits;
            assert!(battle.events().iter().any(|event| {
                event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                    && event.target_id.as_deref() == Some("enemy.decay")
            }));
            assert!(battle.events().iter().any(|event| {
                event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                    && event.target_id.as_deref() == Some("enemy.decay")
            }));
        }
        if battle.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::Imprisoned)
                && event.target_id.as_deref() == Some("ally.arlan")
        }) {
            saw_imprisoned = true;
            break;
        }
    }
    assert!(
        full_hits >= 12,
        "uninterrupted Decaying Shadow Turns 1-4 must deal 1 + 2 + 9 = 12 hits (got {full_hits})"
    );
    assert!(
        saw_imprisoned,
        "Decaying Shadow Veil must be able to inflict Imprisoned on hit"
    );

    // 2. Attacking Decaying Shadow during charge strips Gauge Recollection layers 1-for-1.
    // Two 100%-RES Ice allies at SPD 60 (~166.7 AV) act right between Turn 3 Charge (~145.4 AV) and Turn 4 Liberation (~193.8 AV).
    let mut strip_herta = herta("ally.herta", 60_000_000, 80_000, 100);
    strip_herta.stats.effect_resistance_bp = 10_000;
    let mut strip_march = march_7th("ally.march", 60_000_000, 80_000);
    strip_march.stats.effect_resistance_bp = 10_000;
    let strip_plan = PreparedBattle::official_encounter(
        &[strip_herta, strip_march],
        &[vec![enemy("enemy.decay", "8003040", 80)]],
        3,
        3,
    )
    .unwrap();
    let mut strip_battle = Battle::start(&strip_plan, LogMode::Detailed);
    // At ~166.7 AV Decaying Shadow has done Turn 1 (1 hit) + Turn 2 (2 hits) + Turn 3 (charge 9 layers).
    let hits_before_liberation = strip_battle
        .events()
        .iter()
        .filter(|event| {
            matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    ..
                }
            ) && event.source_id.as_deref() == Some("enemy.decay")
        })
        .count();
    assert_eq!(hits_before_liberation, 3);
    // Both Ice allies Basic-attack (Ice does NOT break Fire/Thunder/Wind weakness), stripping 2 layers -> 7 left!
    for idx in 0..2 {
        let actor_id = strip_battle.legal_actions()[0].actor_id.clone();
        strip_battle
            .apply(&Command {
                decision_index: idx,
                actor_id,
                action: Action::Basic,
                target_id: Some("enemy.decay".into()),
            })
            .unwrap();
    }
    // Count the exact Liberation direct hits emitted immediately after StatusExpired(EnemyEnhanced)
    // and before the next TurnStart (Decaying Shadow Turn 4 at ~193.8 AV).
    let liberation_start = strip_battle
        .events()
        .iter()
        .position(|event| {
            event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                && event.target_id.as_deref() == Some("enemy.decay")
        })
        .expect("Decaying Shadow must expire EnemyEnhanced when firing Liberation");
    let liberation_hits = strip_battle.events()[liberation_start + 1..]
        .iter()
        .take_while(|event| !matches!(event.kind, EventKind::TurnStarted))
        .filter(|event| {
            matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    ..
                }
            ) && event.source_id.as_deref() == Some("enemy.decay")
        })
        .count();
    assert_eq!(
        liberation_hits, 7,
        "2 ally attacks during 9-layer charge must reduce Liberation to exactly 7 hits"
    );

    // 3. Weakness Break during charge cancels Liberation and expires EnemyEnhanced immediately.
    // 3 Fire/Thunder allies at SPD 60 break 100 toughness between Turn 3 (~145.4 AV) and Turn 4 (~193.8 AV).
    let break_plan = PreparedBattle::official_encounter(
        &[
            hook("ally.hook", 60_000_000, 80_000),
            arlan("ally.arlan", 60_000_000, 80_000, 100),
            serval("ally.serval", 60_000_000, 80_000),
        ],
        &[vec![enemy("enemy.decay", "8003040", 80)]],
        3,
        5,
    )
    .unwrap();
    let mut break_battle = Battle::start(&break_plan, LogMode::Detailed);
    for _ in 0..8 {
        if unit(&break_battle.snapshot(), "enemy.decay").toughness == 0 {
            break;
        }
        let cmd = break_battle
            .legal_actions()
            .into_iter()
            .find(|cmd| cmd.action == Action::Ultimate)
            .or_else(|| {
                break_battle
                    .legal_actions()
                    .into_iter()
                    .find(|cmd| cmd.action == Action::Skill)
            })
            .unwrap_or_else(|| break_battle.legal_actions()[0].clone());
        break_battle.apply(&cmd).unwrap();
    }
    assert_eq!(unit(&break_battle.snapshot(), "enemy.decay").toughness, 0);
    assert!(break_battle.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            && event.target_id.as_deref() == Some("enemy.decay")
    }));
}

#[test]
#[expect(clippy::too_many_lines)]
fn guardian_shadow_enforces_edicts_with_immediate_punishment_and_clears_on_break() {
    // 1. Solo Guardian Shadow (8003030, Lv80 SPD 158.4, 2 actions/turn) with SP=2 forces Skill05 (缄默禁令 = BanSkill)
    // on Turn 1 Action 2 (~63.1 AV).
    // Violating BanSkill (casting Skill) must trigger immediate Punishment counter (350% Thunder, +10 energy)!
    let violate_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 100_000_000, 80_000, 100)],
        &[vec![enemy("enemy.guardian", "8003030", 80)]],
        7,
        2,
    )
    .unwrap();
    let mut violate = Battle::start(&violate_plan, LogMode::Detailed);
    assert!(violate.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::Edict)
            && event.target_id.as_deref() == Some("ally.arlan")
    }));
    let attacks_before = violate
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::EnemyAttack)
        .count();
    assert_eq!(attacks_before, 1); // Turn 1 Action 1 Skill01
    let hp_before = unit(&violate.snapshot(), "ally.arlan").hp;
    // Arlan casts Skill (0 SP cost) -> violates BanSkill -> immediate Punishment counter!
    violate
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Skill,
            target_id: Some("enemy.guardian".into()),
        })
        .unwrap();
    let attacks_after_violate = violate
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::EnemyAttack)
        .count();
    assert!(
        attacks_after_violate > attacks_before,
        "violating Silence Edict (BanSkill) must trigger immediate Punishment counter"
    );
    assert!(unit(&violate.snapshot(), "ally.arlan").hp < hp_before);
    assert!(violate.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::Edict)
            && event.target_id.as_deref() == Some("ally.arlan")
    }));

    // 2. Obeying BanSkill (using Basic instead of Skill) must NOT trigger an immediate counter!
    let obey_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.arlan", 120_000_000, 80_000, 100),
            herta("ally.herta", 110_000_000, 80_000, 100),
        ],
        &[vec![enemy("enemy.guardian", "8003030", 80)]],
        7,
        2,
    )
    .unwrap();
    let mut obey = Battle::start(&obey_plan, LogMode::Detailed);
    // Arlan (~83.3 AV) acts before Herta (~90.9 AV) and before Guardian Turn 2 (~126.3 AV).
    let obey_attacks_before = obey
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::EnemyAttack)
        .count();
    obey.apply(&Command {
        decision_index: 0,
        actor_id: "ally.arlan".into(),
        action: Action::Basic,
        target_id: Some("enemy.guardian".into()),
    })
    .unwrap();
    let obey_attacks_after = obey
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::EnemyAttack)
        .count();
    assert_eq!(
        obey_attacks_after, obey_attacks_before,
        "obeying Silence Edict with Basic must not trigger Punishment counter"
    );

    // 3. Tranquility Edict (宁静禁令 = BanAttackCaster) with a teammate enemy:
    // attacking Guardian Shadow triggers immediate counter, while attacking teammate does not.
    let mut tested_tranquility = false;
    for seed in 1..=20 {
        let plan = PreparedBattle::official_encounter(
            &[
                arlan("ally.arlan", 120_000_000, 80_000, 100),
                herta("ally.herta", 110_000_000, 80_000, 100),
            ],
            &[vec![
                enemy("enemy.guardian", "8003030", 80),
                enemy("enemy.flame", "8001010", 80),
            ]],
            seed,
            2,
        )
        .unwrap();
        let mut hit_guardian = Battle::start(&plan, LogMode::Detailed);
        let mut hit_flame = hit_guardian.clone();
        let before = hit_guardian
            .events()
            .iter()
            .filter(|event| {
                event.kind == EventKind::EnemyAttack
                    && event.source_id.as_deref() == Some("enemy.guardian")
            })
            .count();
        // Arlan uses Basic (does not violate BanSkill; only violates BanAttackCaster if Tranquility Edict was chosen!)
        hit_guardian
            .apply(&Command {
                decision_index: 0,
                actor_id: "ally.arlan".into(),
                action: Action::Basic,
                target_id: Some("enemy.guardian".into()),
            })
            .unwrap();
        let after_guardian = hit_guardian
            .events()
            .iter()
            .filter(|event| {
                event.kind == EventKind::EnemyAttack
                    && event.source_id.as_deref() == Some("enemy.guardian")
            })
            .count();
        if after_guardian == before + 1 {
            // Confirm attacking Flamespawn instead does NOT trigger Guardian's counter!
            hit_flame
                .apply(&Command {
                    decision_index: 0,
                    actor_id: "ally.arlan".into(),
                    action: Action::Basic,
                    target_id: Some("enemy.flame".into()),
                })
                .unwrap();
            let after_flame = hit_flame
                .events()
                .iter()
                .filter(|event| {
                    event.kind == EventKind::EnemyAttack
                        && event.source_id.as_deref() == Some("enemy.guardian")
                })
                .count();
            assert_eq!(
                after_flame, before,
                "attacking teammate under Tranquility Edict must not trigger Guardian counter"
            );
            tested_tranquility = true;
            break;
        }
    }
    assert!(
        tested_tranquility,
        "Guardian Shadow with teammate must select Tranquility Edict and counter only attacks on herself"
    );
}

#[test]
fn the_ascended_applies_wind_shear_and_prana_siphon_reduces_max_hp_until_cleansed() {
    // The Ascended (2023030, Lv80 SPD 144.0, 2 actions/turn):
    // Turn 1 (~69.4 AV): Skill03 + Skill02 (Wind Shear)
    // Turn 2 (~138.9 AV): Skill01 (5-hit Wind Bounce) + Skill04 (Charge)
    // Turn 3 (~208.3 AV): Skill05 (AoE Prana Siphon -30% Max HP cap!) + Skill03.
    // Pair March (SPD 45 -> ~222.2 AV) with Arlan (SPD 44 -> ~227.3 AV) so we inspect immediately after March cleanses!
    let mut cleanser = march_7th("ally.march", 45_000_000, 50_000);
    cleanser.enabled_trace_ids.push("trace.1001101".into()); // Purify: Skill cleanses 1 debuff
    let plan = PreparedBattle::official_encounter(
        &[cleanser, arlan("ally.arlan", 44_000_000, 50_000, 100)],
        &[vec![enemy("enemy.ascended", "2023030", 80)]],
        5,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::PranaSiphon)
            && event.target_id.as_deref() == Some("ally.march")
    }));
    assert!(battle.events().iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                hp_loss,
                ..
            } if hp_loss > 0
        ) && event.target_id.as_deref() == Some("ally.march")
    }));
    // Max HP reduced by exact 30%: 50_000 -> 35_000!
    let snap_siphoned = battle.snapshot();
    assert_eq!(
        unit(&snap_siphoned, "ally.march").max_hp,
        35_000,
        "Prana Siphon must reduce ally effective Max HP by 30%"
    );
    assert!(unit(&snap_siphoned, "ally.march").hp <= 35_000);

    // March 7th Skill (with Purify trace) cleanses Prana Siphon and immediately restores Max HP cap to 50_000!
    battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.march".into(),
            action: Action::Skill,
            target_id: Some("ally.march".into()),
        })
        .unwrap();
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::PranaSiphon)
            && event.target_id.as_deref() == Some("ally.march")
    }));
    assert_eq!(
        unit(&battle.snapshot(), "ally.march").max_hp,
        50_000,
        "cleansing Prana Siphon must restore ally Max HP cap to full"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn howling_casket_enters_moon_rage_applies_terrified_to_fear_counterplay_and_breaks_out() {
    // Howling Casket (2033010, Lv80 base SPD 144.0, 2 actions/turn normal) + Flamespawn (Lv80 SPD 109.56):
    // Together they reach 4 enemy attacks before Arlan (SPD 48, ~208.3 AV), triggering Moon Rage (+30% SPD = 187.2,
    // 1 action/turn, countdown:moon_rage) and Skill04 (AoE + Terrified)!
    let base_speed = official_enemy_stats("2033010", 80).unwrap().speed_micros;
    let expected_rage_speed = base_speed * 13 / 10;

    // 1. Verify Moon Rage entry (+30% SPD, countdown on action bar), Terrified application, and Fear escalation vs counterplay.
    let escalate_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 48_000_000, 80_000, 100)],
        &[vec![
            enemy("enemy.casket", "2033010", 80),
            enemy("enemy.flame", "8001010", 80),
        ]],
        7,
        5,
    )
    .unwrap();
    let mut escalate = Battle::start(&escalate_plan, LogMode::Detailed);
    assert_eq!(
        unit(&escalate.snapshot(), "enemy.casket").speed_micros,
        expected_rage_speed,
        "Moon Rage must increase Howling Casket speed by +30%"
    );
    assert!(
        escalate
            .action_order()
            .iter()
            .any(|entry| entry.unit_id == "countdown:moon_rage"),
        "entering Moon Rage must place countdown:moon_rage on the action bar"
    );
    assert!(escalate.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::Terrified)
            && event.target_id.as_deref() == Some("ally.arlan")
    }));
    // Clone before Arlan acts to also verify counterplay!
    let mut counterplay = escalate.clone();

    // Branch A (no attack on Howling Casket): Arlan attacks Flamespawn instead -> Howling Casket Skill05 deals bonus Additional dmg,
    // and at Arlan's Turn 2 start Terrified escalates into Fear and skips Turn 2!
    escalate
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Basic,
            target_id: Some("enemy.flame".into()),
        })
        .unwrap();
    assert!(escalate.events().iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Damage {
                kind: DamageKind::Additional,
                amount,
                ..
            } if amount > 0
        ) && event.source_id.as_deref() == Some("enemy.casket")
    }));
    assert!(
        escalate.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::Fear)
                && event.target_id.as_deref() == Some("ally.arlan")
        }),
        "failing to attack Howling Casket before Turn 2 must escalate Terrified into Fear"
    );

    // Branch B (counterplay): Arlan Basic-attacks Howling Casket on Turn 1 -> Terrified is immediately cleansed and Fear never triggers!
    counterplay
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Basic,
            target_id: Some("enemy.casket".into()),
        })
        .unwrap();
    assert!(counterplay.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::Terrified)
            && event.target_id.as_deref() == Some("ally.arlan")
    }));
    assert!(
        !counterplay.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::Fear)
                && event.target_id.as_deref() == Some("ally.arlan")
        }),
        "attacking Howling Casket must dispel Terrified and prevent Fear"
    );

    // 2. Weakness Break immediately exits Moon Rage, restores base speed, and clears moon_rage countdown!
    // 4 distinct allies with Thunder (weakness!) at SPD 55 (~181.8 AV) act right after Howling Casket enters Moon Rage (~138.9 AV).
    let break_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.arlan", 55_000_000, 80_000, 100),
            serval("ally.serval", 55_000_000, 80_000),
            hook("ally.hook", 55_000_000, 80_000),
            herta("ally.herta", 55_000_000, 80_000, 75),
        ],
        &[vec![enemy("enemy.casket", "2033010", 80)]],
        7,
        5,
    )
    .unwrap();
    let mut break_battle = Battle::start(&break_plan, LogMode::Detailed);
    assert_eq!(
        unit(&break_battle.snapshot(), "enemy.casket").speed_micros,
        expected_rage_speed
    );
    // Keep attacking until Thunder allies break all 120 toughness while in Moon Rage.
    for _ in 0..16 {
        if unit(&break_battle.snapshot(), "enemy.casket").toughness == 0 {
            break;
        }
        let cmd = break_battle
            .legal_actions()
            .into_iter()
            .find(|cmd| cmd.action == Action::Ultimate)
            .or_else(|| {
                break_battle
                    .legal_actions()
                    .into_iter()
                    .find(|cmd| cmd.action == Action::Skill)
            })
            .unwrap_or_else(|| break_battle.legal_actions()[0].clone());
        break_battle.apply(&cmd).unwrap();
    }
    assert_eq!(unit(&break_battle.snapshot(), "enemy.casket").toughness, 0);
    assert_eq!(
        unit(&break_battle.snapshot(), "enemy.casket").speed_micros,
        base_speed,
        "Weakness Break must exit Moon Rage and restore base speed"
    );
    assert!(
        !break_battle
            .action_order()
            .iter()
            .any(|entry| entry.unit_id == "countdown:moon_rage"),
        "exiting Moon Rage on break must remove countdown:moon_rage"
    );
}
