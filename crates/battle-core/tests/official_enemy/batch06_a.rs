//! Official enemy integration tests (batch06_a).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, DamageKind, Element, EventKind, LogMode,
    OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind,
    UnitSnapshot, official_enemy_stats, supports_official_enemy,
};

pub(super) fn arlan(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    attack: u32,
    aggro: u16,
) -> OfficialCharacter {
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

pub(super) fn herta(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    attack: u32,
    aggro: u16,
) -> OfficialCharacter {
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

pub(super) fn serval(unit_id: &str, speed_micros: u64, hp: u32, aggro: u16) -> OfficialCharacter {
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

pub(super) fn pela(unit_id: &str, speed_micros: u64, hp: u32) -> OfficialCharacter {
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

pub(super) fn natasha(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    cleanse: bool,
) -> OfficialCharacter {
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

pub(super) fn enemy(unit_id: &str, enemy_id: &str, level: u16) -> OfficialEnemy {
    OfficialEnemy {
        unit_id: unit_id.into(),
        enemy_id: enemy_id.into(),
        level,
    }
}

pub(super) fn unit<'a>(snapshot: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|entry| entry.unit_id == id)
        .expect("unit in snapshot")
}

#[test]
fn batch6_space_station_enemies_are_supported_match_4_7_0_stats_and_log_off_determinism() {
    let expected: [(&str, u16, &[Element]); 7] = [
        (
            "8002010",
            20,
            &[Element::Physical, Element::Thunder, Element::Quantum],
        ),
        ("8011010", 10, &[Element::Ice, Element::Wind]),
        ("8011020", 10, &[Element::Physical, Element::Quantum]),
        ("8012010", 20, &[Element::Physical, Element::Thunder]),
        ("8012020", 20, &[Element::Wind, Element::Imaginary]),
        (
            "8012030",
            30,
            &[Element::Fire, Element::Ice, Element::Quantum],
        ),
        ("8022030", 30, &[Element::Physical, Element::Ice]),
    ];

    for (id, toughness, weaknesses) in expected {
        assert!(
            supports_official_enemy(id),
            "Batch 6 enemy {id} must be verified"
        );
        let stats = official_enemy_stats(id, 80)
            .unwrap_or_else(|error| panic!("enemy {id} stats failed: {error}"));
        assert_eq!(stats.max_toughness, toughness, "{id} toughness");
        for element in Element::ALL {
            let expected_weak = weaknesses.contains(&element);
            assert_eq!(
                stats.weaknesses[element.index()],
                expected_weak,
                "{id} weakness {element:?}"
            );
        }

        let plan = PreparedBattle::official_encounter(
            &[herta("ally.herta", 100_000_000, 30_000, 1_500, 75)],
            &[vec![enemy("enemy.one", id, 80)]],
            19,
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
fn imaginary_weaver_blast_grants_hou_shou_boosts_3hit_burst_and_break_or_dispel_forces_fallback() {
    let base_single = imaginary_weaver_part1_cycle();
    imaginary_weaver_part2_break(base_single);
    imaginary_weaver_part3_dispel(base_single);
}

fn imaginary_weaver_part1_cycle() -> u32 {
    // Part 1: Normal 2-turn cycle vs 3 slow allies:
    // Turn 1: Skill03 颂歌震荡 (Imaginary Blast 250%/250%, SP 10/10) + 后手 (+100% DMG).
    // Turn 2: Skill02 颂歌爆发 (3-hit 30%/30%/40% of 250% with +100% DMG active, SP 15), clears 后手.
    let plan = PreparedBattle::official_encounter(
        &[
            herta("ally.left", 40_000_000, 80_000, 1_000, 100),
            arlan("ally.mid", 40_000_000, 80_000, 1_000, 500),
            serval("ally.right", 40_000_000, 80_000, 100),
        ],
        &[vec![enemy("enemy.weaver", "8002010", 80)]],
        7,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let attacks: Vec<_> = battle
        .events()
        .iter()
        .enumerate()
        .filter_map(|(idx, event)| {
            (event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.weaver"))
            .then_some(idx)
        })
        .collect();
    assert!(
        attacks.len() >= 2,
        "Weaver (SPD 120) must act at least twice before SPD 40 allies"
    );
    let base_single = imaginary_weaver_part1_turn1(&battle, &attacks);
    imaginary_weaver_part1_turn2(&battle, &attacks, base_single);
    base_single
}

fn imaginary_weaver_part1_turn1(battle: &Battle, attacks: &[usize]) -> u32 {
    let turn1_events = &battle.events()[attacks[0]..attacks[1]];
    let turn1_hits: Vec<_> = turn1_events
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.weaver") => Some(amount),
            _ => None,
        })
        .collect();
    assert!(
        turn1_hits.len() >= 2,
        "Skill03 颂歌震荡 must be Blast hitting primary + adjacent (got {} hits)",
        turn1_hits.len()
    );
    assert!(
        turn1_events.iter().any(|event| {
            event.target_id.as_deref() == Some("enemy.weaver")
                && event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "Skill03 must apply 后手 (EnemyEnhanced)"
    );
    let turn1_energy_gains: Vec<_> = turn1_events
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Energy {
                before_milli,
                after_milli,
            } if event.source_id.as_deref() == Some("enemy.weaver") => {
                Some(after_milli.saturating_sub(before_milli))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        turn1_energy_gains.len(),
        turn1_hits.len(),
        "every target hit by Skill03 Blast must gain energy"
    );
    assert!(
        turn1_energy_gains.iter().all(|&delta| delta == 10_000),
        "Skill03 Blast must grant 10_000 energy to main and adjacent targets: {turn1_energy_gains:?}"
    );
    turn1_hits[0]
}

fn imaginary_weaver_part1_turn2(battle: &Battle, attacks: &[usize], base_single: u32) {
    let turn2_end = attacks.get(2).copied().unwrap_or(battle.events().len());
    let turn2_events = &battle.events()[attacks[1]..turn2_end];
    let turn2_hits: Vec<_> = turn2_events
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.weaver") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        turn2_hits.len(),
        3,
        "Skill02 颂歌爆发 must deal 3 split hits (30%/30%/40%)"
    );
    assert_eq!(
        turn2_hits[0], turn2_hits[1],
        "hits 1 and 2 of Skill02 must both use 30% split"
    );
    assert!(
        turn2_hits[2] > turn2_hits[0],
        "hit 3 (40% split) must exceed hit 1 (30% split)"
    );
    let boosted_total: u32 = turn2_hits.iter().sum();
    assert!(
        boosted_total > base_single * 19 / 10 && boosted_total < base_single * 21 / 10,
        "后手 (+100% DMG) must double Skill02 total damage vs unboosted 250% ({base_single} -> {boosted_total})"
    );
    assert!(
        turn2_events.iter().any(|event| {
            event.source_id.as_deref() == Some("enemy.weaver")
                && matches!(
                    event.kind,
                    EventKind::Energy {
                        before_milli,
                        after_milli,
                    } if after_milli.saturating_sub(before_milli) == 15_000
                )
        }),
        "Skill02 must grant 15_000 total energy"
    );
    assert!(
        turn2_events.iter().any(|event| {
            event.target_id.as_deref() == Some("enemy.weaver")
                && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }),
        "Skill02 must consume 后手 after attacking"
    );
}

fn imaginary_weaver_part2_break(base_single: u32) {
    // Part 2: Breaking Weaver (Thunder weak, 20 toughness) after Turn 1 clears 后手 -> Turn 2 falls back to 1-hit Skill01.
    let break_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 105_000_000, 80_000, 1_500, 125)],
        &[vec![enemy("enemy.weaver", "8002010", 80)]],
        13,
        3,
    )
    .unwrap();
    let mut break_battle = Battle::start(&break_plan, LogMode::Detailed);
    assert!(
        break_battle.events().iter().any(|event| {
            event.target_id.as_deref() == Some("enemy.weaver")
                && event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "Weaver must open with Skill03 and gain 后手 before Arlan's first turn"
    );
    // Arlan Skill deals 20 Thunder toughness -> immediately breaks Weaver and clears 后手!
    let before_break = break_battle.events().len();
    break_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Skill,
            target_id: Some("enemy.weaver".into()),
        })
        .unwrap();
    assert!(
        break_battle.events()[before_break..].iter().any(|event| {
            event.target_id.as_deref() == Some("enemy.weaver")
                && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }),
        "Weakness Break must immediately strip 后手 from Imaginary Weaver"
    );
    // Advance until Weaver takes its next turn after recovering from Break.
    let mut step = 1;
    let mut fallback_events_start = break_battle.events().len();
    while step < 6 {
        fallback_events_start = break_battle.events().len();
        break_battle
            .apply(&Command {
                decision_index: step,
                actor_id: "ally.arlan".into(),
                action: Action::Basic,
                target_id: Some("enemy.weaver".into()),
            })
            .unwrap();
        step += 1;
        if break_battle.events()[fallback_events_start..]
            .iter()
            .any(|event| {
                event.source_id.as_deref() == Some("enemy.weaver")
                    && event.kind == EventKind::EnemyAttack
            })
        {
            break;
        }
    }
    let fallback_hits: Vec<_> = break_battle.events()[fallback_events_start..]
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.weaver") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        fallback_hits.len(),
        1,
        "after Break strips 后手, Turn 2 must fall back to 1-hit Skill01 颂歌光束"
    );
    assert_eq!(
        fallback_hits[0], base_single,
        "unboosted Skill01 must match unboosted 250% Imaginary damage"
    );
}

fn imaginary_weaver_part3_dispel(base_single: u32) {
    // Part 3: Pela Skill dispels 后手 (CanDispel: true) -> Weaver also falls back to 1-hit Skill01.
    let dispel_plan = PreparedBattle::official_encounter(
        &[pela("ally.pela", 110_000_000, 80_000)],
        &[vec![enemy("enemy.weaver", "8002010", 80)]],
        17,
        3,
    )
    .unwrap();
    let mut dispel_battle = Battle::start(&dispel_plan, LogMode::Detailed);
    let before_dispel = dispel_battle.events().len();
    dispel_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.pela".into(),
            action: Action::Skill,
            target_id: Some("enemy.weaver".into()),
        })
        .unwrap();
    let after_dispel = &dispel_battle.events()[before_dispel..];
    assert!(
        after_dispel.iter().any(|event| {
            event.target_id.as_deref() == Some("enemy.weaver")
                && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }),
        "Pela Skill must dispel 后手 from Imaginary Weaver"
    );
    let post_dispel_hits: Vec<_> = after_dispel
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.weaver") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        post_dispel_hits,
        vec![base_single],
        "after Pela dispels 后手, Turn 2 must fall back to 1-hit unboosted Skill01"
    );
}

#[test]
fn baryon_and_antibaryon_single_attacks_grant_10_energy_and_focus_distorter_team_lock() {
    // Standalone energy & damage check for 8011010 重子 (Quantum) and 8011020 反重子 (Imaginary).
    let mut standalone_damage = Vec::new();
    for id in ["8011010", "8011020"] {
        let plan = PreparedBattle::official_encounter(
            &[herta("ally.herta", 50_000_000, 40_000, 1_000, 75)],
            &[vec![enemy("enemy.unit", id, 80)]],
            5,
            3,
        )
        .unwrap();
        let battle = Battle::start(&plan, LogMode::Detailed);
        let hits: Vec<_> = battle
            .events()
            .iter()
            .filter_map(|event| match event.kind {
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    amount,
                    ..
                } if event.source_id.as_deref() == Some("enemy.unit") => Some(amount),
                _ => None,
            })
            .collect();
        assert_eq!(hits.len(), 1, "{id} should hit once before SPD 50 Herta");
        standalone_damage.push(hits[0]);
        assert_eq!(
            unit(&battle.snapshot(), "ally.herta").energy_milli,
            55_000 + 10_000,
            "{id} Skill01 must grant exact 10_000 energy"
        );
    }

    // Team focus-fire check: 8012020 (SPD 120) locks one ally -> both 8011010 and 8011020 (SPD 83)
    // MUST target that exact locked ally and deal +10% Vulnerability damage!
    let team_plan = PreparedBattle::official_encounter(
        &[
            herta("ally.a1", 40_000_000, 80_000, 1_000, 75),
            serval("ally.a2", 40_000_000, 80_000, 75),
            pela("ally.a3", 40_000_000, 80_000),
        ],
        &[vec![
            enemy("enemy.distorter", "8012020", 80),
            enemy("enemy.baryon", "8011010", 80),
            enemy("enemy.antibaryon", "8011020", 80),
        ]],
        29,
        3,
    )
    .unwrap();
    let team_battle = Battle::start(&team_plan, LogMode::Detailed);
    let locked_target = team_battle
        .events()
        .iter()
        .find_map(|event| {
            (event.source_id.as_deref() == Some("enemy.distorter")
                && event.kind == EventKind::StatusApplied(StatusKind::TargetLock))
            .then(|| event.target_id.clone())
            .flatten()
        })
        .expect("Distorter must lock an ally when teammates >= 1 and living allies > 1");

    for (unit_id, base_dmg) in [
        ("enemy.baryon", standalone_damage[0]),
        ("enemy.antibaryon", standalone_damage[1]),
    ] {
        let first_hit = team_battle
            .events()
            .iter()
            .find_map(|event| match event.kind {
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    amount,
                    ..
                } if event.source_id.as_deref() == Some(unit_id) => {
                    Some((event.target_id.clone().unwrap(), amount))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{unit_id} must attack"));
        assert_eq!(
            first_hit.0, locked_target,
            "{unit_id} must prioritize ally locked by Distorter"
        );
        let expected_boosted = u32::try_from(u64::from(base_dmg) * 11_000 / 10_000).unwrap();
        assert!(
            first_hit.1.abs_diff(expected_boosted) <= 2,
            "{unit_id} must gain +10% Vulnerability damage on locked ally (base={base_dmg}, expected~{expected_boosted}, got={})",
            first_hit.1
        );
    }
}

#[test]
fn voidranger_reaver_alternates_3hit_single_and_4hit_blast_with_exact_energy() {
    // 8012010 虚卒•掠夺者 (SPD 100): Turn 1 Skill01 (3-hit 25%/25%/50% Single, SP 10) ->
    // Turn 2 Skill02 (4-hit 20%/20%/20%/40% Blast, SP 5) -> Turn 3 Skill01.
    let plan = PreparedBattle::official_encounter(
        &[
            herta("ally.left", 25_000_000, 80_000, 1_000, 100),
            arlan("ally.mid", 25_000_000, 80_000, 1_000, 500),
            serval("ally.right", 25_000_000, 80_000, 100),
        ],
        &[vec![enemy("enemy.reaver", "8012010", 80)]],
        23,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let attacks: Vec<_> = battle
        .events()
        .iter()
        .enumerate()
        .filter_map(|(idx, event)| {
            (event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.reaver"))
            .then_some(idx)
        })
        .collect();
    assert!(
        attacks.len() >= 3,
        "Reaver (SPD 100) must act at least 3 times before SPD 25 allies"
    );

    // Turn 1: Skill01 狩猎之刃 (3 hits on 1 target, 25%/25%/50%, SP +10_000).
    let t1 = &battle.events()[attacks[0]..attacks[1]];
    let t1_hits: Vec<_> = t1
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.reaver") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(t1_hits.len(), 3, "Skill01 must deal 3 split hits");
    assert_eq!(t1_hits[0], t1_hits[1], "hits 1 and 2 must be equal (25%)");
    assert!(
        t1_hits[2].abs_diff(t1_hits[0] * 2) <= 2,
        "hit 3 (50%) must be 2x hit 1 (25%): {t1_hits:?}"
    );
    assert!(
        t1.iter().any(|event| {
            event.source_id.as_deref() == Some("enemy.reaver")
                && matches!(
                    event.kind,
                    EventKind::Energy {
                        before_milli,
                        after_milli,
                    } if after_milli.saturating_sub(before_milli) == 10_000
                )
        }),
        "Skill01 must grant exact 10_000 energy"
    );

    // Turn 2: Skill02 涡旋跃袭 (4-hit Blast, 20%/20%/20%/40%, SP +5_000 per target).
    let t2 = &battle.events()[attacks[1]..attacks[2]];
    let t2_energy: Vec<_> = t2
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Energy {
                before_milli,
                after_milli,
            } if event.source_id.as_deref() == Some("enemy.reaver") => {
                Some(after_milli.saturating_sub(before_milli))
            }
            _ => None,
        })
        .collect();
    assert!(
        t2_energy.len() >= 2,
        "Skill02 Blast must hit primary + adjacent"
    );
    assert!(
        t2_energy.iter().all(|&delta| delta == 5_000),
        "Skill02 Blast must grant exact 5_000 energy to each hit target: {t2_energy:?}"
    );
    let t2_hit_count = t2
        .iter()
        .filter(|event| {
            event.source_id.as_deref() == Some("enemy.reaver")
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
        t2_hit_count,
        t2_energy.len() * 4,
        "Skill02 must deal 4 split hits per target"
    );

    // Turn 3: back to 3-hit Skill01.
    let t3_end = attacks.get(3).copied().unwrap_or(battle.events().len());
    let t3_hit_count = battle.events()[attacks[2]..t3_end]
        .iter()
        .filter(|event| {
            event.source_id.as_deref() == Some("enemy.reaver")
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
        t3_hit_count, 3,
        "Turn 3 must return to 3-hit Skill01 狩猎之刃"
    );
}
