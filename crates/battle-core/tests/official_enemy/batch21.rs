//! Official enemy integration tests (batch21).

use std::collections::BTreeSet;

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, DamageKind, Element, EventKind, LogMode,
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
            effect_hit_rate_bp: 0,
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

fn pela_nuker(unit_id: &str, speed_micros: u64) -> OfficialCharacter {
    let mut c = pela(unit_id, speed_micros, 80_000, 35_000);
    c.stats.crit_rate_bp = 10_000;
    c.stats.crit_damage_bp = 20_000;
    c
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

fn living_summons<'a>(snap: &'a Snapshot, prefix: &str) -> Vec<&'a UnitSnapshot> {
    snap.units
        .iter()
        .filter(|u| u.unit_id.starts_with(prefix) && u.hp > 0)
        .collect()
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
fn batch21_swarm_bosses_are_registered_and_have_expected_stats() {
    for id in ["8024011", "8025010"] {
        assert!(supports_official_enemy(id), "{id} should be supported");
    }

    // 8024011 虫群•真蛰虫: StanceBase 480 -> 160 toughness, Weak=[Ice, Quantum, Imaginary].
    let true_sting = official_enemy_stats("8024011", 80).expect("8024011 stats");
    assert_eq!(true_sting.max_toughness, 160);
    assert!(true_sting.weaknesses[Element::Ice.index()]);
    assert!(true_sting.weaknesses[Element::Quantum.index()]);
    assert!(true_sting.weaknesses[Element::Imaginary.index()]);
    assert!(true_sting.hp > 100_000);

    // 8025010 碎星王虫•斯喀拉卡巴兹（拟造）: StanceBase 540 -> 180 toughness, Weak=[Phys, Ice, Imaginary], Quantum RES 40%.
    let starcrusher = official_enemy_stats("8025010", 80).expect("8025010 stats");
    assert_eq!(starcrusher.max_toughness, 180);
    assert!(starcrusher.weaknesses[Element::Physical.index()]);
    assert!(starcrusher.weaknesses[Element::Ice.index()]);
    assert!(starcrusher.weaknesses[Element::Imaginary.index()]);
    assert_eq!(starcrusher.resist_bp[Element::Quantum.index()], 4_000);
    assert!(starcrusher.hp > 100_000);
}

#[test]
fn true_sting_phase1_breeds_applies_pheromone_and_detonates_wind_shear() {
    // Slow tanky allies so True Sting completes 3 full Phase 1 turns (6 actions) before allies act.
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a", 30_000_000, 80_000, 100),
            hook("ally.b", 30_000_000, 80_000, 100),
            pela("ally.c", 30_000_000, 80_000, 100),
            welt("ally.d", 30_000_000, 80_000, 100),
        ],
        &[vec![official_enemy("boss.sting", "8024011", 80)]],
        10,
        3,
    )
    .expect("prepare 8024011");

    let battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();

    // Phase 1 Turn 1 Skill04 繁殖 spawned at least 1 Juvenile Sting (8022010),
    // and Juvenile Sting's own split may spawn additional bugs.
    let summons = living_summons(&snap, "boss.sting:summon:");
    assert!(
        !summons.is_empty(),
        "True Sting Phase 1 Skill04 should breed Juvenile Sting"
    );

    // Phase 1 Turn 1 Skill01 + Turn 2 Skill03/01 + Turn 3 Skill02 should apply Wind Shear
    // and trigger immediate Wind Shear DoT detonation on Skill02.
    let dot_detonated = battle.events().iter().any(|e| {
        e.source_id.as_deref() == Some("boss.sting")
            && matches!(
                e.kind,
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    amount,
                    ..
                } if amount > 0
            )
    });
    assert!(
        dot_detonated,
        "True Sting Skill02 should detonate Wind Shear on a Wind-Sheared ally"
    );
}

#[test]
fn true_sting_phase2_breeds_both_stings_charges_swarm_onslaught_and_deathrattles() {
    let plan = PreparedBattle::official_encounter(
        &[
            pela_nuker("ally.nuke", 120_000_000),
            arlan("ally.tank1", 50_000_000, 80_000, 100),
            hook("ally.tank2", 50_000_000, 80_000, 100),
            welt("ally.tank3", 50_000_000, 80_000, 100),
        ],
        &[vec![official_enemy("boss.sting", "8024011", 80)]],
        12,
        3,
    )
    .expect("prepare 8024011 phase2");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let base_max_hp = unit(&battle.snapshot(), "boss.sting").max_hp;

    // Nuke True Sting down to trigger Phase 1 -> Phase 2 transition (detect via Heal/refill to base_max_hp).
    let mut transitioned = false;
    for _ in 0..24 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let events_before = battle.events().len();
        step_action_on(&mut battle, Action::Skill, "boss.sting");
        let healed_to_full = battle.events()[events_before..].iter().any(|e| {
            e.target_id.as_deref() == Some("boss.sting")
                && matches!(e.kind, EventKind::Heal { amount, .. } if amount >= base_max_hp)
        });
        if healed_to_full && unit(&battle.snapshot(), "boss.sting").hp == base_max_hp {
            transitioned = true;
            break;
        }
    }
    assert!(
        transitioned,
        "True Sting should transition from Phase 1 to Phase 2"
    );
    assert_eq!(battle.outcome(), Outcome::Ongoing);

    // Let Phase 2 True Sting act without killing its summons:
    // Turn 1: Skill04 breeds 8022020 + 8022010, then Skill01;
    // Turn 2: Skill03, then Skill05 Charge (EnemyEnhanced);
    // Turn 3: Skill06 Swarm Onslaught!
    let mut saw_charge = false;
    let mut saw_onslaught_release = false;
    for _ in 0..25 {
        if battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("boss.sting")
                && matches!(e.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced))
        }) {
            saw_charge = true;
        }
        if saw_charge
            && battle.events().iter().any(|e| {
                e.source_id.as_deref() == Some("boss.sting")
                    && matches!(e.kind, EventKind::StatusExpired(StatusKind::EnemyEnhanced))
            })
        {
            saw_onslaught_release = true;
            break;
        }
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_action_on(&mut battle, Action::Basic, "boss.sting");
    }
    assert!(
        saw_charge,
        "True Sting Phase 2 should enter Skill05 Charge when >= 3 enemies are alive"
    );
    assert!(
        saw_onslaught_release,
        "True Sting Phase 2 should release Skill06 Swarm Onslaught on next action"
    );

    // Now defeat True Sting in Phase 2 and verify Deathrattle (蛰亡语) applies Vulnerability to surviving teammates.
    let mut boss_defeated = false;
    for _ in 0..40 {
        if unit(&battle.snapshot(), "boss.sting").hp == 0 {
            boss_defeated = true;
            break;
        }
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_action_on(&mut battle, Action::Skill, "boss.sting");
    }
    assert!(boss_defeated, "True Sting should be defeated in Phase 2");
    let deathrattle_hit = battle.events().iter().any(|e| {
        e.source_id.as_deref() == Some("boss.sting")
            && e.target_id
                .as_deref()
                .is_some_and(|t| t.starts_with("boss.sting:summon:"))
            && matches!(
                e.kind,
                EventKind::Damage { amount, .. } if amount > 0
            )
    });
    assert!(
        deathrattle_hit,
        "True Sting final defeat should trigger 蛰亡语 Wind explosion on Swarm teammates"
    );
}

#[test]
fn starcrusher_phase1_radiant_venom_carapace_on_hit_summon_and_break_splash() {
    // Fast Ice + Imaginary allies can break Starcrusher's 180 toughness during Skill04 【增殖】.
    let plan = PreparedBattle::official_encounter(
        &[
            pela("ally.ice", 220_000_000, 80_000, 2_000),
            welt("ally.img", 215_000_000, 80_000, 2_000),
            arlan("ally.t1", 80_000_000, 80_000, 100),
            hook("ally.t2", 80_000_000, 80_000, 100),
        ],
        &[vec![official_enemy("boss.king", "8025010", 80)]],
        12,
        5,
    )
    .expect("prepare 8025010");

    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Chip Starcrusher's toughness down slightly before Skill04, then wait until it enters Carapace.
    let mut entered_carapace = false;
    let mut summons_before_carapace_hit = 0usize;
    for _ in 0..24 {
        if battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("boss.king")
                && matches!(e.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced))
        }) {
            entered_carapace = true;
            summons_before_carapace_hit =
                living_summons(&battle.snapshot(), "boss.king:summon:").len();
            break;
        }
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let boss_toughness = unit(&battle.snapshot(), "boss.king").toughness;
        if boss_toughness > 30 {
            step_action_on(&mut battle, Action::Skill, "boss.king");
        } else {
            let snap = battle.snapshot();
            let target = living_summons(&snap, "boss.king:summon:")
                .first()
                .map(|u| u.unit_id.clone())
                .unwrap_or_else(|| "boss.king".into());
            step_action_on(&mut battle, Action::Basic, &target);
        }
    }
    assert!(
        entered_carapace,
        "Starcrusher Phase 1 should enter Skill04 Multiply Carapace"
    );
    assert!(
        summons_before_carapace_hit >= 1,
        "Starcrusher Skill02 辐裂蛰毒 should have summoned at least 1 Gnaw Sting before Skill04"
    );

    // Hit Starcrusher once during Carapace -> should summon another Gnaw Sting (8022030).
    let _ = unit(&battle.snapshot(), "boss.king");
    step_action_on(&mut battle, Action::Basic, "boss.king");
    let summons_after_carapace_hit = living_summons(&battle.snapshot(), "boss.king:summon:").len();
    assert!(
        summons_after_carapace_hit > summons_before_carapace_hit,
        "Attacking Starcrusher during 【增殖】 should summon an additional Gnaw Sting"
    );

    // Keep breaking Starcrusher's Ice/Imaginary weakness while in 【增殖】.
    let mut broke_carapace = false;
    for _ in 0..20 {
        let snap = battle.snapshot();
        if unit(&snap, "boss.king").toughness == 0 {
            broke_carapace = true;
            break;
        }
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_action_on(&mut battle, Action::Skill, "boss.king");
    }
    assert!(
        broke_carapace,
        "Ice party should break Starcrusher during 【增殖】"
    );

    // Verify Carapace break splashed Toughness break and Vulnerability to surviving Gnaw Stings.
    let summon_toughness_broken = battle.events().iter().any(|e| {
        e.target_id
            .as_deref()
            .is_some_and(|t| t.starts_with("boss.king:summon:"))
            && matches!(e.kind, EventKind::Toughness { after: 0, .. })
    });
    assert!(
        summon_toughness_broken,
        "Breaking Starcrusher during 【增殖】 should break toughness of summoned Gnaw Stings"
    );
    let vuln_splashed = battle.events().iter().any(|e| {
        e.source_id.as_deref() == Some("boss.king")
            && e.target_id.as_deref().is_some_and(|t| t != "boss.king")
            && matches!(e.kind, EventKind::StatusApplied(StatusKind::Vulnerability))
    });
    assert!(
        vuln_splashed,
        "Breaking Starcrusher during 【增殖】 should apply Vulnerability to other enemies"
    );
}

#[test]
fn starcrusher_phase2_scales_max_hp_140_percent_and_casts_ovum_of_collapsed_star() {
    let plan = PreparedBattle::official_encounter(
        &[
            pela_nuker("ally.nuke", 200_000_000),
            arlan("ally.tank1", 40_000_000, 80_000, 100),
            hook("ally.tank2", 40_000_000, 80_000, 100),
            welt("ally.tank3", 40_000_000, 80_000, 100),
        ],
        &[vec![official_enemy("boss.king", "8025010", 80)]],
        12,
        3,
    )
    .expect("prepare 8025010 phase2");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let phase1_max_hp = unit(&battle.snapshot(), "boss.king").max_hp;
    let expected_phase2_max_hp = (u64::from(phase1_max_hp) * 14_000 / 10_000) as u32;

    // Nuke Starcrusher in Phase 1 until Phase 2 starts.
    let mut entered_phase2 = false;
    for _ in 0..24 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_action_on(&mut battle, Action::Skill, "boss.king");
        let snap = battle.snapshot();
        let boss = unit(&snap, "boss.king");
        if boss.max_hp == expected_phase2_max_hp {
            entered_phase2 = true;
            assert_eq!(boss.hp, expected_phase2_max_hp);
            break;
        }
    }
    assert!(
        entered_phase2,
        "Starcrusher Phase 2 should scale Max HP by 1.4x (expected {expected_phase2_max_hp})"
    );

    // Let Phase 2 Starcrusher act without breaking it:
    // Turn 1: Skill02 辐裂蛰毒 + Skill05 孕灾虫甲 (EnemyEnhanced);
    // Turn 2: EnemyEnhanced expires + Skill06 坍星之卵 (AoE hitting all 4 allies)!
    let mut saw_phase2_carapace = false;
    let mut saw_ovum_aoe = false;
    for _ in 0..24 {
        if battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("boss.king")
                && matches!(e.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced))
        }) {
            saw_phase2_carapace = true;
        }
        if saw_phase2_carapace
            && battle.events().iter().any(|e| {
                e.source_id.as_deref() == Some("boss.king")
                    && matches!(e.kind, EventKind::StatusExpired(StatusKind::EnemyEnhanced))
            })
        {
            let hit_allies: BTreeSet<&str> = battle
                .events()
                .iter()
                .filter_map(|e| {
                    if e.source_id.as_deref() == Some("boss.king")
                        && matches!(e.kind, EventKind::Damage { amount, .. } if amount > 0)
                    {
                        e.target_id.as_deref()
                    } else {
                        None
                    }
                })
                .filter(|t| t.starts_with("ally."))
                .collect();
            if hit_allies.len() == 4 {
                saw_ovum_aoe = true;
                break;
            }
        }
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        let target = living_summons(&snap, "boss.king:summon:")
            .first()
            .map(|u| u.unit_id.clone())
            .unwrap_or_else(|| "boss.king".into());
        step_action_on(&mut battle, Action::Basic, &target);
    }
    assert!(
        saw_phase2_carapace,
        "Starcrusher Phase 2 should enter Skill05 孕灾虫甲"
    );
    assert!(
        saw_ovum_aoe,
        "Unbroken Starcrusher Phase 2 should unleash Skill06 坍星之卵 hitting all 4 allies"
    );
}
