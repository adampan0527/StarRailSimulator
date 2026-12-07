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

fn herta(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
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
            attack,
            base_attack: attack,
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

fn march_7th(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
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
            attack,
            base_attack: attack,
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

fn unit<'a>(snapshot: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|entry| entry.unit_id == id)
        .expect("unit in snapshot")
}

#[test]
fn batch10_enemies_supported_prepare_and_match_log_off_deterministically() {
    let expected = [
        ("1013010", 140_u16), // 自动机兵•灰熊
        ("2023010", 120_u16), // 「药王秘传」炼形者
        ("8032010", 20_u16),  // 基层员工•外勤
        ("8032020", 30_u16),  // 基层员工•安保
        ("8033010", 120_u16), // 资深员工•组长
    ];
    for (id, expected_toughness) in expected {
        assert!(
            supports_official_enemy(id),
            "Batch 10 enemy {id} must be supported"
        );
        let stats = official_enemy_stats(id, 80)
            .unwrap_or_else(|error| panic!("enemy {id} stats failed: {error}"));
        assert!(stats.hp > 0 && stats.attack > 0);
        assert_eq!(
            stats.max_toughness, expected_toughness,
            "enemy {id} toughness"
        );

        let plan = PreparedBattle::official_encounter(
            &[arlan("ally.arlan", 100_000_000, 30_000, 1_500)],
            &[vec![enemy("enemy.one", id, 80)]],
            7,
            3,
        )
        .unwrap_or_else(|error| panic!("enemy {id} failed to prepare: {error}"));
        let detailed = Battle::start(&plan, LogMode::Detailed);
        let silent = Battle::start(&plan, LogMode::Off);
        assert_eq!(detailed.outcome(), Outcome::Ongoing);
        assert_eq!(detailed.snapshot(), silent.snapshot());
    }
}

#[test]
#[expect(clippy::too_many_lines)]
fn automaton_grizzly_cycle_summons_spiders_taunts_allies_and_overloads_annihilation() {
    // Grizzly (1013010, 120 base SPD -> 158.4 SPD at Lv80) acts at 63.1 AV, 126.3 AV, 189.4 AV.
    // Allies at 100 SPD act at 100 AV (between Grizzly T1 & T2), 200 AV (after T3), etc.
    // With 3 low-RES allies, Grizzly Skill04 (50% base chance, ~64% effective at Lv80) reliably Taunts.
    let mut ally_a = arlan("ally.a", 100_000_000, 80_000, 50);
    ally_a.stats.effect_resistance_bp = 0;
    let mut ally_b = natasha("ally.natasha", 99_000_000, 80_000, true);
    ally_b.stats.effect_resistance_bp = 100_000; // resists Taunt so Natasha can cleanse ally.a

    // Pick a deterministic seed where Grizzly's Skill04 (50% base chance) lands Taunt on ally.a.
    let plan = PreparedBattle::official_encounter(
        &[ally_a, ally_b],
        &[vec![enemy("enemy.grizzly", "1013010", 80)]],
        7,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Grizzly Turn 1 already happened before the first ally decision!
    // Verify 5-hit Physical Single (Skill01) + 2 summoned Automaton Spiders (Skill05).
    let turn1_hits = battle
        .events()
        .iter()
        .filter(|event| {
            event.source_id.as_deref() == Some("enemy.grizzly")
                && matches!(
                    event.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .count();
    assert_eq!(turn1_hits, 5, "Grizzly Skill01 must deal 5 hits");

    let snap_t1 = battle.snapshot();
    assert!(
        snap_t1
            .units
            .iter()
            .any(|u| u.unit_id == "enemy.grizzly:summon:1" && u.hp > 0),
        "Grizzly Skill05 must summon Spider 1"
    );
    assert!(
        snap_t1
            .units
            .iter()
            .any(|u| u.unit_id == "enemy.grizzly:summon:2" && u.hp > 0),
        "Grizzly Skill05 must summon Spider 2"
    );

    // Advance until Grizzly completes Turn 2 (Skill04 Taunt + Skill02 Overload).
    let mut taunted_verified = false;
    let mut overload_seen = false;
    let mut annihilation_damage: Option<u32> = None;
    let mut grizzly_turn_starts = 1_usize;

    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let prev_events = battle.events().len();
        let actor_id = battle.ordinary_actor().expect("ally decision").to_owned();
        let legal = battle.legal_actions();

        if actor_id == "ally.a" && !taunted_verified {
            // Check if Grizzly has applied Taunt to ally.a
            let is_taunted = battle.events().iter().any(|event| {
                event.source_id.as_deref() == Some("enemy.grizzly")
                    && event.target_id.as_deref() == Some("ally.a")
                    && event.kind == EventKind::StatusApplied(StatusKind::Taunt)
            });
            if is_taunted {
                taunted_verified = true;
                let actor_legal: Vec<_> = legal
                    .iter()
                    .filter(|cmd| cmd.actor_id == "ally.a")
                    .collect();
                assert_eq!(
                    actor_legal.len(),
                    1,
                    "Taunted ally must have exactly 1 legal action (Basic on taunter): {actor_legal:?}"
                );
                assert_eq!(actor_legal[0].action, Action::Basic);
                assert_eq!(actor_legal[0].target_id.as_deref(), Some("enemy.grizzly"));

                // Reject Skill while taunted
                let skill_err = battle.apply(&Command {
                    decision_index: battle.snapshot().decision_index,
                    actor_id: "ally.a".into(),
                    action: Action::Skill,
                    target_id: Some("enemy.grizzly".into()),
                });
                assert_eq!(skill_err, Err(BattleError::IllegalTiming));

                // Reject Basic targeting a Spider instead of Grizzly
                let wrong_target_err = battle.apply(&Command {
                    decision_index: battle.snapshot().decision_index,
                    actor_id: "ally.a".into(),
                    action: Action::Basic,
                    target_id: Some("enemy.grizzly:summon:1".into()),
                });
                assert_eq!(wrong_target_err, Err(BattleError::InvalidTarget));
            }
        }

        let cmd = legal
            .iter()
            .find(|cmd| {
                cmd.action == Action::Basic && cmd.target_id.as_deref() == Some("enemy.grizzly")
            })
            .cloned()
            .unwrap_or_else(|| legal[0].clone());
        battle.apply(&cmd).unwrap();

        for event in &battle.events()[prev_events..] {
            if event.source_id.as_deref() == Some("enemy.grizzly") {
                if event.kind == EventKind::TurnStarted {
                    grizzly_turn_starts += 1;
                }
                if event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced) {
                    overload_seen = true;
                }
            }
        }
        if grizzly_turn_starts >= 3 && overload_seen && annihilation_damage.is_none() {
            // Collect Turn 3 Annihilation Order damage on ally.a (2 AoE hits = 70% + 30%).
            let t3_start = battle
                .events()
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    e.source_id.as_deref() == Some("enemy.grizzly")
                        && e.kind == EventKind::TurnStarted
                })
                .nth(2)
                .map(|(idx, _)| idx);
            let t3_end = battle
                .events()
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    e.source_id.as_deref() == Some("enemy.grizzly")
                        && e.kind == EventKind::TurnStarted
                })
                .nth(3)
                .map(|(idx, _)| idx)
                .unwrap_or_else(|| battle.events().len());
            if let Some(start_idx) = t3_start {
                let hits_on_a: Vec<u32> = battle.events()[start_idx..t3_end]
                    .iter()
                    .filter_map(|e| match e.kind {
                        EventKind::Damage {
                            kind: DamageKind::Direct,
                            amount,
                            ..
                        } if e.source_id.as_deref() == Some("enemy.grizzly")
                            && e.target_id.as_deref() == Some("ally.a") =>
                        {
                            Some(amount)
                        }
                        _ => None,
                    })
                    .collect();
                assert_eq!(
                    hits_on_a.len(),
                    2,
                    "Grizzly Skill03 must hit each ally twice (70%/30%)"
                );
                // First hit is 70%, second hit is 30% (~2.33x ratio).
                assert!(
                    hits_on_a[0] > hits_on_a[1] * 2,
                    "Skill03 70%/30% split mismatch: {hits_on_a:?}"
                );
                annihilation_damage = Some(hits_on_a.iter().sum());
            }
        }
        if grizzly_turn_starts >= 4 {
            break;
        }
    }

    assert!(
        taunted_verified,
        "Grizzly Skill04 must apply Taunt to ally.a"
    );
    assert!(overload_seen, "Grizzly Skill02 must apply Overload buff");
    let boosted_aoe = annihilation_damage.expect("Grizzly Turn 3 Annihilation Order");

    // Verify Turn 3 Annihilation Order was boosted by +50% DMG from Overload:
    // Skill01 total (300% ATK unboosted) vs Skill03 total (400% ATK * 1.5 = 600% effective -> ~2.0x Skill01).
    let turn1_single_total: u32 = battle
        .events()
        .iter()
        .take(30)
        .filter_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("enemy.grizzly") => Some(amount),
            _ => None,
        })
        .sum();
    assert!(
        u64::from(boosted_aoe) * 100 >= u64::from(turn1_single_total) * 190,
        "Overloaded 400% * 1.5 AoE ({boosted_aoe}) should be ~2x unboosted 300% Single ({turn1_single_total})"
    );
}

#[test]
fn automaton_grizzly_break_during_overload_clears_buff_and_resets_to_recharge() {
    // Use 2 fast Fire/Ice/Thunder allies (Hook + Arlan) to break Grizzly RIGHT AFTER Turn 2 Overload!
    let plan = PreparedBattle::official_encounter(
        &[
            hook("ally.hook", 150_000_000, 80_000, 200),
            arlan("ally.arlan", 149_000_000, 80_000, 200),
        ],
        &[vec![enemy("enemy.grizzly", "1013010", 80)]],
        3,
        5,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let mut overload_seen = false;
    let mut broken_while_overloaded = false;
    let mut overload_count = 0_usize;

    for _ in 0..40 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let prev = battle.events().len();
        let actor_id = battle.ordinary_actor().expect("ally decision").to_owned();
        let legal = battle.legal_actions();
        let grizzly_tough = unit(&battle.snapshot(), "enemy.grizzly").toughness;

        let cmd = if overload_seen && !broken_while_overloaded {
            // Break Grizzly immediately once Overloaded!
            legal
                .iter()
                .find(|c| {
                    c.actor_id == actor_id
                        && c.action == Action::Skill
                        && c.target_id.as_deref() == Some("enemy.grizzly")
                })
                .or_else(|| {
                    legal.iter().find(|c| {
                        c.actor_id == actor_id
                            && c.action == Action::Basic
                            && c.target_id.as_deref() == Some("enemy.grizzly")
                    })
                })
                .cloned()
                .unwrap_or_else(|| legal[0].clone())
        } else if grizzly_tough > 20 {
            // Chip Grizzly down to <=20 toughness before Turn 2 Overload without breaking early!
            legal
                .iter()
                .find(|c| {
                    c.actor_id == actor_id
                        && c.action == Action::Skill
                        && c.target_id.as_deref() == Some("enemy.grizzly")
                })
                .or_else(|| {
                    legal.iter().find(|c| {
                        c.actor_id == actor_id
                            && c.action == Action::Basic
                            && c.target_id.as_deref() == Some("enemy.grizzly")
                    })
                })
                .cloned()
                .unwrap_or_else(|| legal[0].clone())
        } else {
            // Hold break on Grizzly by hitting a spider (or Basic if taunted) until Overload triggers!
            legal
                .iter()
                .find(|c| {
                    c.actor_id == actor_id
                        && c.action == Action::Basic
                        && c.target_id.as_deref() != Some("enemy.grizzly")
                })
                .cloned()
                .unwrap_or_else(|| legal[0].clone())
        };
        battle.apply(&cmd).unwrap();

        for event in &battle.events()[prev..] {
            if event.target_id.as_deref() == Some("enemy.grizzly") {
                if event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced) {
                    overload_seen = true;
                    overload_count += 1;
                }
                if overload_seen
                    && !broken_while_overloaded
                    && matches!(event.kind, EventKind::WeaknessBroken)
                {
                    broken_while_overloaded = true;
                }
            }
        }
        if overload_count >= 2 {
            break;
        }
    }

    assert!(
        broken_while_overloaded,
        "test must break Grizzly while Overloaded"
    );
    // Because Break reset AIFlag from 5 -> 4, Grizzly must re-cast Overload (2nd StatusApplied(EnemyEnhanced))
    // on its recovery turn instead of firing Annihilation Order uncharged!
    assert!(
        overload_count >= 2,
        "Grizzly must re-charge Overload after being broken while Overloaded (count={overload_count})"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn disciples_shape_shifter_draining_hit_heals_per_hit_and_clears_when_rebirth_dispelled() {
    // Shape Shifter (2023010, 158.4 SPD at Lv80 -> T1 at 63.1 AV, T2 at 126.3 AV)
    // Pela & Natasha at 100 SPD act at 100 AV (right between Shape Shifter T1 and T2!).
    // Turn 1: Skill01 (震击, 1 hit) + Skill04 (召遣: -10% Max HP, summons 2x 2022010, enters Draining Hit 采气).
    // Turn 2: Skill01 (1 hit -> heals 2.5% Max HP) + Skill03 (劫雷, 8 hits -> heals 8 * 2.5% = 20% Max HP!).
    let plan = PreparedBattle::official_encounter(
        &[
            pela("ally.pela", 100_000_000, 90_000, 1_500),
            natasha("ally.natasha", 99_000_000, 90_000, true),
        ],
        &[vec![enemy("enemy.shifter", "2023010", 80)]],
        5,
        5,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let snap_t1 = battle.snapshot();
    let shifter_t1 = unit(&snap_t1, "enemy.shifter");
    // Lost 10% Max HP on Skill04 (召遣)
    assert!(
        shifter_t1.hp < shifter_t1.max_hp,
        "Shape Shifter Skill04 must cost 10% Max HP"
    );
    let expected_cost = (u64::from(shifter_t1.max_hp) * 1_000 / 10_000) as u32;
    assert_eq!(shifter_t1.max_hp - shifter_t1.hp, expected_cost);
    // Summoned 2 Mara-Struck Soldiers
    assert!(
        snap_t1
            .units
            .iter()
            .any(|u| u.unit_id == "enemy.shifter:summon:1" && u.hp > 0)
    );
    assert!(
        snap_t1
            .units
            .iter()
            .any(|u| u.unit_id == "enemy.shifter:summon:2" && u.hp > 0)
    );
    // Entered Draining Hit (EnemyEnhanced)
    assert!(battle.events().iter().any(|e| {
        e.source_id.as_deref() == Some("enemy.shifter")
            && e.target_id.as_deref() == Some("enemy.shifter")
            && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    }));

    // Let allies chip Shape Shifter HP down below 50% (without dispelling soldiers yet) so Turn 2 heals are observable!
    // Pela Basic on Shifter, Natasha Basic on Shifter -> then Shifter takes Turn 2 (Skill01 + Skill03 8-hit).
    let prev_before_t2 = battle.events().len();
    for _ in 0..4 {
        let actor_id = battle.ordinary_actor().unwrap().to_owned();
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| {
                c.actor_id == actor_id
                    && c.action == Action::Basic
                    && c.target_id.as_deref() == Some("enemy.shifter")
            })
            .cloned()
            .unwrap();
        battle.apply(&cmd).unwrap();
        let shifter_turn2_done = battle.events()[prev_before_t2..].iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.shifter") && e.kind == EventKind::TurnStarted
        });
        if shifter_turn2_done {
            break;
        }
    }

    // Count Shifter's Draining Hit heals during Turn 2: Skill01 (1 hit) + Skill03 (8 hits) = 9 heals of 2.5% Max HP!
    let t2_heals: Vec<u32> = battle.events()[prev_before_t2..]
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Heal { amount }
                if e.source_id.as_deref() == Some("enemy.shifter")
                    && e.target_id.as_deref() == Some("enemy.shifter") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        t2_heals.len(),
        9,
        "Shape Shifter Turn 2 (1-hit Skill01 + 8-hit Skill03) must trigger 9 Draining Hit heals: {t2_heals:?}"
    );
    let expected_per_hit_heal = (u64::from(shifter_t1.max_hp) * 250 / 10_000) as u32;
    assert_eq!(t2_heals[0], expected_per_hit_heal);

    // Now have Pela use Skill to dispel Rebirth from BOTH summoned Mara-Struck Soldiers!
    let mut dispelled_soldiers = 0_usize;
    let mut draining_expired = false;
    for _ in 0..10 {
        let prev = battle.events().len();
        let actor_id = battle.ordinary_actor().unwrap().to_owned();
        let legal = battle.legal_actions();
        let cmd = if actor_id == "ally.pela" && dispelled_soldiers < 2 {
            let target_id = if dispelled_soldiers == 0 {
                "enemy.shifter:summon:1"
            } else {
                "enemy.shifter:summon:2"
            };
            dispelled_soldiers += 1;
            legal
                .iter()
                .find(|c| {
                    c.actor_id == "ally.pela"
                        && c.action == Action::Skill
                        && c.target_id.as_deref() == Some(target_id)
                })
                .cloned()
                .unwrap()
        } else {
            legal
                .iter()
                .find(|c| {
                    c.actor_id == actor_id
                        && c.action == Action::Basic
                        && c.target_id.as_deref() == Some("enemy.shifter")
                })
                .cloned()
                .unwrap()
        };
        battle.apply(&cmd).unwrap();

        if battle.events()[prev..].iter().any(|e| {
            e.target_id.as_deref() == Some("enemy.shifter")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }) {
            draining_expired = true;
            break;
        }
    }
    assert!(
        draining_expired,
        "Dispelling Rebirth from both Mara-Struck Soldiers must immediately expire Draining Hit"
    );

    // Advance through Shape Shifter's next turn and confirm ZERO Draining Hit heals occur!
    let after_dispel_idx = battle.events().len();
    for _ in 0..6 {
        let actor_id = battle.ordinary_actor().unwrap().to_owned();
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| {
                c.actor_id == actor_id
                    && c.action == Action::Basic
                    && c.target_id.as_deref() == Some("enemy.shifter")
            })
            .cloned()
            .unwrap();
        battle.apply(&cmd).unwrap();
        if battle.events()[after_dispel_idx..].iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.shifter") && e.kind == EventKind::TurnStarted
        }) {
            break;
        }
    }
    let post_dispel_heals = battle.events()[after_dispel_idx..]
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("enemy.shifter")
                && e.target_id.as_deref() == Some("enemy.shifter")
                && matches!(e.kind, EventKind::Heal { .. })
        })
        .count();
    assert_eq!(
        post_dispel_heals, 0,
        "Shape Shifter must NOT heal after Draining Hit expired"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn ipc_grunts_gain_consume_and_transfer_performance_points_on_break_and_defeat() {
    // Part 1: 8032010 Field Personnel (Single 280% Phys) & 8032020 Security Personnel (Blast 200%/160% Phys)
    // alternate unboosted attack (+1 PP) -> boosted +50% attack (consumes PP) -> unboosted attack!
    let grunt_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.left", 40_000_000, 90_000, 50),
            natasha("ally.mid", 39_000_000, 90_000, false),
            pela("ally.right", 38_000_000, 90_000, 50),
        ],
        &[vec![enemy("enemy.field", "8032010", 80)]],
        1,
        3,
    )
    .unwrap();
    let mut grunt_battle = Battle::start(&grunt_plan, LogMode::Detailed);
    // Run until Field Personnel has attacked 3 times.
    let mut hits: Vec<u32> = Vec::new();
    for _ in 0..8 {
        hits = grunt_battle
            .events()
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    amount,
                    ..
                } if e.source_id.as_deref() == Some("enemy.field") => Some(amount),
                _ => None,
            })
            .collect();
        if hits.len() >= 3 {
            break;
        }
        let legal = grunt_battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Basic)
            .cloned()
            .unwrap();
        grunt_battle.apply(&cmd).unwrap();
    }
    assert!(hits.len() >= 3, "expected 3 Field Personnel attacks");
    // Turn 1: unboosted; Turn 2: +50% DMG; Turn 3: unboosted again!
    assert_eq!(hits[0], hits[2], "Turn 3 must return to unboosted damage");
    assert!(
        hits[1] * 100 >= hits[0] * 145 && hits[1] * 100 <= hits[0] * 155,
        "Turn 2 with 1 Performance Point must deal ~1.5x Turn 1 damage: {hits:?}"
    );

    // Part 2: Security Personnel (8032020) Blast hits main (200%) + adjacent (160%) and transfers 1 PP on Break
    // to Hook (Fire, 20 toughness Skill vs 30 max toughness -> Basic 10 + Skill 20 breaks!).
    // Compare Hook's Skill damage on a target dummy enemy WITHOUT PP vs WITH 1 stolen PP (+50% DMG)!
    let baseline_plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 150_000_000, 80_000, 2_000)],
        &[vec![enemy("enemy.target", "8001010", 80)]],
        9,
        5,
    )
    .unwrap();
    let mut baseline = Battle::start(&baseline_plan, LogMode::Detailed);
    let base_skill_cmd = baseline
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Skill)
        .unwrap();
    baseline.apply(&base_skill_cmd).unwrap();
    let base_hook_skill_dmg = baseline
        .events()
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("ally.hook") => Some(amount),
            _ => None,
        })
        .expect("baseline Hook skill dmg");

    // Now pair Security Personnel (8032020, Fire weak, 30 toughness) + Flamespawn (8001010).
    // Let Security attack first (Hook slower at 90 SPD) so Security gains 1 Performance Point!
    let transfer_plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 90_000_000, 80_000, 2_000)],
        &[vec![
            enemy("enemy.sec", "8032020", 80),
            enemy("enemy.target", "8001010", 80),
        ]],
        9,
        5,
    )
    .unwrap();
    let mut transfer = Battle::start(&transfer_plan, LogMode::Detailed);
    // Security already acted Turn 1 and gained 1 Performance Point.
    assert!(transfer.events().iter().any(|e| {
        e.source_id.as_deref() == Some("enemy.sec")
            && e.target_id.as_deref() == Some("enemy.sec")
            && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    }));

    // Hook Basic on Security (10 toughness, remaining 20) -> then Hook Skill on Security (20 toughness -> BREAKS!).
    let cmd1 = transfer
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.sec"))
        .unwrap();
    transfer.apply(&cmd1).unwrap();
    // Wait for Hook's next turn and Break Security! (Wait: Security may act Turn 2 and consume PP if Hook is too slow;
    // instead, break Security on Turn 1 using Hook Skill (20) after Herta/Hook? Wait: let's check if Security acted again!)
    let sec_has_pp = {
        let gained = transfer
            .events()
            .iter()
            .filter(|e| {
                e.target_id.as_deref() == Some("enemy.sec")
                    && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            })
            .count();
        let lost = transfer
            .events()
            .iter()
            .filter(|e| {
                e.target_id.as_deref() == Some("enemy.sec")
                    && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            })
            .count();
        gained > lost
    };
    if !sec_has_pp {
        // Security took Turn 2 (consumed PP) -> let Security attack once more (Turn 3) to regain PP, then Hook Skill breaks!
        let cmd_wait = transfer
            .legal_actions()
            .into_iter()
            .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.target"))
            .unwrap();
        transfer.apply(&cmd_wait).unwrap();
    }
    // Now Hook uses Skill on Security (20 toughness -> breaks Security while it holds 1 PP!).
    let prev_break = transfer.events().len();
    let cmd_break = transfer
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Skill && c.target_id.as_deref() == Some("enemy.sec"))
        .unwrap();
    transfer.apply(&cmd_break).unwrap();
    assert!(
        transfer.events()[prev_break..].iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.sec")
                && e.target_id.as_deref() == Some("ally.hook")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "Breaking IPC Grunt with Performance Point must transfer it to Hook"
    );

    // Hook's NEXT Skill on Flamespawn must deal ~1.5x base damage (+50% DMG dealt) and consume the PP!
    let prev_boosted = transfer.events().len();
    let cmd_boosted = transfer
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Skill && c.target_id.as_deref() == Some("enemy.target"))
        .unwrap();
    transfer.apply(&cmd_boosted).unwrap();
    let boosted_hook_skill_dmg = transfer.events()[prev_boosted..]
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("ally.hook")
                && e.target_id.as_deref() == Some("enemy.target") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .expect("boosted Hook skill dmg");
    assert!(
        boosted_hook_skill_dmg * 100 >= base_hook_skill_dmg * 145
            && boosted_hook_skill_dmg * 100 <= base_hook_skill_dmg * 155,
        "1 stolen Performance Point must boost ally DMG by +50%: base={base_hook_skill_dmg}, boosted={boosted_hook_skill_dmg}"
    );
    assert!(
        transfer.events()[prev_boosted..].iter().any(|e| {
            e.target_id.as_deref() == Some("ally.hook")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }),
        "Performance Point buff must be consumed after the ally's boosted attack"
    );

    // Part 3: Defeating an IPC Grunt holding 1 PP (even if the same hit simultaneously breaks & kills it!)
    // must transfer exactly 1 PP (+50% DMG, never double-counted via AlreadyAdd guard).
    let kill_plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 90_000_000, 80_000, 80_000)],
        &[vec![
            enemy("enemy.field", "8032010", 80),
            enemy("enemy.target", "8001010", 80),
        ]],
        9,
        5,
    )
    .unwrap();
    let mut kill_battle = Battle::start(&kill_plan, LogMode::Detailed);
    // Field Personnel (8032010, Fire weak, 20 toughness) already attacked Turn 1 and gained 1 PP.
    // Hook's massive ATK Skill both breaks (20 >= 20) AND defeats Field Personnel in one strike!
    let prev_kill = kill_battle.events().len();
    let cmd_kill = kill_battle
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Skill && c.target_id.as_deref() == Some("enemy.field"))
        .unwrap();
    kill_battle.apply(&cmd_kill).unwrap();
    let pp_grants_on_kill = kill_battle.events()[prev_kill..]
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("enemy.field")
                && e.target_id.as_deref() == Some("ally.hook")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        })
        .count();
    assert_eq!(
        pp_grants_on_kill, 1,
        "Simultaneous break + defeat must transfer Performance Point exactly once"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn senior_staff_team_leader_summons_absorbs_performance_points_and_transfers_3_stacks_on_break() {
    // Part 1: Verify Team Leader (8033010) full 3-turn cycle:
    // Turn 1: Skill01 (处分 320% Phys Single -> gains 1 PP) + Skill05 (团建: summons 3 grunts + grants 1 PP to each grunt).
    // Turn 2: Skill04 (720度考核: absorbs PP from all grunts -> reaches max 3 PP = +150% DMG!) + Skill02 (培训中… Charge).
    // Turn 3: Skill03 (企业文化冲击: 8-hit 360% Phys AoE with +150% DMG -> consumes all 3 PP!) + Skill05/Skill06.
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a", 50_000_000, 90_000, 50),
            natasha("ally.b", 49_000_000, 90_000, false),
        ],
        &[vec![enemy("enemy.boss", "8033010", 80)]],
        11,
        5,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Turn 1 already happened (Team Leader has 120 base SPD -> ~144 SPD at Lv80 vs 50 SPD allies):
    // Verify 3 grunts were summoned and received Performance Points.
    let snap_t1 = battle.snapshot();
    let summoned_grunts: Vec<_> = snap_t1
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("enemy.boss:summon:") && u.hp > 0)
        .collect();
    assert_eq!(
        summoned_grunts.len(),
        3,
        "Team Leader Skill05 must summon 3 IPC grunts"
    );

    // Verify Skill01 Turn 1 damage (unboosted 320% Phys Single)
    let turn1_single_dmg = battle
        .events()
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("enemy.boss") => Some(amount),
            _ => None,
        })
        .expect("Team Leader Turn 1 Skill01 hit");

    // Advance until Team Leader finishes Turn 3 (Skill03 8-hit AoE).
    let mut boss_turns = battle
        .events()
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
        })
        .count();
    for _ in 0..12 {
        if boss_turns >= 3 {
            break;
        }
        let prev = battle.events().len();
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.boss"))
            .cloned()
            .unwrap_or_else(|| legal[0].clone());
        battle.apply(&cmd).unwrap();
        boss_turns += battle.events()[prev..]
            .iter()
            .filter(|e| {
                e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
            })
            .count();
    }
    assert!(boss_turns >= 3, "Team Leader must reach Turn 3");

    // Find Turn 3 start index and verify 8 hits on ally.a from Skill03 (企业文化冲击)
    // boosted by 3 Performance Points (+150% DMG = 2.5x): 360% * 2.5 = 900% vs Turn 1 320% (~2.81x).
    let t3_start = battle
        .events()
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
        })
        .nth(2)
        .map(|(idx, _)| idx)
        .expect("Turn 3 start");
    let t3_hits_on_a: Vec<u32> = battle.events()[t3_start..]
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("enemy.boss")
                && e.target_id.as_deref() == Some("ally.a") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .collect();
    // Turn 3 has Skill03 (8 AoE hits on ally.a) + possibly Skill06 (3 hits if field full)
    assert!(
        t3_hits_on_a.len() >= 8,
        "Team Leader Skill03 must hit each ally 8 times: got {}",
        t3_hits_on_a.len()
    );
    let skill03_total_on_a: u32 = t3_hits_on_a[..8].iter().sum();
    // 360% * 2.5 / 320% = 2.8125x
    assert!(
        u64::from(skill03_total_on_a) * 100 >= u64::from(turn1_single_dmg) * 265,
        "3-PP Skill03 ({skill03_total_on_a}) must be ~2.81x unboosted Skill01 ({turn1_single_dmg})"
    );

    // Part 2: Break Team Leader while it holds 3 Performance Points (right after Turn 2 Appraisal + Charge!)
    // and verify the breaking ally receives all 3 stacks (+150% DMG -> ~2.5x Skill damage)!
    // Use Flamespawn (8001010, 83 base SPD -> slower than Team Leader's 120 base SPD, and NOT Fire weak!)
    // as an untouched, unbroken target dummy so Team Leader acts FIRST with seed 11 (exact same RNG as Part 1!).
    let base_hook_plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 200_000_000, 80_000, 2_000)],
        &[vec![enemy("enemy.target", "8001010", 80)]],
        19,
        5,
    )
    .unwrap();
    let mut base_hook = Battle::start(&base_hook_plan, LogMode::Detailed);
    let base_cmd = base_hook
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Skill)
        .unwrap();
    base_hook.apply(&base_cmd).unwrap();
    let base_dmg = base_hook
        .events()
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("ally.hook") => Some(amount),
            _ => None,
        })
        .unwrap();

    // Pela (Ice, 143 SPD) + March 7th (Ice, 142 SPD) + Herta (Ice, 141 SPD) + Hook (Fire, 140 SPD)
    // vs Team Leader (Fire/Ice weak, 120 toughness) + Flamespawn dummy (83 base SPD -> acts AFTER Boss Turn 1!).
    // All other units act AFTER Team Leader's Turn 1 (69.4 AV), so seed 11 produces the exact same 2nd PRNG draw as Part 1
    // (summoning 2x 1.0-AV grunts that still hold 1 PP at Turn 2, giving Team Leader full 3 Performance Points!).
    // Round 1 (69.9-71.4 AV): Pela Skill (-20), March Basic (-10), Herta Basic (-10), Hook Skill (-20) -> 60 toughness.
    // Boss Turn 2 (138.9 AV): Skill04 Appraisal absorbs 2 PP -> 3 PP (+150% DMG) + Skill02 Charge!
    // Round 2 (139.9-142.9 AV): Pela Skill (-20), March Basic (-10), Herta Basic (-10) -> 20 toughness, then Hook Skill breaks Boss!
    // Round 3 (214.3 AV): Hook Skill on untouched, unbroken Flamespawn measures the exact +150% (2.5x) boost!
    let break_plan = PreparedBattle::official_encounter(
        &[
            pela("ally.pela", 143_000_000, 90_000, 500),
            march_7th("ally.march", 142_000_000, 90_000, 500),
            herta("ally.herta", 141_000_000, 90_000, 500),
            hook("ally.hook", 140_000_000, 90_000, 2_000),
        ],
        &[vec![
            enemy("enemy.boss", "8033010", 80),
            enemy("enemy.target", "8001010", 80),
        ]],
        11,
        5,
    )
    .unwrap();
    let mut break_battle = Battle::start(&break_plan, LogMode::Detailed);

    let mut boss_turn2_done = false;
    let mut hook_stole_3_pp = false;
    let mut boosted_hook_dmg: Option<u32> = None;

    for _ in 0..30 {
        let prev = break_battle.events().len();
        let snap = break_battle.snapshot();
        let boss_tough = unit(&snap, "enemy.boss").toughness;
        let actor_id = break_battle.ordinary_actor().unwrap().to_owned();
        let legal = break_battle.legal_actions();

        let cmd = if actor_id == "ally.hook" {
            if hook_stole_3_pp {
                // Unleash Hook Skill on untouched, unbroken Direwolf dummy to measure 3-stack (+150% DMG) boost!
                legal
                    .iter()
                    .find(|c| {
                        c.actor_id == "ally.hook"
                            && c.action == Action::Skill
                            && c.target_id.as_deref() == Some("enemy.target")
                    })
                    .cloned()
                    .unwrap()
            } else {
                // Round 1 chips Boss (80 -> 60); Round 2 breaks Boss (20 -> 0) right after Turn 2 Appraisal!
                legal
                    .iter()
                    .find(|c| {
                        c.actor_id == "ally.hook"
                            && c.action == Action::Skill
                            && c.target_id.as_deref() == Some("enemy.boss")
                    })
                    .cloned()
                    .unwrap()
            }
        } else if actor_id == "ally.pela" && !hook_stole_3_pp && boss_tough > 20 {
            // Pela uses Skill on Boss (-20 toughness in Round 1 and Round 2).
            legal
                .iter()
                .find(|c| {
                    c.actor_id == "ally.pela"
                        && c.action == Action::Skill
                        && c.target_id.as_deref() == Some("enemy.boss")
                })
                .cloned()
                .unwrap()
        } else {
            // March & Herta always use Basic on Boss (-10 each, +1 SP, never touching Direwolf dummy!).
            legal
                .iter()
                .find(|c| {
                    c.actor_id == actor_id
                        && c.action == Action::Basic
                        && c.target_id.as_deref() == Some("enemy.boss")
                })
                .cloned()
                .unwrap_or_else(|| legal[0].clone())
        };
        break_battle.apply(&cmd).unwrap();

        let new_events = &break_battle.events()[prev..];
        let boss_turns_total = break_battle
            .events()
            .iter()
            .filter(|e| {
                e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
            })
            .count();
        if boss_turns_total >= 2 {
            boss_turn2_done = true;
        }
        let _ = boss_turn2_done;
        if !hook_stole_3_pp
            && new_events.iter().any(|e| {
                e.source_id.as_deref() == Some("enemy.boss")
                    && e.target_id.as_deref() == Some("ally.hook")
                    && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            })
        {
            hook_stole_3_pp = true;
            continue;
        }
        if hook_stole_3_pp && actor_id == "ally.hook" {
            boosted_hook_dmg = new_events.iter().find_map(|e| match e.kind {
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    amount,
                    ..
                } if e.source_id.as_deref() == Some("ally.hook")
                    && e.target_id.as_deref() == Some("enemy.target") =>
                {
                    Some(amount)
                }
                _ => None,
            });
            if boosted_hook_dmg.is_some() {
                break;
            }
        }
    }

    assert!(
        hook_stole_3_pp,
        "Hook must steal 3 Performance Points by breaking Team Leader"
    );
    let boosted = boosted_hook_dmg.expect("Hook boosted skill damage");
    assert!(
        boosted * 100 >= base_dmg * 245 && boosted * 100 <= base_dmg * 255,
        "3 stolen Performance Points must boost ally DMG by +150% (2.5x): base={base_dmg}, boosted={boosted}"
    );
    // Also verify Team Leader's Break reset (AIFlag <= 5 -> 9): find Turn 3 (the recovered turn right after Break)
    // and assert it did NOT unleash the 8-hit AoE Skill03!
    let t3_start = break_battle
        .events()
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
        })
        .nth(2)
        .map(|(idx, _)| idx)
        .expect("Team Leader must recover and take Turn 3");
    let t3_end = break_battle
        .events()
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
        })
        .nth(3)
        .map(|(idx, _)| idx)
        .unwrap_or_else(|| break_battle.events().len());
    let turn3_total_hits = break_battle.events()[t3_start..t3_end]
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("enemy.boss")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .count();
    assert_eq!(
        turn3_total_hits, 3,
        "Breaking Team Leader during Charge must reset AIFlag to 9 (Skill06 3-hit single + Skill02 Charge, not 8-hit AoE Skill03)"
    );
}
