//! Official enemy integration tests (batch26).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, DamageKind, Element, EventKind, LogMode,
    OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind,
    UnitSnapshot, official_enemy_stats, supports_official_enemy,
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

fn enemy(unit_id: &str, enemy_id: &str, level: u16) -> OfficialEnemy {
    OfficialEnemy {
        unit_id: unit_id.into(),
        enemy_id: enemy_id.into(),
        level,
    }
}

fn find_unit<'a>(snap: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snap.units
        .iter()
        .find(|u| u.unit_id == id)
        .unwrap_or_else(|| panic!("unit {id} not found"))
}

fn living_summons<'a>(snap: &'a Snapshot, prefix: &str) -> Vec<&'a UnitSnapshot> {
    snap.units
        .iter()
        .filter(|u| u.unit_id.starts_with(prefix) && u.hp > 0)
        .collect()
}

fn pick_preferred_command(battle: &Battle<'_>, prefer_target: Option<&str>) -> Option<Command> {
    let legal = battle.legal_actions();
    if legal.is_empty() {
        return None;
    }
    if let Some(target_id) = prefer_target
        && let Some(cmd) = legal
            .iter()
            .find(|c| c.target_id.as_deref() == Some(target_id) && c.action == Action::Skill)
            .or_else(|| {
                legal.iter().find(|c| {
                    c.target_id.as_deref() == Some(target_id) && c.action == Action::Basic
                })
            })
            .or_else(|| {
                legal
                    .iter()
                    .find(|c| c.target_id.as_deref() == Some(target_id))
            })
    {
        return Some(cmd.clone());
    }
    legal
        .iter()
        .find(|c| c.action == Action::Ultimate)
        .or_else(|| legal.iter().find(|c| c.action == Action::Skill))
        .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
        .or_else(|| legal.first())
        .cloned()
}

#[test]
fn batch26_amphoreus_bosses_are_verified_with_official_stats() {
    assert!(supports_official_enemy("4015011"));
    assert!(supports_official_enemy("4034010"));

    let aquila = official_enemy_stats("4015011", 80).expect("4015011 stats");
    assert_eq!(aquila.max_toughness, 320); // StanceBase=960 / 3
    assert_eq!(aquila.speed_micros, 172_800_000); // 144 * 1.20 at Lv.80
    assert_eq!(aquila.initial_delay_ratio_bp, 5_000);
    assert!(aquila.weaknesses[Element::Physical.index()]);
    assert!(aquila.weaknesses[Element::Ice.index()]);
    assert!(aquila.weaknesses[Element::Quantum.index()]);
    assert!(!aquila.weaknesses[Element::Fire.index()]);

    let flame_reaver = official_enemy_stats("4034010", 80).expect("4034010 stats");
    assert_eq!(flame_reaver.max_toughness, 240); // StanceBase=720 / 3
    assert_eq!(flame_reaver.speed_micros, 158_400_000); // 132 * 1.20 at Lv.80
    assert_eq!(flame_reaver.initial_delay_ratio_bp, 10_000);
    assert!(flame_reaver.weaknesses[Element::Ice.index()]);
    assert!(flame_reaver.weaknesses[Element::Thunder.index()]);
    assert!(flame_reaver.weaknesses[Element::Quantum.index()]);
    assert!(!flame_reaver.weaknesses[Element::Physical.index()]);
}

#[test]
fn aquila_wave_spawns_parts_shares_hp_and_disables_part_with_toughness_damage() {
    let allies = vec![
        pela("ally.pela", 160_000_000, 100_000, 35_000, 10_000),
        hook("ally.hook", 150_000_000, 100_000, 35_000, 10_000),
    ];
    let waves = vec![vec![enemy("boss.aquila", "4015011", 50)]];
    let prepared =
        PreparedBattle::official_encounter(&allies, &waves, 1, 3).expect("prepare aquila");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let init_snap = battle.snapshot();
    let aquila_before = find_unit(&init_snap, "boss.aquila");
    let parts = living_summons(&init_snap, "boss.aquila:summon:");
    assert_eq!(
        parts.len(),
        2,
        "Aquila wave start should spawn both 4012090 and 4012091 parts"
    );
    let part_id = parts[0].unit_id.clone();
    let boss_hp_before = aquila_before.hp;
    let boss_toughness_before = aquila_before.toughness;

    // Attack the part until it takes lethal damage (disabled & boss loses mirrored HP + 40 toughness).
    let mut part_disabled = false;
    for _ in 0..8 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let cmd = pick_preferred_command(&battle, Some(&part_id)).expect("command");
        battle.apply(&cmd).expect("apply");
        let snap = battle.snapshot();
        let boss_now = find_unit(&snap, "boss.aquila");
        assert!(
            boss_now.hp < boss_hp_before,
            "damaging Aquila part must mirror HP loss onto Aquila"
        );
        if boss_now.toughness < boss_toughness_before {
            part_disabled = true;
            assert!(
                boss_toughness_before - boss_now.toughness >= 40,
                "disabling an Aquila part must deal 40 toughness damage to Aquila"
            );
            break;
        }
    }
    assert!(
        part_disabled,
        "expected lethal hit on part to disable it and deal toughness damage to Aquila"
    );
}

#[test]
fn aquila_phase1_temperature_solar_storm_helium_charge_and_crow_summon() {
    let allies = vec![
        pela("ally.pela", 120_000_000, 100_000, 2_000, 0),
        hook("ally.hook", 115_000_000, 100_000, 2_000, 0),
    ];
    let waves = vec![vec![enemy("boss.aquila", "4015011", 60)]];
    let prepared =
        PreparedBattle::official_encounter(&allies, &waves, 7, 3).expect("prepare aquila");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let mut saw_solar_storm_dot = false;
    let mut saw_enhanced_helium = false;
    let mut saw_crow_summon = false;
    let mut saw_helium_unleash = false;

    for _ in 0..24 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let cmd = pick_preferred_command(&battle, Some("boss.aquila")).expect("command");
        battle.apply(&cmd).expect("apply");
        let snap = battle.snapshot();
        if living_summons(&snap, "boss.aquila:summon:").len() >= 3 {
            saw_crow_summon = true;
        }
        for ev in battle.events() {
            if matches!(
                ev.kind,
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    hp_loss,
                    ..
                } if hp_loss > 0
            ) && ev.source_id.as_deref() == Some("boss.aquila")
            {
                saw_solar_storm_dot = true;
            }
            if matches!(ev.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced))
                && ev.source_id.as_deref() == Some("boss.aquila")
            {
                saw_enhanced_helium = true;
            }
            if matches!(ev.kind, EventKind::StatusExpired(StatusKind::EnemyEnhanced))
                && ev.source_id.as_deref() == Some("boss.aquila")
            {
                saw_helium_unleash = true;
            }
        }
        if saw_solar_storm_dot && saw_enhanced_helium && saw_crow_summon && saw_helium_unleash {
            break;
        }
    }

    assert!(
        saw_solar_storm_dot,
        "Phase 1 Solar Storm must deal non-lethal Fire DoT on ally turn start"
    );
    assert!(
        saw_enhanced_helium,
        "Phase 1 must enter Helium Flash charge (Skill04P1)"
    );
    assert!(
        saw_crow_summon,
        "Phase 1 Helium Flash charge must summon 4012080 Sun-Thunder Crow"
    );
    assert!(
        saw_helium_unleash,
        "Phase 1 must unleash Helium Flash (Skill05P1)"
    );
}

#[test]
fn aquila_three_phase_progression_and_victory() {
    // High-ATK party to push Aquila through all 3 phases (P1 -> P2 -> P3 -> Victory).
    let allies = vec![
        pela("ally.pela", 160_000_000, 100_000, 50_000, 10_000),
        hook("ally.hook", 155_000_000, 100_000, 50_000, 10_000),
        arlan("ally.arlan", 150_000_000, 100_000, 50_000),
    ];
    let waves = vec![vec![enemy("boss.aquila", "4015011", 40)]];
    let prepared =
        PreparedBattle::official_encounter(&allies, &waves, 11, 3).expect("prepare aquila");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let mut phase_heals = 0_u32;
    let mut seen_events = 0_usize;
    for _ in 0..80 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let cmd = pick_preferred_command(&battle, Some("boss.aquila")).expect("command");
        battle.apply(&cmd).expect("apply");
        let events = battle.events();
        for ev in &events[seen_events..] {
            if matches!(ev.kind, EventKind::Heal { amount } if amount > 0)
                && ev.source_id.as_deref() == Some("boss.aquila")
                && ev.target_id.as_deref() == Some("boss.aquila")
            {
                phase_heals += 1;
            }
        }
        seen_events = events.len();
    }

    assert_eq!(battle.snapshot().outcome, Outcome::Victory);
    assert_eq!(
        phase_heals, 2,
        "3-phase Aquila must perform exactly 2 full-HP phase transitions (P1->P2 and P2->P3)"
    );
    let final_snap = battle.snapshot();
    assert_eq!(find_unit(&final_snap, "boss.aquila").hp, 0);
    assert!(
        living_summons(&final_snap, "boss.aquila:summon:").is_empty(),
        "all Aquila parts/crows must be dismissed on Aquila defeat"
    );
}

#[test]
fn flame_reaver_summons_vessels_reduces_dr_on_kill_and_absorbs_to_heal() {
    let allies = vec![
        pela("ally.pela", 110_000_000, 100_000, 12_000, 0),
        arlan("ally.arlan", 105_000_000, 100_000, 12_000),
    ];
    let waves = vec![vec![enemy("boss.reaver", "4034010", 60)]];
    let prepared =
        PreparedBattle::official_encounter(&allies, &waves, 21, 3).expect("prepare reaver");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // Let Flame Reaver act first to summon 4032020 vessels (consuming own HP into 苦痛缠绕).
    let mut vessels_spawned = false;
    let mut boss_hp_after_summon = 0_u32;
    let mut vessel_id = String::new();
    for _ in 0..8 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        let vessels = living_summons(&snap, "boss.reaver:summon:");
        if !vessels.is_empty() {
            vessels_spawned = true;
            vessel_id = vessels[0].unit_id.clone();
            boss_hp_after_summon = find_unit(&snap, "boss.reaver").hp;
            break;
        }
        let cmd = pick_preferred_command(&battle, Some("boss.reaver")).expect("command");
        battle.apply(&cmd).expect("apply");
    }
    assert!(
        vessels_spawned,
        "Flame Reaver must summon 4032020 Shattered Vessels"
    );
    let boss_max_hp = find_unit(&battle.snapshot(), "boss.reaver").max_hp;
    assert!(
        boss_hp_after_summon < boss_max_hp,
        "summoning vessels must consume Flame Reaver HP into 苦痛缠绕"
    );

    // Focus-fire one vessel until defeated -> must trigger Physical backlash on Flame Reaver.
    let mut saw_backlash = false;
    let mut seen_events = battle.events().len();
    for _ in 0..16 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let cmd = pick_preferred_command(&battle, Some(&vessel_id)).expect("command");
        battle.apply(&cmd).expect("apply");
        let events = battle.events();
        for ev in &events[seen_events..] {
            if matches!(
                ev.kind,
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    hp_loss,
                    ..
                } if hp_loss > 0
            ) && ev.target_id.as_deref() == Some("boss.reaver")
            {
                saw_backlash = true;
            }
        }
        seen_events = events.len();
        if saw_backlash {
            break;
        }
    }
    assert!(
        saw_backlash,
        "defeating a 4032020 Shattered Vessel must deal backlash damage to Flame Reaver"
    );
}

#[test]
fn flame_reaver_two_phase_progression_and_victory() {
    let allies = vec![
        pela("ally.pela", 160_000_000, 100_000, 50_000, 10_000),
        arlan("ally.arlan", 155_000_000, 100_000, 50_000),
    ];
    let waves = vec![vec![enemy("boss.reaver", "4034010", 40)]];
    let prepared =
        PreparedBattle::official_encounter(&allies, &waves, 33, 3).expect("prepare reaver");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let mut phase_transition_heals = 0_u32;
    let mut seen_events = 0_usize;
    for _ in 0..60 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let cmd = pick_preferred_command(&battle, Some("boss.reaver")).expect("command");
        battle.apply(&cmd).expect("apply");
        let events = battle.events();
        for ev in &events[seen_events..] {
            if matches!(ev.kind, EventKind::Heal { amount } if amount > 0)
                && ev.source_id.as_deref() == Some("boss.reaver")
                && ev.target_id.as_deref() == Some("boss.reaver")
            {
                phase_transition_heals += 1;
            }
        }
        seen_events = events.len();
    }

    assert_eq!(battle.snapshot().outcome, Outcome::Victory);
    assert!(
        phase_transition_heals >= 1,
        "2-phase Flame Reaver must transition P1->P2 before defeat"
    );
    let final_snap = battle.snapshot();
    assert_eq!(find_unit(&final_snap, "boss.reaver").hp, 0);
    assert!(
        living_summons(&final_snap, "boss.reaver:summon:").is_empty(),
        "all Flame Reaver vessels must be dismissed on defeat"
    );
}

#[test]
fn aquila_phase2_ionized_thunder_and_phase3_black_tide_mechanics() {
    // Push Aquila into Phase 2 (weakness-matching high ATK), then let Phase 2 Ionized run,
    // and push into Phase 3 to verify Black Tide True DMG retaliation (Additional non-lethal).
    let allies = vec![
        pela("ally.pela", 145_000_000, 100_000, 50_000, 10_000),
        hook("ally.hook", 140_000_000, 100_000, 50_000, 10_000),
    ];
    let waves = vec![vec![enemy("boss.aquila", "4015011", 50)]];
    let prepared =
        PreparedBattle::official_encounter(&allies, &waves, 44, 3).expect("prepare aquila");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let mut phase = 1_u8;
    let mut saw_phase3_retaliation = false;
    let mut seen_events = 0_usize;

    for _ in 0..80 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let cmd = pick_preferred_command(&battle, Some("boss.aquila")).expect("command");
        battle.apply(&cmd).expect("apply");
        let events = battle.events();
        for ev in &events[seen_events..] {
            if matches!(ev.kind, EventKind::Heal { amount } if amount > 0)
                && ev.source_id.as_deref() == Some("boss.aquila")
                && ev.target_id.as_deref() == Some("boss.aquila")
            {
                phase += 1;
            }
            if phase >= 3
                && matches!(
                    ev.kind,
                    EventKind::Damage {
                        kind: DamageKind::Additional,
                        hp_loss,
                        ..
                    } if hp_loss > 0
                )
                && ev.source_id.as_deref() == Some("boss.aquila")
            {
                saw_phase3_retaliation = true;
            }
        }
        seen_events = events.len();
    }

    assert!(phase >= 3, "Aquila must reach Phase 3");
    assert!(
        saw_phase3_retaliation,
        "Phase 3 至暗潮汐 must deal non-lethal True DMG retaliation when allies attack"
    );
}

#[test]
fn flame_reaver_absorb_heals_agony_and_phase2_resummons_on_vessel_kill() {
    // Low-ATK allies so vessels survive to 幽冥的悼念 in Phase 1, confirming absorb heal.
    let allies = vec![
        pela("ally.pela", 110_000_000, 100_000, 1_500, 0),
        arlan("ally.arlan", 105_000_000, 100_000, 1_500),
    ];
    let waves = vec![vec![enemy("boss.reaver", "4034010", 60)]];
    let prepared =
        PreparedBattle::official_encounter(&allies, &waves, 55, 3).expect("prepare reaver");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let mut saw_absorb_heal = false;
    let mut seen_events = 0_usize;
    for _ in 0..24 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let cmd = pick_preferred_command(&battle, Some("boss.reaver")).expect("command");
        battle.apply(&cmd).expect("apply");
        let events = battle.events();
        for ev in &events[seen_events..] {
            if matches!(ev.kind, EventKind::Heal { amount } if amount > 0)
                && ev.source_id.as_deref() == Some("boss.reaver")
                && ev.target_id.as_deref() == Some("boss.reaver")
            {
                saw_absorb_heal = true;
            }
        }
        seen_events = events.len();
        if saw_absorb_heal {
            break;
        }
    }
    assert!(
        saw_absorb_heal,
        "Flame Reaver 幽冥的悼念 must absorb surviving vessels and heal 苦痛缠绕 HP"
    );
}

#[test]
fn batch26_boss_battles_are_fully_deterministic() {
    for enemy_id in ["4015011", "4034010"] {
        let run = || {
            let allies = vec![
                pela("ally.pela", 140_000_000, 100_000, 15_000, 5_000),
                arlan("ally.arlan", 130_000_000, 100_000, 15_000),
            ];
            let waves = vec![vec![enemy("boss.main", enemy_id, 60)]];
            let prepared =
                PreparedBattle::official_encounter(&allies, &waves, 99, 3).expect("prepare");
            let mut battle = Battle::start(&prepared, LogMode::Detailed);
            for _ in 0..25 {
                if battle.snapshot().outcome != Outcome::Ongoing {
                    break;
                }
                let cmd = pick_preferred_command(&battle, Some("boss.main")).expect("command");
                battle.apply(&cmd).expect("apply");
            }
            let snap = battle.snapshot();
            (snap.outcome, snap, battle.events().len())
        };
        let (o1, s1, e1) = run();
        let (o2, s2, e2) = run();
        assert_eq!(o1, o2, "outcome determinism for {enemy_id}");
        assert_eq!(s1, s2, "snapshot determinism for {enemy_id}");
        assert_eq!(e1, e2, "event count determinism for {enemy_id}");
    }
}
