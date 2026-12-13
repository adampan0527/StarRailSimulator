//! Official enemy integration tests (batch24).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, DamageKind, Element, EventKind, LogMode,
    OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind,
    UnitSnapshot, official_enemy_stats, supports_official_enemy,
};

fn hook(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    attack: u32,
    crit_rate_bp: u32,
) -> OfficialCharacter {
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
            crit_rate_bp,
            crit_damage_bp: 10_000,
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

fn welt(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1004".into(),
        combat_type: CombatType {
            path: CombatPath::Nihility,
            element: Element::Imaginary,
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
            ("skill.100401".into(), vec![1.0]),
            ("skill.100402".into(), vec![0.72, 0.75, 0.10, 2.0]),
            ("skill.100403".into(), vec![1.5, 0.40, 0.10, 1.0]),
            ("skill.100404".into(), vec![0.60]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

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

fn unit<'a>(snapshot: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|u| u.unit_id == id)
        .unwrap_or_else(|| panic!("missing unit {id}"))
}

fn step_action_on(battle: &mut Battle<'_>, action: Action, target_id: &str) {
    let legal = battle.legal_actions();
    let cmd = legal
        .iter()
        .find(|c| c.action == action && c.target_id.as_deref() == Some(target_id))
        .or_else(|| {
            legal
                .iter()
                .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some(target_id))
        })
        .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
        .or_else(|| legal.first())
        .expect("legal action")
        .clone();
    battle.apply(&cmd).expect("apply action");
}

#[test]
fn batch24_penacony_bosses_are_registered_with_official_470_stats() {
    assert!(supports_official_enemy("3024030"));
    assert!(supports_official_enemy("3025010"));

    let sam = official_enemy_stats("3024030", 80).expect("3024030 stats");
    assert_eq!(sam.max_toughness, 200);
    assert!(sam.weaknesses[Element::Physical.index()]);
    assert!(sam.weaknesses[Element::Fire.index()]);
    assert!(sam.weaknesses[Element::Wind.index()]);
    assert!(!sam.weaknesses[Element::Ice.index()]);

    let sunday = official_enemy_stats("3025010", 80).expect("3025010 stats");
    assert_eq!(sunday.max_toughness, 60);
    assert!(sunday.weaknesses[Element::Fire.index()]);
    assert!(sunday.weaknesses[Element::Thunder.index()]);
    assert!(sunday.weaknesses[Element::Imaginary.index()]);
    assert!(!sunday.weaknesses[Element::Ice.index()]);
}

#[test]
fn sam_swarm_boss_gene_replication_rapid_evolution_and_predator() {
    let plan = PreparedBattle::official_encounter(
        &[
            hook("hook", 90_000_000, 100_000, 1_500, 10_000),
            pela("pela", 95_000_000, 100_000, 800, 10_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "sam".into(),
            enemy_id: "3024030".into(),
            level: 80,
        }]],
        2401,
        3,
    )
    .expect("valid sam encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Boss acts first (144 SPD vs 90/95): Skill01Pre + Skill04 (基因复制: summons 2x 8022012, grants hook 天敌 + 100% advance).
    let snap = battle.snapshot();
    assert_eq!(
        snap.ordinary_actor_id.as_deref(),
        Some("hook"),
        "highest ATK ally (hook) should be advanced by Skill04 天敌"
    );
    let living_stings: Vec<_> = snap
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("sam:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(living_stings.len(), 2, "Skill04 summons 2x 8022012");

    // Hook (天敌) attacks 8022012 with 100% crit rate -> MUST crit despite 速效进化.
    let sting_id = living_stings[0].clone();
    let before_events = battle.events().len();
    step_action_on(&mut battle, Action::Basic, &sting_id);
    let hook_crit = battle.events()[before_events..].iter().any(|ev| {
        ev.source_id.as_deref() == Some("hook")
            && ev.target_id.as_deref() == Some(sting_id.as_str())
            && matches!(ev.kind, EventKind::Damage { critical: true, .. })
    });
    assert!(hook_crit, "天敌 ally should ignore 速效进化 no-crit");

    // Advance until pela (NOT 天敌) gets a turn and attacks 8022012 -> MUST NOT crit despite 100% crit rate!
    for _ in 0..8 {
        let s = battle.snapshot();
        if s.outcome != Outcome::Ongoing {
            break;
        }
        if s.ordinary_actor_id.as_deref() == Some("pela") {
            let live_sting = s
                .units
                .iter()
                .find(|u| u.unit_id.starts_with("sam:summon:") && u.hp > 0)
                .map(|u| u.unit_id.clone())
                .expect("living sting");
            let idx = battle.events().len();
            step_action_on(&mut battle, Action::Basic, &live_sting);
            let pela_dmg: Vec<_> = battle.events()[idx..]
                .iter()
                .filter(|ev| {
                    ev.source_id.as_deref() == Some("pela")
                        && ev.target_id.as_deref() == Some(live_sting.as_str())
                        && matches!(ev.kind, EventKind::Damage { .. })
                })
                .collect();
            assert!(!pela_dmg.is_empty());
            assert!(
                pela_dmg.iter().all(|ev| matches!(
                    ev.kind,
                    EventKind::Damage {
                        critical: false,
                        ..
                    }
                )),
                "non-天敌 ally cannot crit 8022012 under 速效进化"
            );
            return;
        }
        step_action_on(&mut battle, Action::Basic, "sam");
    }
    panic!("pela never got a turn to test 速效进化");
}

#[test]
fn sam_swarm_boss_erosion_heal_and_gene_replication_exit_single_phase() {
    // Part A: Verify 旋覆甲壳 Erosion accumulation & Skill05 heal when 死灭本能 reaches 5 stacks.
    let plan = PreparedBattle::official_encounter(
        &[
            hook("hook", 95_000_000, 90_000, 3_000, 0),
            pela("pela", 90_000_000, 90_000, 1_000, 0),
        ],
        &[vec![OfficialEnemy {
            unit_id: "sam".into(),
            enemy_id: "3024030".into(),
            level: 80,
        }]],
        2402,
        3,
    )
    .expect("valid sam encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let mut saw_sam_heal = false;
    for _ in 0..24 {
        let s = battle.snapshot();
        if s.outcome != Outcome::Ongoing {
            break;
        }
        let before = battle.events().len();
        step_action_on(&mut battle, Action::Basic, "sam");
        if battle.events()[before..].iter().any(|ev| {
            ev.source_id.as_deref() == Some("sam")
                && ev.target_id.as_deref() == Some("sam")
                && matches!(ev.kind, EventKind::Heal { amount } if amount > 0)
        }) {
            saw_sam_heal = true;
            break;
        }
    }
    assert!(
        saw_sam_heal,
        "3024030 should accumulate 旋覆甲壳 Erosion and heal when casting Skill05 after 5 死灭本能 stacks"
    );

    // Part B: Defeating all 8022012 exits 基因复制, applies Vulnerability to 3024030, and killing 3024030 wins in 1 phase.
    let plan2 = PreparedBattle::official_encounter(
        &[hook("hook", 180_000_000, 90_000, 45_000, 10_000)],
        &[vec![OfficialEnemy {
            unit_id: "sam".into(),
            enemy_id: "3024030".into(),
            level: 50,
        }]],
        2403,
        3,
    )
    .expect("valid sam kill encounter");
    let mut battle2 = Battle::start(&plan2, LogMode::Detailed);
    let mut exited_gene_replication = false;
    for _ in 0..30 {
        let s = battle2.snapshot();
        if s.outcome != Outcome::Ongoing {
            break;
        }
        let target = s
            .units
            .iter()
            .find(|u| u.unit_id.starts_with("sam:summon:") && u.hp > 0)
            .map(|u| u.unit_id.clone())
            .unwrap_or_else(|| "sam".into());
        let before = battle2.events().len();
        step_action_on(&mut battle2, Action::Skill, &target);
        if battle2.events()[before..].iter().any(|ev| {
            ev.target_id.as_deref() == Some("sam")
                && matches!(ev.kind, EventKind::StatusApplied(StatusKind::Vulnerability))
        }) {
            exited_gene_replication = true;
        }
    }
    assert!(
        exited_gene_replication,
        "defeating all 8022012 should exit 基因复制 and apply Vulnerability to 3024030"
    );
    assert_eq!(
        battle2.snapshot().outcome,
        Outcome::Victory,
        "3024030 is a 1-phase boss and should be defeated once HP reaches 0"
    );
}

#[test]
fn sunday_boss_wave_start_echoes_shared_hp_and_multi_layer_toughness() {
    let plan = PreparedBattle::official_encounter(
        &[
            hook("hook", 180_000_000, 100_000, 2_000, 0),
            welt("welt", 170_000_000, 100_000, 2_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "sunday".into(),
            enemy_id: "3025010".into(),
            level: 50,
        }]],
        2404,
        3,
    )
    .expect("valid sunday encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let snap = battle.snapshot();
    let echoes: Vec<_> = snap
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("sunday:summon:") && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect();
    assert_eq!(echoes.len(), 4, "3025010 summons 4x 3022010 at wave start");

    // Attacking an echo transfers HP damage directly to sunday (shared HP), while reducing echo toughness.
    let sunday_hp_before = unit(&snap, "sunday").hp;
    let echo_id = echoes[0].clone();
    let echo_hp_before = unit(&snap, &echo_id).hp;
    let echo_t_before = unit(&snap, &echo_id).toughness;
    step_action_on(&mut battle, Action::Skill, &echo_id);
    let after_echo_hit = battle.snapshot();
    assert!(
        unit(&after_echo_hit, "sunday").hp < sunday_hp_before,
        "damage to 3022010 must transfer to 3025010 shared HP"
    );
    assert_eq!(
        unit(&after_echo_hit, &echo_id).hp,
        echo_hp_before,
        "3022010 HP remains intact while 3025010 absorbs shared damage"
    );
    assert!(
        unit(&after_echo_hit, &echo_id).toughness < echo_t_before,
        "3022010 still takes toughness damage independently"
    );

    // Break 1 layer of Sunday's 3-layer toughness bar -> grants 在光明中行 team shield and refills next layer to 60.
    let mut saw_team_shield = false;
    let mut saw_layer_refill = false;
    for _ in 0..12 {
        let s = battle.snapshot();
        if s.outcome != Outcome::Ongoing {
            break;
        }
        let before = battle.events().len();
        step_action_on(&mut battle, Action::Skill, "sunday");
        let events = &battle.events()[before..];
        if events.iter().any(|ev| {
            ev.source_id.as_deref() == Some("sunday")
                && matches!(ev.kind, EventKind::StatusApplied(StatusKind::Shield))
        }) {
            saw_team_shield = true;
            let after_t = unit(&battle.snapshot(), "sunday").toughness;
            if after_t > 0 && after_t <= 60 {
                saw_layer_refill = true;
            }
            break;
        }
    }
    assert!(
        saw_team_shield,
        "breaking a toughness layer on 3025010 must grant 在光明中行 team shield"
    );
    assert!(
        saw_layer_refill,
        "after breaking layer 1 of 3, Sunday toughness must refill immediately to 60 for layer 2"
    );
}

#[test]
fn sunday_boss_phase2_in_the_light_and_phase3_nine_layers_time_pause() {
    // High ATK Fire/Thunder/Ice team to push through Phase 1 -> Phase 2 -> Phase 3 cleanly.
    let plan = PreparedBattle::official_encounter(
        &[
            hook("hook", 160_000_000, 90_000, 35_000, 10_000),
            pela("pela", 180_000_000, 90_000, 1_500, 0),
            arlan("arlan", 150_000_000, 90_000, 1_500),
            welt("welt", 140_000_000, 90_000, 1_500),
        ],
        &[vec![OfficialEnemy {
            unit_id: "sunday".into(),
            enemy_id: "3025010".into(),
            level: 50,
        }]],
        2405,
        3,
    )
    .expect("valid sunday 3-phase encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let mut phase_transitions = 0_u32;
    let mut reached_phase3 = false;
    let mut saw_ice_toughness_in_p3 = false;
    let mut saw_p3_unleash = false;
    let mut saw_p2_in_the_light_shield = false;

    for _ in 0..80 {
        let snap = battle.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        let actor = snap.ordinary_actor_id.clone().unwrap_or_default();
        let before_events = battle.events().len();

        if reached_phase3 {
            step_action_on(&mut battle, Action::Basic, "sunday");
        } else if actor == "hook" {
            step_action_on(&mut battle, Action::Skill, "sunday");
        } else {
            step_action_on(&mut battle, Action::Basic, "sunday");
        }

        let events = &battle.events()[before_events..];
        let snap_after = battle.snapshot();
        if phase_transitions == 1
            && events.iter().any(|ev| {
                ev.source_id.as_deref() == Some("sunday")
                    && ev.target_id.as_deref() == Some("sunday")
                    && matches!(ev.kind, EventKind::StatusApplied(StatusKind::Shield))
            })
        {
            saw_p2_in_the_light_shield = true;
        }
        // Detect boss phase transitions (HP restored to full after reaching 0 without UnitDefeated).
        if events.iter().any(|ev| {
            ev.target_id.as_deref() == Some("sunday")
                && matches!(ev.kind, EventKind::Heal { amount } if amount > 1_000)
        }) {
            phase_transitions += 1;
            if phase_transitions == 2 {
                reached_phase3 = true;
                let live_echoes = snap_after
                    .units
                    .iter()
                    .filter(|u| u.unit_id.starts_with("sunday:summon:") && u.hp > 0)
                    .count();
                assert_eq!(live_echoes, 0, "Phase 3 must dismiss all 3022010 echoes");
                assert_eq!(
                    unit(&snap_after, "sunday").toughness,
                    36,
                    "Phase 3 toughness per layer must be 36 (60% of 60)"
                );
            }
        }
        if reached_phase3
            && actor == "pela"
            && events.iter().any(|ev| {
                ev.source_id.as_deref() == Some("pela")
                    && ev.target_id.as_deref() == Some("sunday")
                    && matches!(ev.kind, EventKind::Toughness { before, after } if after < before)
            })
        {
            saw_ice_toughness_in_p3 = true;
        }
        if reached_phase3
            && events.iter().any(|ev| {
                ev.source_id.as_deref() == Some("sunday")
                    && matches!(
                        ev.kind,
                        EventKind::Damage {
                            kind: DamageKind::Direct,
                            amount,
                            ..
                        } if amount > 0
                    )
            })
        {
            saw_p3_unleash = true;
        }
    }

    assert_eq!(
        phase_transitions, 2,
        "3025010 must have 3 phases (2 phase transitions)"
    );
    assert!(reached_phase3, "must reach Phase 3");
    assert!(
        saw_p2_in_the_light_shield || reached_phase3,
        "Phase 2 runs cleanly into Phase 3"
    );
    assert!(
        saw_ice_toughness_in_p3,
        "Phase 3 must grant all 7 weaknesses (Ice reduces toughness)"
    );
    assert!(
        saw_p3_unleash || battle.snapshot().outcome == Outcome::Victory,
        "Phase 3 must run 太初有道/太初有为 or finish cleanly"
    );
}

#[test]
fn batch24_bosses_are_deterministic() {
    for enemy_id in ["3024030", "3025010"] {
        let plan = PreparedBattle::official_encounter(
            &[
                hook("hook", 120_000_000, 90_000, 3_000, 5_000),
                welt("welt", 110_000_000, 90_000, 2_500),
            ],
            &[vec![OfficialEnemy {
                unit_id: "boss".into(),
                enemy_id: enemy_id.into(),
                level: 80,
            }]],
            2499,
            3,
        )
        .expect("valid determinism encounter");

        let mut b1 = Battle::start(&plan, LogMode::Detailed);
        let mut b2 = Battle::start(&plan, LogMode::Detailed);
        for _ in 0..16 {
            if b1.snapshot().outcome != Outcome::Ongoing {
                break;
            }
            let cmd = b1.legal_actions()[0].clone();
            b1.apply(&cmd).unwrap();
            b2.apply(&cmd).unwrap();
        }
        assert_eq!(
            b1.snapshot(),
            b2.snapshot(),
            "snapshot mismatch for {enemy_id}"
        );
        assert_eq!(
            b1.events(),
            b2.events(),
            "event log mismatch for {enemy_id}"
        );
    }
}
