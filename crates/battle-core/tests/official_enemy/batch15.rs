//! Official enemy integration tests (batch15).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, DamageKind, Element, EventKind, LogMode,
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

fn official_enemy(unit_id: &str, enemy_id: &str, level: u16) -> OfficialEnemy {
    OfficialEnemy {
        unit_id: unit_id.into(),
        enemy_id: enemy_id.into(),
        level,
    }
}

fn unit<'a>(snap: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snap.units
        .iter()
        .find(|u| u.unit_id == id)
        .unwrap_or_else(|| panic!("missing unit {id}"))
}

fn step_basic(battle: &mut Battle<'_>) {
    let legal = battle.legal_actions();
    let cmd = legal
        .iter()
        .find(|c| c.action == Action::Basic)
        .or_else(|| legal.first())
        .expect("legal action")
        .clone();
    battle.apply(&cmd).expect("apply basic");
}

fn step_basic_on(battle: &mut Battle<'_>, target_id: &str) {
    let legal = battle.legal_actions();
    let cmd = legal
        .iter()
        .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some(target_id))
        .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
        .or_else(|| legal.first())
        .expect("legal action")
        .clone();
    battle.apply(&cmd).expect("apply basic on target");
}

#[test]
fn batch15_support_and_exact_4_7_0_stats() {
    let ids = ["4013010", "4023010", "4023020", "4053010", "4063010"];
    for id in ids {
        assert!(
            supports_official_enemy(id),
            "Batch 15 enemy {id} must be supported"
        );
    }

    // Element order: [Physical, Wind, Ice, Thunder, Fire, Imaginary, Quantum]
    // Level 80 speedRatio = 1.2 for hardLevelGroup 1.
    // 4013010 天谴先锋 (Level 80): hpBase=1674, atk=18, def=210, spd=132*1.2=158.4, stance=480 (160 toughness), Ice/Thunder/Quantum
    let claymore = official_enemy_stats("4013010", 80).expect("4013010 stats");
    assert_eq!(claymore.max_toughness, 160);
    assert_eq!(
        claymore.weaknesses,
        [false, false, true, true, false, false, true]
    );
    assert_eq!(claymore.speed_micros, 158_400_000);
    assert_eq!(claymore.hp, 247_770);

    // 4023010 正阳狮鹫 (Level 80): hpBase=1209, spd=120*1.2=144.0, stance=480 (160 toughness), Physical/Quantum/Imaginary
    let griffin = official_enemy_stats("4023010", 80).expect("4023010 stats");
    assert_eq!(griffin.max_toughness, 160);
    assert_eq!(
        griffin.weaknesses,
        [true, false, false, false, false, true, true]
    );
    assert_eq!(griffin.speed_micros, 144_000_000);

    // 4023020 月夜天马 (Level 80): hpBase=1023, spd=100*1.2=120.0, stance=480 (160 toughness), Fire/Quantum/Imaginary
    let unicorn = official_enemy_stats("4023020", 80).expect("4023020 stats");
    assert_eq!(unicorn.max_toughness, 160);
    assert_eq!(
        unicorn.weaknesses,
        [false, false, false, false, true, true, true]
    );
    assert_eq!(unicorn.speed_micros, 120_000_000);

    // 4053010 波涛夫人 (Level 80): hpBase=1395, spd=144*1.2=172.8, stance=540 (180 toughness), Physical/Fire/Thunder
    let manta = official_enemy_stats("4053010", 80).expect("4053010 stats");
    assert_eq!(manta.max_toughness, 180);
    assert_eq!(
        manta.weaknesses,
        [true, false, false, true, true, false, false]
    );
    assert_eq!(manta.speed_micros, 172_800_000);

    // 4063010 金血忆灵•翼蛇形 (Level 80): hpBase=1488, spd=120*1.2=144.0, stance=480 (160 toughness), Physical/Fire/Ice
    let serpent = official_enemy_stats("4063010", 80).expect("4063010 stats");
    assert_eq!(serpent.max_toughness, 160);
    assert_eq!(
        serpent.weaknesses,
        [true, false, true, false, true, false, false]
    );
    assert_eq!(serpent.speed_micros, 144_000_000);
}

#[test]
fn claymore_4013010_war_armor_summon_and_shared_bloodbath_cycle() {
    // Slow tanky party so Claymore completes its full 3-turn cycle:
    // Turn 1: Skill01 (left-3 formation blast) + Skill05 (summons 2x 4012010)
    // Turn 2: Skill02 (right-3 formation blast) + Skill03 (Charge, disables OneMorePerTurn)
    // Turn 3: Skill04 (sacrifices 2 summons, deals shared AoE Imaginary + Vulnerability)
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.1", 60_000_000, 50_000, 500),
            pela("ally.2", 59_000_000, 50_000, 500),
            hook("ally.3", 58_000_000, 50_000, 500),
            herta("ally.4", 57_000_000, 50_000, 500),
        ],
        &[vec![official_enemy("enemy.claymore", "4013010", 80)]],
        42,
        3,
    )
    .expect("plan");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Claymore (174.24 SPD) acts before our 60 SPD party!
    // After Battle::start, Claymore has taken Turn 1 (Skill01 + Skill05 summoning 2x 4012010).
    let snap1 = battle.snapshot();
    let summons_alive = snap1
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("enemy.claymore:summon:") && u.hp > 0)
        .count();
    assert_eq!(
        summons_alive, 2,
        "Claymore Turn 1 Action 2 (Skill05) should summon 2x 4012010"
    );

    // Advance until Claymore finishes Turn 3 (Skill04 sacrifices summons and applies Vulnerability).
    let mut saw_charge = false;
    let mut saw_bloodbath_vuln = false;
    let mut saw_summon_sacrificed = false;
    for _ in 0..24 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let log = battle.events();
        if log.iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.claymore")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }) {
            saw_charge = true;
        }
        if log.iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.claymore")
                && e.kind == EventKind::StatusApplied(StatusKind::Vulnerability)
        }) {
            saw_bloodbath_vuln = true;
        }
        if log.iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.claymore")
                && e.kind == EventKind::UnitDefeated
                && e.target_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("enemy.claymore:summon:"))
        }) {
            saw_summon_sacrificed = true;
            break;
        }
        step_basic_on(&mut battle, "enemy.claymore");
    }
    assert!(
        saw_charge,
        "Claymore should enter Charge on Turn 2 Action 2 (Skill03)"
    );
    assert!(
        saw_bloodbath_vuln,
        "Claymore Skill04 should apply Vulnerability to all allies"
    );
    assert!(
        saw_summon_sacrificed,
        "Claymore Skill04 should sacrifice summoned 4012010 soldiers"
    );
}

#[test]
fn claymore_4013010_war_armor_6_layers_break() {
    // Fast allies attack Claymore 6 times before its Turn 1 (63.1 AV) to break its 6-layer War Armor.
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.1", 350_000_000, 50_000, 100),
            pela("ally.2", 340_000_000, 50_000, 100),
            hook("ally.3", 330_000_000, 50_000, 100),
            herta("ally.4", 320_000_000, 50_000, 100),
        ],
        &[vec![official_enemy("enemy.claymore", "4013010", 80)]],
        7,
        3,
    )
    .expect("plan");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let initial_hp = unit(&battle.snapshot(), "enemy.claymore").hp;
    for _ in 0..6 {
        step_basic_on(&mut battle, "enemy.claymore");
    }
    let after_6_hits_hp = unit(&battle.snapshot(), "enemy.claymore").hp;
    // Breaking 6-layer War Armor deals 15% Max HP Imaginary Additional DMG (>> our 100-ATK basics!).
    let hp_lost = initial_hp - after_6_hits_hp;
    assert!(
        hp_lost > initial_hp / 10,
        "Breaking 6-layer War Armor should deal ~15% Max HP damage, lost {hp_lost}/{initial_hp}"
    );
}

#[test]
fn sun_griffin_4023010_summon_sun_mark_detonation_and_kill_dispel() {
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.1", 50_000_000, 50_000, 100),
            pela("ally.2", 49_000_000, 50_000, 100),
            hook("ally.3", 48_000_000, 50_000, 100),
            herta("ally.4", 47_000_000, 50_000, 100),
        ],
        &[vec![official_enemy("enemy.griffin", "4023010", 80)]],
        11,
        3,
    )
    .expect("plan");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Griffin has initialDelayRatio = 0.5 -> acts at ~31.5 AV (well before 50 SPD allies at 200 AV).
    let snap1 = battle.snapshot();
    let harpies: Vec<_> = snap1
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("enemy.griffin:summon:") && u.hp > 0)
        .collect();
    assert_eq!(
        harpies.len(),
        4,
        "Griffin Turn 1 Action 2 (Skill02) should summon 4x 4022010 流星铁鹰"
    );

    // Verify Sun Mark was applied to the 3 leftmost allies by Skill02.
    let log1 = battle.events();
    let sun_marks_applied = log1
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("enemy.griffin")
                && e.kind == EventKind::StatusApplied(StatusKind::TargetLock)
        })
        .count();
    assert!(
        sun_marks_applied >= 3,
        "Griffin Skill02 should apply Sun Mark to leftmost 3 allies, got {sun_marks_applied}"
    );

    // Let Griffin reach Turn 3 (Skill04 赞美艾格勒: 4-hit Blast + Sun Mark -> triggers Sun Mark detonation!).
    let mut saw_sun_detonation = false;
    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let log = battle.events();
        if log.iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.griffin")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::FollowUp,
                        ..
                    }
                )
        }) {
            saw_sun_detonation = true;
            break;
        }
        step_basic_on(&mut battle, "enemy.griffin");
    }
    assert!(
        saw_sun_detonation,
        "Griffin Skill04 re-applying Sun Mark to a marked ally should trigger Sun Mark FollowUp Fire detonation"
    );
}

#[test]
fn moon_unicorn_4023020_cycle_and_ultimate_dispel() {
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.1", 55_000_000, 50_000, 100),
            pela("ally.2", 54_000_000, 50_000, 100),
            hook("ally.3", 53_000_000, 50_000, 100),
            herta("ally.4", 52_000_000, 50_000, 100),
        ],
        &[vec![official_enemy("enemy.unicorn", "4023020", 80)]],
        19,
        3,
    )
    .expect("plan");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Turn 1: Skill01 (Single) + Skill03 (locks 2 allies + Charge)
    let log1 = battle.events();
    assert!(
        log1.iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.unicorn")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "Unicorn Turn 1 Action 2 (Skill03) should enter Charge"
    );

    // Advance until Unicorn uses Skill04 (Sixfold Full Moon) and Skill02 (Crescent Sweep -> Moon Mark detonation + Entangle).
    let mut saw_moon_detonation = false;
    let mut saw_entangle = false;
    for _ in 0..24 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let log = battle.events();
        if log.iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.unicorn")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::FollowUp,
                        ..
                    }
                )
        }) {
            saw_moon_detonation = true;
        }
        if log.iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.unicorn")
                && e.kind == EventKind::StatusApplied(StatusKind::Entangled)
        }) {
            saw_entangle = true;
            break;
        }
        step_basic_on(&mut battle, "enemy.unicorn");
    }
    assert!(
        saw_moon_detonation,
        "Unicorn re-applying Moon Mark should trigger 150% Quantum FollowUp detonation"
    );
    assert!(
        saw_entangle,
        "Unicorn Moon Mark detonation should inflict Entanglement"
    );
}

#[test]
fn sun_griffin_and_moon_unicorn_mixed_mark_detonation() {
    // Pair 4023010 正阳狮鹫 and 4023020 月夜天马 together so Sun Mark + Moon Mark collide on the same ally!
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.1", 40_000_000, 40_000, 100),
            pela("ally.2", 39_000_000, 40_000, 100),
            hook("ally.3", 38_000_000, 40_000, 100),
            herta("ally.4", 37_000_000, 40_000, 100),
        ],
        &[vec![
            official_enemy("enemy.griffin", "4023010", 80),
            official_enemy("enemy.unicorn", "4023020", 80),
        ]],
        23,
        3,
    )
    .expect("plan");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let mut saw_mixed_true_damage = false;
    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let log = battle.events();
        if log.iter().any(|e| {
            matches!(
                e.kind,
                EventKind::Damage {
                    kind: DamageKind::TrueDamage,
                    amount,
                    ..
                } if amount == 10_000 // 25% of 40_000 Max HP!
            )
        }) {
            saw_mixed_true_damage = true;
            break;
        }
        step_basic(&mut battle);
    }
    assert!(
        saw_mixed_true_damage,
        "Sun Mark + Moon Mark collision must deal exact 25% Max HP (10,000) TrueDamage"
    );
}

#[test]
fn lady_of_crashing_waves_4053010_sea_gift_summon_and_intoxication_dot() {
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.1", 60_000_000, 60_000, 500),
            pela("ally.2", 59_000_000, 60_000, 500),
            hook("ally.3", 58_000_000, 60_000, 500),
            herta("ally.4", 57_000_000, 60_000, 500),
        ],
        &[vec![official_enemy("enemy.manta", "4053010", 80)]],
        31,
        3,
    )
    .expect("plan");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Turn 1: Skill01 (Blast) + Skill02 (AoE Ice + DEF -15% & All-RES -15% for 2 turns).
    let log1 = battle.events();
    assert!(
        log1.iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.manta")
                && e.kind == EventKind::StatusApplied(StatusKind::DefenseDown)
        }),
        "Manta Skill02 should inflict DefenseDown"
    );
    assert!(
        log1.iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.manta")
                && e.kind == EventKind::StatusApplied(StatusKind::ResistanceDown)
        }),
        "Manta Skill02 should inflict AllResistanceDown"
    );

    // Advance until Manta summons 2x 4052010, casts Skill04 (Sea Gift + BattleEvent countdown),
    // casts Skill05 (Wave Embrace -> Intoxication DoT), and ally takes 4-element Intoxication DoT tick!
    let mut saw_summons = false;
    let mut saw_manta_countdown = false;
    let mut saw_virus_dot_tick = false;
    for _ in 0..24 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        if snap
            .units
            .iter()
            .filter(|u| u.unit_id.starts_with("enemy.manta:summon:") && u.hp > 0)
            .count()
            >= 2
        {
            saw_summons = true;
        }
        if battle
            .action_order()
            .iter()
            .any(|t| t.unit_id == "countdown:manta_sea_gift")
        {
            saw_manta_countdown = true;
        }
        let log = battle.events();
        if log.iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.manta")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::DamageOverTime,
                        ..
                    }
                )
        }) {
            saw_virus_dot_tick = true;
            break;
        }
        step_basic_on(&mut battle, "enemy.manta");
    }
    assert!(
        saw_summons,
        "Manta Skill03 should summon 2x 4052010 浪花侍女"
    );
    assert!(
        saw_manta_countdown,
        "Manta Skill04 should spawn BattleEvent 20020 countdown (countdown:manta_sea_gift)"
    );
    assert!(
        saw_virus_dot_tick,
        "Manta Skill05 Intoxication should tick 4-element DoT at ally turn start"
    );
}

#[test]
fn golden_blood_serpent_4063010_coiled_charge_retaliation_and_vortex() {
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.1", 100_000_000, 60_000, 500),
            pela("ally.2", 99_000_000, 60_000, 500),
            hook("ally.3", 98_000_000, 60_000, 500),
            herta("ally.4", 97_000_000, 60_000, 500),
        ],
        &[vec![official_enemy("enemy.serpent", "4063010", 80)]],
        47,
        3,
    )
    .expect("plan");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Serpent (158.4 SPD) acts first: Turn 1 Action 1 = Skill02 (Blast), Action 2 = Skill03 (Coiled Charge, 5 stacks, 1.5 delay!).
    let log_after_t1 = battle.events();
    assert!(
        log_after_t1.iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.serpent")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "Serpent Turn 1 Action 2 (Skill03) should enter Coiled Charge"
    );

    // Now ally.1 attacks Serpent while Coiled -> should immediately trigger Skill05 扭矩反打 (AoE Imaginary + Corrosion)!
    let prev_enemy_attacks = battle
        .events()
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("enemy.serpent") && e.kind == EventKind::EnemyAttack
        })
        .count();
    step_basic_on(&mut battle, "enemy.serpent");
    let after_retaliation_attacks = battle
        .events()
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("enemy.serpent") && e.kind == EventKind::EnemyAttack
        })
        .count();
    assert_eq!(
        after_retaliation_attacks,
        prev_enemy_attacks + 1,
        "Attacking Coiled Serpent should trigger immediate AoE Skill05 retaliation"
    );
    assert!(
        battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.serpent")
                && e.kind == EventKind::StatusApplied(StatusKind::Vulnerability)
        }),
        "Serpent Skill05 retaliation should apply Corrosion"
    );

    // Let Serpent reach Turn 2 (Skill04 罪血涡旋: 7-hit AoE Imaginary + clears Coiled Charge).
    let mut saw_charge_expired = false;
    for _ in 0..12 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        if battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.serpent")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }) {
            saw_charge_expired = true;
            break;
        }
        step_basic_on(&mut battle, "enemy.serpent");
    }
    assert!(
        saw_charge_expired,
        "Serpent Coiled Charge should end via Skill04 Sinblood Vortex or 5th retaliation"
    );
}

#[test]
fn batch15_log_mode_off_matches_detailed_determinism() {
    for enemy_id in ["4013010", "4023010", "4023020", "4053010", "4063010"] {
        let plan = PreparedBattle::official_encounter(
            &[
                arlan("ally.1", 110_000_000, 50_000, 600),
                pela("ally.2", 105_000_000, 50_000, 600),
                hook("ally.3", 100_000_000, 50_000, 600),
                herta("ally.4", 95_000_000, 50_000, 600),
            ],
            &[vec![official_enemy("enemy.boss", enemy_id, 80)]],
            99,
            3,
        )
        .expect("plan");

        let mut detailed = Battle::start(&plan, LogMode::Detailed);
        let mut off = Battle::start(&plan, LogMode::Off);
        assert_eq!(detailed.snapshot(), off.snapshot());

        for _ in 0..20 {
            if detailed.outcome() != Outcome::Ongoing {
                break;
            }
            let legal_d = detailed.legal_actions();
            let legal_o = off.legal_actions();
            assert_eq!(legal_d, legal_o, "legal actions mismatch for {enemy_id}");
            let cmd: Command = legal_d
                .iter()
                .find(|c| c.action == Action::Basic)
                .unwrap_or(&legal_d[0])
                .clone();
            detailed.apply(&cmd).expect("detailed apply");
            off.apply(&cmd).expect("off apply");
            assert_eq!(
                detailed.snapshot(),
                off.snapshot(),
                "snapshot divergence for {enemy_id}"
            );
        }
        assert_eq!(detailed.outcome(), off.outcome());
    }
}
