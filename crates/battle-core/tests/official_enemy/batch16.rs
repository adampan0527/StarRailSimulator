//! Official enemy integration tests (batch16).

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

fn natasha(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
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

fn unit<'a>(snapshot: &'a Snapshot, unit_id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|unit| unit.unit_id == unit_id)
        .unwrap_or_else(|| panic!("missing unit {unit_id}"))
}

fn basic_first_enemy(battle: &mut Battle<'_>) {
    let cmd = battle
        .legal_actions()
        .into_iter()
        .find(|cmd| cmd.action == Action::Basic)
        .expect("expected Basic action");
    battle.apply(&cmd).unwrap();
}

fn basic_target(battle: &mut Battle<'_>, target_id: &str) {
    let cmd = battle
        .legal_actions()
        .into_iter()
        .find(|cmd| cmd.action == Action::Basic && cmd.target_id.as_deref() == Some(target_id))
        .unwrap_or_else(|| panic!("expected Basic targeting {target_id}"));
    battle.apply(&cmd).unwrap();
}

#[test]
fn batch16_elite_stats_match_470_catalog() {
    for id in ["4033010", "4033020", "4033030", "4053020"] {
        assert!(
            supports_official_enemy(id),
            "expected {id} to be verified in Batch 16"
        );
    }

    let devourer = official_enemy_stats("4033010", 80).unwrap();
    assert_eq!(devourer.max_toughness, 160);
    assert_eq!(devourer.effect_resistance_bp, 3_000);
    assert_eq!(devourer.speed_micros, 144_000_000); // 120 * 1.20
    assert!(devourer.weaknesses[Element::Physical.index()]);
    assert!(devourer.weaknesses[Element::Wind.index()]);
    assert!(devourer.weaknesses[Element::Quantum.index()]);
    assert_eq!(devourer.resist_bp[Element::Physical.index()], 0);
    assert_eq!(devourer.resist_bp[Element::Fire.index()], 2_000);

    let claymore = official_enemy_stats("4033020", 80).unwrap();
    assert_eq!(claymore.max_toughness, 160);
    assert_eq!(claymore.effect_resistance_bp, 3_000);
    assert_eq!(claymore.speed_micros, 158_400_000); // 132 * 1.20
    assert!(claymore.weaknesses[Element::Physical.index()]);
    assert!(claymore.weaknesses[Element::Thunder.index()]);
    assert!(claymore.weaknesses[Element::Wind.index()]);
    assert_eq!(claymore.resist_bp[Element::Thunder.index()], 0);
    assert_eq!(claymore.resist_bp[Element::Quantum.index()], 2_000);

    let griffin = official_enemy_stats("4033030", 80).unwrap();
    assert_eq!(griffin.max_toughness, 160);
    assert_eq!(griffin.effect_resistance_bp, 3_000);
    assert_eq!(griffin.speed_micros, 172_800_000); // 144 * 1.20
    assert!(griffin.weaknesses[Element::Physical.index()]);
    assert!(griffin.weaknesses[Element::Fire.index()]);
    assert!(griffin.weaknesses[Element::Quantum.index()]);
    assert_eq!(griffin.resist_bp[Element::Fire.index()], 0);
    assert_eq!(griffin.resist_bp[Element::Wind.index()], 2_000);

    let unicorn = official_enemy_stats("4053020", 80).unwrap();
    assert_eq!(unicorn.max_toughness, 160);
    assert_eq!(unicorn.effect_resistance_bp, 3_000);
    assert_eq!(unicorn.speed_micros, 198_000_000); // 165 * 1.20
    assert!(unicorn.weaknesses[Element::Fire.index()]);
    assert!(unicorn.weaknesses[Element::Ice.index()]);
    assert!(unicorn.weaknesses[Element::Thunder.index()]);
    assert_eq!(unicorn.resist_bp[Element::Ice.index()], 0);
    assert_eq!(unicorn.resist_bp[Element::Quantum.index()], 2_000);
}

#[test]
fn black_tide_devourer_full_cycle_corrosion_absorb_charge_and_surge() {
    let team = vec![
        arlan("ally_a", 80_000_000, 25_000, 100),
        pela("ally_b", 75_000_000, 25_000, 100),
        natasha("ally_c", 70_000_000, 25_000, 100),
    ];
    let waves = vec![vec![enemy("devourer", "4033010", 80)]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 202_601, 3).unwrap();
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // Enemy acts first (158.4 SPD vs 80 SPD allies):
    // Turn 1: Skill01 (1 hit) + Skill02 (5 bounce hits) = 6 EnemyAttack events.
    let t1_attacks = battle
        .events()
        .iter()
        .filter(|e| e.kind == EventKind::EnemyAttack && e.source_id.as_deref() == Some("devourer"))
        .count();
    assert_eq!(
        t1_attacks, 6,
        "Turn 1 should execute Skill01 (1) + Skill02 (5 bounce hits)"
    );

    let mut saw_enhanced_applied = false;
    let mut saw_enhanced_expired = false;
    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        if battle.events().iter().any(|e| {
            e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                && e.target_id.as_deref() == Some("devourer")
        }) {
            saw_enhanced_applied = true;
        }
        if battle.events().iter().any(|e| {
            e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                && e.target_id.as_deref() == Some("devourer")
        }) {
            saw_enhanced_expired = true;
            break;
        }
        basic_first_enemy(&mut battle);
    }
    assert!(
        saw_enhanced_applied,
        "Devourer should reach Charge_Complete / Charge_Enhance after absorbing Corrosion"
    );
    assert!(
        saw_enhanced_expired,
        "Devourer should cast Skill05 浑流奔涌 and clear Charge_Complete"
    );
}

#[test]
fn black_tide_devourer_skill06_self_def_down_when_no_corrosion() {
    let team = vec![
        natasha("healer", 130_000_000, 25_000, 1_000),
        pela("tester", 125_000_000, 25_000, 2_000),
    ];
    let waves = vec![vec![enemy("devourer", "4033010", 80)]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 202_602, 3).unwrap();
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // Measure baseline Pela Basic damage before Skill06
    let mut baseline_dmg = None;
    let mut saw_self_def_down = false;
    for _ in 0..12 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        if battle.events().iter().any(|e| {
            e.kind == EventKind::StatusApplied(StatusKind::DefenseDown)
                && e.source_id.as_deref() == Some("devourer")
                && e.target_id.as_deref() == Some("devourer")
        }) {
            saw_self_def_down = true;
            break;
        }
        let actions = battle.legal_actions();
        let actor_id = actions[0].actor_id.clone();
        if actor_id == "healer" {
            if let Some(ult) = actions.iter().find(|c| c.action == Action::Ultimate) {
                battle.apply(ult).unwrap();
            } else if let Some(skill) = actions.iter().find(|c| {
                c.action == Action::Skill
                    && c.target_id.as_deref().is_some_and(|tid| {
                        let snap = battle.snapshot();
                        let u = unit(&snap, tid);
                        u.hp < u.max_hp
                    })
            }) {
                battle.apply(skill).unwrap();
            } else {
                basic_first_enemy(&mut battle);
            }
        } else {
            let start = battle.events().len();
            basic_first_enemy(&mut battle);
            if baseline_dmg.is_none() {
                baseline_dmg = battle.events()[start..].iter().find_map(|e| match e.kind {
                    EventKind::Damage {
                        amount,
                        kind: DamageKind::Direct,
                        ..
                    } if e.source_id.as_deref() == Some("tester") => Some(amount),
                    _ => None,
                });
            }
        }
    }
    let baseline = baseline_dmg.expect("expected baseline damage from tester");
    assert!(
        saw_self_def_down,
        "Devourer should cast Skill06 (-30% DEF self) when 0 allies have Corrosion"
    );

    let mut boosted_dmg = None;
    for _ in 0..4 {
        let actions = battle.legal_actions();
        if actions.is_empty() {
            break;
        }
        if actions[0].actor_id == "tester" {
            let start = battle.events().len();
            basic_first_enemy(&mut battle);
            boosted_dmg = battle.events()[start..].iter().find_map(|e| match e.kind {
                EventKind::Damage {
                    amount,
                    kind: DamageKind::Direct,
                    ..
                } if e.source_id.as_deref() == Some("tester") => Some(amount),
                _ => None,
            });
            break;
        }
        basic_first_enemy(&mut battle);
    }
    let boosted = boosted_dmg.expect("expected boosted damage during self DEF down");
    assert!(
        boosted > baseline,
        "Self -30% DEF from Skill06 should increase ally damage: {boosted} > {baseline}"
    );
}

fn claymore_advance_to_duel(battle: &mut Battle) -> (String, Option<u32>) {
    // Advance until Claymore casts Skill02 (TargetLock applied to one ally)
    let mut duelist_id: Option<String> = None;
    let mut outsider_pre_duel_dmg: Option<u32> = None;
    for _ in 0..8 {
        if let Some(lock_evt) = battle.events().iter().find(|e| {
            e.kind == EventKind::StatusApplied(StatusKind::TargetLock)
                && e.source_id.as_deref() == Some("claymore")
        }) {
            duelist_id = lock_evt.target_id.clone();
            break;
        }
        let actions = battle.legal_actions();
        let actor = actions[0].actor_id.clone();
        let start = battle.events().len();
        basic_target(battle, "claymore");
        if actor == "outsider" && outsider_pre_duel_dmg.is_none() {
            outsider_pre_duel_dmg = battle.events()[start..].iter().find_map(|e| match e.kind {
                EventKind::Damage {
                    amount,
                    kind: DamageKind::Direct,
                    ..
                } if e.source_id.as_deref() == Some("outsider")
                    && e.target_id.as_deref() == Some("claymore") =>
                {
                    Some(amount)
                }
                _ => None,
            });
        }
    }
    let locked_ally = duelist_id.expect("Claymore should initiate Duel on Turn 2");
    (locked_ally, outsider_pre_duel_dmg)
}

fn claymore_verify_taunt_and_dr(
    battle: &mut Battle,
    locked_ally: &str,
    outsider_pre_duel_dmg: Option<u32>,
) {
    let other_ally = if locked_ally == "duelist" {
        "outsider"
    } else {
        "duelist"
    };

    let mut checked_taunt = false;
    let mut checked_outsider_dr = false;
    for _ in 0..4 {
        let actions = battle.legal_actions();
        let actor = actions[0].actor_id.clone();
        if actor == locked_ally && !checked_taunt {
            let err = battle.apply(&Command {
                decision_index: battle.snapshot().decision_index,
                actor_id: locked_ally.to_owned(),
                action: Action::Basic,
                target_id: Some("grunt".into()),
            });
            assert_eq!(
                err,
                Err(BattleError::InvalidTarget),
                "Dueled ally ({locked_ally}) must be forced to target Claymore; turns={:?}",
                battle
                    .events()
                    .iter()
                    .filter(|e| matches!(
                        e.kind,
                        EventKind::TurnStarted
                            | EventKind::StatusApplied(StatusKind::TargetLock)
                            | EventKind::StatusExpired(StatusKind::TargetLock)
                            | EventKind::Action(_)
                    ))
                    .collect::<Vec<_>>()
            );
            checked_taunt = true;
            basic_target(battle, "claymore");
        } else if actor == other_ally && !checked_outsider_dr {
            let start = battle.events().len();
            basic_target(battle, "claymore");
            let duel_dmg = battle.events()[start..]
                .iter()
                .find_map(|e| match e.kind {
                    EventKind::Damage {
                        amount,
                        kind: DamageKind::Direct,
                        ..
                    } if e.source_id.as_deref() == Some(other_ally)
                        && e.target_id.as_deref() == Some("claymore") =>
                    {
                        Some(amount)
                    }
                    _ => None,
                })
                .expect("expected outsider damage during Duel");
            if let Some(pre) = outsider_pre_duel_dmg
                && other_ally == "outsider"
            {
                assert!(
                    duel_dmg < pre * 60 / 100,
                    "Outsider damage during Duel should be reduced by 50%: duel={duel_dmg}, pre={pre}"
                );
            }
            checked_outsider_dr = true;
        } else {
            basic_target(battle, "claymore");
        }
        if checked_taunt && checked_outsider_dr {
            break;
        }
    }
    assert!(checked_taunt, "should have verified Duel taunt restriction");
}

#[test]
fn black_tide_claymore_duel_taunt_dr_and_break_victory() {
    let team = vec![
        arlan("duelist", 120_000_000, 25_000, 8_000),
        pela("outsider", 115_000_000, 25_000, 1_500),
    ];
    let waves = vec![vec![
        enemy("claymore", "4033020", 80),
        enemy("grunt", "4032050", 80),
    ]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 202_603, 3).unwrap();
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let (locked_ally, outsider_pre_duel_dmg) = claymore_advance_to_duel(&mut battle);
    claymore_verify_taunt_and_dr(&mut battle, &locked_ally, outsider_pre_duel_dmg);

    // Continue attacking Claymore with Thunder Skill/Basic until Duel ends via Break or 30% HP threshold
    let mut duel_won_buff = false;
    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        if battle.events().iter().any(|e| {
            e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                && e.source_id.as_deref() == Some("claymore")
                && e.target_id.as_deref() != Some("claymore")
        }) {
            duel_won_buff = true;
            break;
        }
        let actions = battle.legal_actions();
        if let Some(cmd) = actions.iter().find(|c| {
            (c.action == Action::Ultimate || c.action == Action::Skill)
                && c.target_id.as_deref() == Some("claymore")
        }) {
            battle.apply(cmd).unwrap();
        } else {
            basic_target(&mut battle, "claymore");
        }
    }
    assert!(
        duel_won_buff,
        "Breaking Claymore or depleting 30% Max HP during Duel should grant party-wide DeadLock_Win (+20% DMG)"
    );
}

#[test]
fn black_sun_griffin_summons_shadow_archers_followups_deathrattle_and_heat_death() {
    let team = vec![
        arlan("ally_a", 100_000_000, 25_000, 50_000),
        pela("ally_b", 95_000_000, 25_000, 100),
    ];
    let waves = vec![vec![enemy("griffin", "4033030", 80)]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 202_604, 3).unwrap();
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // After Griffin's Turn 1 (190.08 SPD vs 100 SPD allies), 2 Shadow Archers should be alive!
    let snap = battle.snapshot();
    let living_shadows: Vec<_> = snap
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("griffin:summon:") && u.hp > 0)
        .collect();
    assert_eq!(
        living_shadows.len(),
        2,
        "Griffin Turn 1 Skill02 should summon 2 Shadow Archers"
    );

    // Verify Shadow Archer 70% Max HP scaling against base 4032050 Lv.80 HP
    let base_archer = official_enemy_stats("4032050", 80).unwrap();
    let expected_shadow_hp = u64::from(base_archer.hp) * 7_000 / 10_000;
    assert_eq!(
        u64::from(living_shadows[0].hp),
        expected_shadow_hp,
        "Shadow Archer should spawn with 70% Max HP"
    );

    // Kill one Shadow Archer with ally_a (20,000 ATK) and verify Griffin loses 12% Max HP!
    let griffin_hp_before = unit(&snap, "griffin").hp;
    let griffin_max_hp = unit(&snap, "griffin").max_hp;
    let shadow_id = living_shadows[0].unit_id.clone();
    for _ in 0..6 {
        if unit(&battle.snapshot(), &shadow_id).hp == 0 {
            break;
        }
        basic_target(&mut battle, &shadow_id);
    }
    assert_eq!(
        unit(&battle.snapshot(), &shadow_id).hp,
        0,
        "Shadow Archer should be defeated"
    );
    let griffin_hp_after = unit(&battle.snapshot(), "griffin").hp;
    let expected_loss = u32::try_from(u64::from(griffin_max_hp) * 1_200 / 10_000).unwrap();
    assert_eq!(
        griffin_hp_before.saturating_sub(griffin_hp_after),
        expected_loss,
        "Defeating a Shadow Archer must cause Griffin to lose 12% of its Max HP"
    );

    // Step through Griffin's Turn 2 (Skill01 + surviving Shadow Archer follow-up + Skill03)
    // and Turn 3 (Skill04 4-hit AoE Heat Death).
    let mut saw_shadow_followup = false;
    let mut saw_heat_death_4hit = false;
    for _ in 0..10 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let start = battle.events().len();
        basic_target(&mut battle, "griffin");
        let slice = &battle.events()[start..];
        if slice.iter().any(|e| {
            e.kind == EventKind::EnemyAttack
                && e.source_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("griffin:summon:"))
        }) {
            saw_shadow_followup = true;
        }
        let griffin_hits = slice
            .iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                ) && e.source_id.as_deref() == Some("griffin")
            })
            .count();
        if griffin_hits >= 8 {
            saw_heat_death_4hit = true;
            break;
        }
    }
    assert!(
        saw_shadow_followup,
        "Surviving Shadow Archer should execute follow-up AoE after Griffin attacks"
    );
    assert!(
        saw_heat_death_4hit,
        "Griffin should execute 4-hit AoE Skill04 热寂颂歌 after Skill03 charge"
    );
}

#[test]
fn hurricane_mother_gestation_parturition_ultra_ready_and_toughness_unlock() {
    let team = vec![
        arlan("ally_a", 120_000_000, 25_000, 100),
        pela("ally_b", 115_000_000, 25_000, 100),
    ];
    let waves = vec![vec![enemy("unicorn", "4053020", 80)]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 202_605, 3).unwrap();
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // Advance until Unicorn finishes Gestation + both Parturitions and spawns 4x 4052020
    let mut saw_4_summons = false;
    let mut saw_5hit_skill04 = false;
    for _ in 0..16 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let start = battle.events().len();
        basic_target(&mut battle, "unicorn");
        let snap = battle.snapshot();
        let living_mirages = snap
            .units
            .iter()
            .filter(|u| u.unit_id.starts_with("unicorn:summon:") && u.hp > 0)
            .count();
        if living_mirages == 4 {
            saw_4_summons = true;
            let base_mirage = official_enemy_stats("4052020", 80).unwrap();
            let first_mirage = snap
                .units
                .iter()
                .find(|u| u.unit_id.starts_with("unicorn:summon:") && u.hp > 0)
                .unwrap();
            assert!(
                first_mirage.hp <= base_mirage.hp / 2 + 1,
                "Weakened 4052020 should spawn at 50% Max HP"
            );
        }
        let unicorn_hits = battle.events()[start..]
            .iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                ) && e.source_id.as_deref() == Some("unicorn")
            })
            .count();
        if unicorn_hits >= 10 {
            saw_5hit_skill04 = true;
            break;
        }
    }
    assert!(
        saw_4_summons,
        "Unicorn should summon 4 weakened 4052020 across 2 Parturition casts"
    );
    assert!(
        saw_5hit_skill04,
        "Unicorn should cast 5-hit AoE Skill04 雨自初生便落坠 while in UltraReady"
    );

    // While 4052020 are alive in UltraReady, Unicorn's Toughness is locked (Thunder Basic should not reduce it)
    let tough_before = unit(&battle.snapshot(), "unicorn").toughness;
    basic_target(&mut battle, "unicorn");
    let tough_after = unit(&battle.snapshot(), "unicorn").toughness;
    assert_eq!(
        tough_after, tough_before,
        "Unicorn's Toughness must be locked while 4052020 remain alive in UltraReady"
    );
}

#[test]
fn batch16_log_mode_off_matches_detailed_determinism() {
    for (seed, enemy_id) in [
        (202_611, "4033010"),
        (202_612, "4033020"),
        (202_613, "4033030"),
        (202_614, "4053020"),
    ] {
        let team = vec![
            arlan("ally_a", 130_000_000, 25_000, 1_500),
            pela("ally_b", 125_000_000, 25_000, 1_500),
        ];
        let waves = vec![vec![enemy("boss", enemy_id, 80)]];
        let prepared = PreparedBattle::official_encounter(&team, &waves, seed, 3).unwrap();
        let mut detailed = Battle::start(&prepared, LogMode::Detailed);
        let mut off = Battle::start(&prepared, LogMode::Off);

        for _ in 0..10 {
            if detailed.outcome() != Outcome::Ongoing {
                break;
            }
            let cmd = detailed.legal_actions()[0].clone();
            detailed.apply(&cmd).unwrap();
            off.apply(&cmd).unwrap();
            assert_eq!(
                detailed.snapshot(),
                off.snapshot(),
                "LogMode::Off snapshot diverged from LogMode::Detailed for {enemy_id}"
            );
        }
        assert!(off.events().is_empty());
    }
}
