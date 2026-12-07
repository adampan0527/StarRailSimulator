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
            attack: 2_500,
            base_attack: 2_500,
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

fn serval(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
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

fn march_7th(unit_id: &str, speed_micros: u64, hp: u32, defense: u32) -> OfficialCharacter {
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
            defense,
            base_defense: defense,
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
            effect_hit_rate_bp: 0,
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

fn herta(unit_id: &str, speed_micros: u64, hp: u32) -> OfficialCharacter {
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
            attack: 1_000,
            base_attack: 1_000,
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

fn enemy(unit_id: &str, enemy_id: &str, level: u16) -> OfficialEnemy {
    OfficialEnemy {
        unit_id: unit_id.into(),
        enemy_id: enemy_id.into(),
        level,
    }
}

fn act_basic(battle: &mut Battle<'_>, actor: &str, target: &str) {
    let snap = battle.snapshot();
    battle
        .apply(&Command {
            decision_index: snap.decision_index,
            actor_id: actor.into(),
            action: Action::Basic,
            target_id: Some(target.into()),
        })
        .expect("basic action should succeed");
}

fn act_skill(battle: &mut Battle<'_>, actor: &str, target: Option<&str>) {
    let snap = battle.snapshot();
    battle
        .apply(&Command {
            decision_index: snap.decision_index,
            actor_id: actor.into(),
            action: Action::Skill,
            target_id: target.map(str::to_owned),
        })
        .expect("skill action should succeed");
}

#[test]
fn batch8_elites_are_supported_with_verified_4_7_0_stats() {
    for id in ["1023020", "2013010", "3003020", "3003040"] {
        assert!(supports_official_enemy(id), "expected {id} to be verified");
    }

    let frigid = official_enemy_stats("1023020", 80).expect("1023020 lv80 stats");
    assert_eq!(frigid.max_toughness, 100);
    assert!(frigid.weaknesses[Element::Fire.index()]);
    assert!(frigid.weaknesses[Element::Thunder.index()]);
    assert!(frigid.weaknesses[Element::Quantum.index()]);
    assert_eq!(frigid.resist_bp[Element::Ice.index()], 4_000);

    let gatekeeper = official_enemy_stats("2013010", 80).expect("2013010 lv80 stats");
    assert_eq!(gatekeeper.max_toughness, 100);
    assert!(gatekeeper.weaknesses[Element::Thunder.index()]);
    assert!(gatekeeper.weaknesses[Element::Wind.index()]);
    assert!(gatekeeper.weaknesses[Element::Quantum.index()]);

    let gorilla = official_enemy_stats("3003020", 80).expect("3003020 lv80 stats");
    assert_eq!(gorilla.max_toughness, 100);
    assert!(gorilla.weaknesses[Element::Physical.index()]);
    assert!(gorilla.weaknesses[Element::Fire.index()]);
    assert!(gorilla.weaknesses[Element::Imaginary.index()]);

    let tomorrow = official_enemy_stats("3003040", 80).expect("3003040 lv80 stats");
    assert_eq!(tomorrow.max_toughness, 100);
    assert!(tomorrow.weaknesses[Element::Physical.index()]);
    assert!(tomorrow.weaknesses[Element::Fire.index()]);
    assert!(tomorrow.weaknesses[Element::Thunder.index()]);
}

#[test]
fn frigid_prowler_summons_shadewalkers_stacks_deep_freeze_and_devours_for_crush() {
    // Frigid Prowler (1023020, Lv80 SPD 132 -> T1 AV 75.75, T2 AV 151.51) acts before Herta (110 SPD -> T1 AV 90.91,
    // slowed by 12% Deep Freeze after T1 to 96.8 SPD -> cleanly acts between Prowler turns and survives 10-hit Crush).
    let plan = PreparedBattle::official_encounter(
        &[herta("ally.herta", 110_000_000, 100_000)],
        &[vec![enemy("enemy.frigid", "1023020", 80)]],
        7,
        3,
    )
    .expect("valid encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap_t1 = battle.snapshot();

    // Turn 1: Action 1 summoned 2x Everwinter Shadewalker (1022010), Action 2 cast Frigid Storm (5 hits + Deep Freeze).
    let living_summons: Vec<_> = snap_t1
        .units
        .iter()
        .filter(|u| !u.is_ally && u.unit_id.starts_with("enemy.frigid:summon:") && u.hp > 0)
        .collect();
    assert_eq!(
        living_summons.len(),
        2,
        "Frigid Prowler Turn 1 Action 1 must summon 2 Everwinter Shadewalkers"
    );
    // Deep Freeze stack 1 reduces ally SPD by 12% (110 -> 96.8 SPD).
    let ally_after_t1 = snap_t1
        .units
        .iter()
        .find(|u| u.unit_id == "ally.herta")
        .unwrap();
    assert_eq!(
        ally_after_t1.speed_micros, 96_800_000,
        "1 stack of Deep Freeze must reduce SPD by 12%"
    );
    // Frigid Storm deals 5 hits totaling 5 Energy (5_000 milli).
    let storm_hits = battle
        .events()
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("enemy.frigid")
                && e.target_id.as_deref() == Some("ally.herta")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .count();
    assert_eq!(storm_hits, 5, "Frigid Storm must deal 5 split hits");

    // Advance until Frigid Prowler completes Turn 2 (Ice Wheel Fist 5 hits + Devour 1 summon -> Rage & TargetLock)
    // and Turn 3 (Frigid Crush 10 hits + Deep Freeze stack 2).
    let mut saw_devour_kill = false;
    let mut saw_target_lock = false;
    let mut saw_rage_applied = false;
    let mut saw_rage_expired = false;
    let mut max_speed_drop_seen = ally_after_t1.speed_micros;
    for _ in 0..8 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        act_basic(&mut battle, "ally.herta", "enemy.frigid");
        let snap = battle.snapshot();
        if let Some(ally) = snap.units.iter().find(|u| u.unit_id == "ally.herta") {
            max_speed_drop_seen = max_speed_drop_seen.min(ally.speed_micros);
        }
        for e in battle.events() {
            if e.source_id.as_deref() == Some("enemy.frigid")
                && e.target_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("enemy.frigid:summon:"))
                && e.kind == EventKind::UnitDefeated
            {
                saw_devour_kill = true;
            }
            if e.source_id.as_deref() == Some("enemy.frigid")
                && e.kind == EventKind::StatusApplied(StatusKind::TargetLock)
            {
                saw_target_lock = true;
            }
            if e.source_id.as_deref() == Some("enemy.frigid")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            {
                saw_rage_applied = true;
            }
            if e.source_id.as_deref() == Some("enemy.frigid")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            {
                saw_rage_expired = true;
            }
        }
        if saw_rage_expired {
            break;
        }
    }
    assert!(
        saw_devour_kill,
        "Frigid Prowler must devour and defeat 1 summoned Everwinter Shadewalker"
    );
    assert!(saw_target_lock, "Devour must apply TargetLock");
    assert!(saw_rage_applied, "Devour must grant +50% ATK Rage buff");
    assert!(
        saw_rage_expired,
        "Frigid Crush must consume Rage buff after executing"
    );
    // 2+ stacks of Deep Freeze -> at least -24% SPD (<= 83_600_000 micros from 110 SPD), capped at 3 stacks (-36% = 70_400_000).
    assert!(
        (70_400_000..=83_600_000).contains(&max_speed_drop_seen),
        "Deep Freeze must stack on Frigid Crush up to 3 stacks (min SPD seen: {max_speed_drop_seen})"
    );
}

#[test]
fn frigid_prowler_break_clears_rage_and_target_lock() {
    // Thunder/Fire team (125/120/115 SPD -> ~110/105.6/101.2 after Turn 1 Deep Freeze) deals 60 toughness
    // on Turn 1 (leaving 40), lets Frigid Prowler Devour on Turn 2 (AV 151.51 -> Rage + TargetLock),
    // then breaks the remaining 40 toughness on Turn 2 (AV ~173..185) before Turn 3 (AV 227.27)!
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.arlan", 125_000_000, 40_000, 125),
            hook("ally.hook", 120_000_000, 40_000),
            serval("ally.serval", 115_000_000, 40_000, 1_500),
        ],
        &[vec![enemy("enemy.frigid", "1023020", 80)]],
        13,
        5,
    )
    .expect("valid encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let mut broke_while_enraged = false;

    for _ in 0..24 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let actor = battle.ordinary_actor().unwrap().to_owned();
        let snap = battle.snapshot();
        let enraged = battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.frigid")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }) && !battle.events().iter().any(|e| {
            e.target_id.as_deref() == Some("enemy.frigid")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        });
        if enraged {
            if actor == "ally.arlan" {
                act_skill(&mut battle, "ally.arlan", Some("enemy.frigid"));
            } else if snap.skill_points > 0 {
                act_skill(&mut battle, &actor, Some("enemy.frigid"));
            } else {
                act_basic(&mut battle, &actor, "enemy.frigid");
            }
            if battle.events().iter().any(|e| {
                e.target_id.as_deref() == Some("enemy.frigid")
                    && e.kind == EventKind::WeaknessBroken
            }) {
                broke_while_enraged = true;
                break;
            }
        } else {
            let frig_t = snap
                .units
                .iter()
                .find(|u| u.unit_id == "enemy.frigid")
                .map_or(0, |u| u.toughness);
            if frig_t > 40 {
                if actor == "ally.arlan" {
                    act_skill(&mut battle, "ally.arlan", Some("enemy.frigid"));
                } else if snap.skill_points > 0 {
                    act_skill(&mut battle, &actor, Some("enemy.frigid"));
                } else {
                    act_basic(&mut battle, &actor, "enemy.frigid");
                }
            } else {
                act_basic(&mut battle, &actor, "enemy.frigid");
            }
        }
    }

    assert!(
        broke_while_enraged,
        "Team should break Frigid Prowler while Rage & TargetLock are active"
    );
    let cleared_rage = battle.events().iter().any(|e| {
        e.target_id.as_deref() == Some("enemy.frigid")
            && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
    });
    let cleared_lock = battle
        .events()
        .iter()
        .any(|e| e.kind == EventKind::StatusExpired(StatusKind::TargetLock));
    assert!(
        cleared_rage,
        "Weakness Break must clear Frigid Prowler Rage"
    );
    assert!(
        cleared_lock,
        "Weakness Break must clear Frigid Prowler TargetLock"
    );
}

#[test]
fn frigid_prowler_failed_devour_applies_self_def_down_until_next_action() {
    // High-ATK Serval (180 SPD) wipes both summoned Shadewalkers right after Frigid Prowler's Turn 1.
    let plan = PreparedBattle::official_encounter(
        &[serval("ally.serval", 180_000_000, 30_000, 25_000)],
        &[vec![enemy("enemy.frigid", "1023020", 80)]],
        11,
        5,
    )
    .expect("valid encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Turn 1 ally (before Frigid Prowler acts): just basic Frigid Prowler.
    act_basic(&mut battle, "ally.serval", "enemy.frigid");

    // Keep killing any living summon with Serval Skill/Basic so when Frigid Prowler reaches Turn 2 Action 2, 0 summons remain.
    let mut saw_overheat_applied = false;
    let mut saw_overheat_expired = false;
    for _ in 0..12 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        let living_summon = snap
            .units
            .iter()
            .find(|u| !u.is_ally && u.unit_id.starts_with("enemy.frigid:summon:") && u.hp > 0)
            .map(|u| u.unit_id.clone());
        if let Some(target) = living_summon {
            if snap.skill_points > 0 {
                act_skill(&mut battle, "ally.serval", Some(&target));
            } else {
                act_basic(&mut battle, "ally.serval", &target);
            }
        } else {
            act_basic(&mut battle, "ally.serval", "enemy.frigid");
        }
        for e in battle.events() {
            if e.source_id.as_deref() == Some("enemy.frigid")
                && e.target_id.as_deref() == Some("enemy.frigid")
                && e.kind == EventKind::StatusApplied(StatusKind::DefenseDown)
            {
                saw_overheat_applied = true;
            }
            if e.source_id.as_deref() == Some("enemy.frigid")
                && e.target_id.as_deref() == Some("enemy.frigid")
                && e.kind == EventKind::StatusExpired(StatusKind::DefenseDown)
            {
                saw_overheat_expired = true;
            }
        }
        if saw_overheat_applied && saw_overheat_expired {
            break;
        }
    }
    assert!(
        saw_overheat_applied,
        "Frigid Prowler must apply self DefenseDown (-50% DEF) when Devour fails with 0 summons"
    );
    assert!(
        saw_overheat_expired,
        "Overheat self DefenseDown must clear on Frigid Prowler's next turn start (OnAllowAction)"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn aurumaton_gatekeeper_sanction_mode_advances_summons_locks_toughness_and_exits_after_two_turns() {
    // Ally 1: March 7th (200 SPD, Ice — non-attacking Skill shields, must NOT increment Sanction Rate!)
    // Ally 2: Serval (190 SPD, Thunder — attacking Skill & Ult increment Sanction Rate!)
    // Enemy: Aurumaton Gatekeeper (2013010, Lv80, Thunder weak, 100 toughness)
    let plan = PreparedBattle::official_encounter(
        &[
            march_7th("ally.march", 200_000_000, 30_000, 1_500),
            serval("ally.serval", 190_000_000, 30_000, 1_500),
        ],
        &[vec![enemy("enemy.gate", "2013010", 80)]],
        19,
        5,
    )
    .expect("valid encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let base_speed = battle
        .snapshot()
        .units
        .iter()
        .find(|u| u.unit_id == "enemy.gate")
        .unwrap()
        .speed_micros;

    // 1. March 7th uses non-attacking Skill (Shield on self) -> must NOT raise Sanction Rate.
    assert_eq!(battle.ordinary_actor(), Some("ally.march"));
    act_skill(&mut battle, "ally.march", Some("ally.march"));
    assert!(
        !battle.events().iter().any(|e| {
            e.target_id.as_deref() == Some("enemy.gate")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "Non-attacking ally Skill must not trigger Sanction Mode"
    );

    // 2. Serval uses Basic -> must NOT raise Sanction Rate (still 0 stacks).
    assert_eq!(battle.ordinary_actor(), Some("ally.serval"));
    act_basic(&mut battle, "ally.serval", "enemy.gate");
    let t_after_basic = battle
        .snapshot()
        .units
        .iter()
        .find(|u| u.unit_id == "enemy.gate")
        .unwrap()
        .toughness;
    assert_eq!(
        t_after_basic, 90,
        "Thunder Basic must reduce Gatekeeper toughness by 10 when not in Sanction Mode"
    );

    // 3. Gatekeeper Turn 1 (normal mode = 1 action: Skill01 Dread AoE + Weaken -> Sanction Rate 0 -> 1).
    // Next ally turn arrives (March 7th or Serval). Let's advance until Serval casts 2 attacking Skills
    // (Sanction Rate 1 -> 2 -> 3 -> IMMEDIATE Sanction Mode!).
    let mut serval_skills = 0;
    let mut entered_sanction = false;
    let mut sanction_speed = 0_u64;
    let mut summoned_fish = 0_usize;
    let mut toughness_before_locked_hit = 0_u16;
    let mut toughness_after_locked_hit = 0_u16;
    let mut checked_toughness_lock = false;

    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let actor = battle.ordinary_actor().unwrap().to_owned();
        let snap = battle.snapshot();
        let in_sanction = battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.gate")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }) && !battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.gate")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        });

        if in_sanction && !entered_sanction {
            entered_sanction = true;
            let gate = snap
                .units
                .iter()
                .find(|u| u.unit_id == "enemy.gate")
                .unwrap();
            sanction_speed = gate.speed_micros;
            summoned_fish = snap
                .units
                .iter()
                .filter(|u| !u.is_ally && u.unit_id.starts_with("enemy.gate:summon:") && u.hp > 0)
                .count();
        }

        if actor == "ally.serval" {
            if in_sanction && !checked_toughness_lock {
                toughness_before_locked_hit = snap
                    .units
                    .iter()
                    .find(|u| u.unit_id == "enemy.gate")
                    .unwrap()
                    .toughness;
                act_basic(&mut battle, "ally.serval", "enemy.gate");
                toughness_after_locked_hit = battle
                    .snapshot()
                    .units
                    .iter()
                    .find(|u| u.unit_id == "enemy.gate")
                    .unwrap()
                    .toughness;
                checked_toughness_lock = true;
            } else if !in_sanction && serval_skills < 2 && snap.skill_points > 0 {
                act_skill(&mut battle, "ally.serval", Some("enemy.gate"));
                serval_skills += 1;
            } else {
                act_basic(&mut battle, "ally.serval", "enemy.gate");
            }
        } else {
            act_basic(&mut battle, "ally.march", "enemy.gate");
        }

        if battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.gate")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }) {
            break;
        }
    }

    assert!(
        entered_sanction,
        "Gatekeeper must enter Sanction Mode at 3 stacks"
    );
    assert_eq!(
        sanction_speed,
        base_speed + 30_000_000,
        "Sanction Mode must grant exactly +30 flat SPD"
    );
    assert_eq!(
        summoned_fish, 2,
        "Entering Sanction Mode must summon 2x Illuminated Dragonfish (2012010)"
    );
    assert!(checked_toughness_lock);
    assert_eq!(
        toughness_after_locked_hit, toughness_before_locked_hit,
        "Sanction Mode must lock toughness against Thunder weakness attacks"
    );

    // Verify Imprisoned was inflicted during Sanction Mode Enchainment, and Sanction Mode exited after 2 turns!
    let saw_imprisoned = battle.events().iter().any(|e| {
        e.source_id.as_deref() == Some("enemy.gate")
            && e.kind == EventKind::StatusApplied(StatusKind::Imprisoned)
    });
    let saw_sanction_exit = battle.events().iter().any(|e| {
        e.source_id.as_deref() == Some("enemy.gate")
            && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
    });
    assert!(
        saw_imprisoned,
        "Sanction Mode Enchainment must inflict Imprisonment"
    );
    assert!(
        saw_sanction_exit,
        "Sanction Mode must expire after 2 Gatekeeper turns"
    );
    let post_exit_speed = battle
        .snapshot()
        .units
        .iter()
        .find(|u| u.unit_id == "enemy.gate")
        .unwrap()
        .speed_micros;
    assert_eq!(
        post_exit_speed, base_speed,
        "Exiting Sanction Mode must remove +30 SPD bonus"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn sweet_gorilla_shield_bounce_deals_max_hp_damage_def_down_summons_and_locks_toughness_on_charge()
{
    // Compare shielded vs unshielded Sweet Gorilla (3003020, Lv80, Physical/Fire/Imaginary weak, 140 toughness).
    let plan_shielded = PreparedBattle::official_encounter(
        &[
            march_7th("ally.march", 220_000_000, 30_000, 5_000),
            hook("ally.hook", 200_000_000, 30_000),
        ],
        &[vec![enemy("enemy.ape", "3003020", 80)]],
        23,
        5,
    )
    .expect("valid encounter");
    let mut b_shield = Battle::start(&plan_shielded, LogMode::Detailed);
    // March 7th shields Hook (and let's also shield herself later so every soda bounces back!).
    assert_eq!(b_shield.ordinary_actor(), Some("ally.march"));
    act_skill(&mut b_shield, "ally.march", Some("ally.hook"));
    // Hook uses Basic on Sweet Gorilla (normal toughness reduction before charge).
    assert_eq!(b_shield.ordinary_actor(), Some("ally.hook"));
    let t_before = b_shield
        .snapshot()
        .units
        .iter()
        .find(|u| u.unit_id == "enemy.ape")
        .unwrap()
        .toughness;
    act_basic(&mut b_shield, "ally.hook", "enemy.ape");
    let t_after = b_shield
        .snapshot()
        .units
        .iter()
        .find(|u| u.unit_id == "enemy.ape")
        .unwrap()
        .toughness;
    assert_eq!(
        t_before - t_after,
        10,
        "Fire Basic must reduce Sweet Gorilla toughness by 10 before charge"
    );

    // Shield March 7th too if she acts before Sweet Gorilla, then let Sweet Gorilla take Turns 1, 2, 3.
    let mut saw_self_bounce_damage = false;
    let mut saw_self_def_down = false;
    let mut saw_bubble_hounds = false;
    let mut saw_toughness_protected = false;
    let mut saw_charge_expired = false;

    for _ in 0..24 {
        if b_shield.outcome() != Outcome::Ongoing {
            break;
        }
        let actor = b_shield.ordinary_actor().unwrap().to_owned();
        let snap = b_shield.snapshot();
        let charging = b_shield.events().iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.ape")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }) && !b_shield.events().iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.ape")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        });

        if actor == "ally.march" {
            if snap.skill_points > 0 {
                // Keep both allies shielded so Skill01 & Skill02 bounce back.
                let unshielded = snap
                    .units
                    .iter()
                    .find(|u| u.is_ally && u.shield == 0)
                    .map(|u| u.unit_id.clone())
                    .unwrap_or_else(|| "ally.march".into());
                act_skill(&mut b_shield, "ally.march", Some(&unshielded));
            } else {
                act_basic(&mut b_shield, "ally.march", "enemy.ape");
            }
        } else if charging && !saw_toughness_protected {
            let ape_t_before = snap
                .units
                .iter()
                .find(|u| u.unit_id == "enemy.ape")
                .unwrap()
                .toughness;
            act_basic(&mut b_shield, "ally.hook", "enemy.ape");
            let ape_t_after = b_shield
                .snapshot()
                .units
                .iter()
                .find(|u| u.unit_id == "enemy.ape")
                .unwrap()
                .toughness;
            assert_eq!(
                ape_t_after, ape_t_before,
                "Skill04 酬宾喷泉 Toughness Protection must block Fire toughness damage"
            );
            saw_toughness_protected = true;
        } else {
            act_basic(&mut b_shield, "ally.hook", "enemy.ape");
        }

        let after_snap = b_shield.snapshot();
        if after_snap
            .units
            .iter()
            .filter(|u| !u.is_ally && u.unit_id.starts_with("enemy.ape:summon:") && u.hp > 0)
            .count()
            == 2
        {
            saw_bubble_hounds = true;
        }
        for e in b_shield.events() {
            if e.source_id.as_deref() == Some("enemy.ape")
                && e.target_id.as_deref() == Some("enemy.ape")
                && matches!(e.kind, EventKind::Damage { amount, .. } if amount > 0)
            {
                saw_self_bounce_damage = true;
            }
            if e.source_id.as_deref() == Some("enemy.ape")
                && e.target_id.as_deref() == Some("enemy.ape")
                && e.kind == EventKind::StatusApplied(StatusKind::DefenseDown)
            {
                saw_self_def_down = true;
            }
            if e.source_id.as_deref() == Some("enemy.ape")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            {
                saw_charge_expired = true;
            }
        }
        if saw_self_bounce_damage
            && saw_self_def_down
            && saw_bubble_hounds
            && saw_toughness_protected
            && saw_charge_expired
        {
            break;
        }
    }

    assert!(
        saw_self_bounce_damage,
        "Soda toss against shielded ally must bounce back and damage Sweet Gorilla"
    );
    assert!(
        saw_self_def_down,
        "Bounced soda must inflict DefenseDown (-20% DEF, 2t) on Sweet Gorilla"
    );
    assert!(
        saw_bubble_hounds,
        "Skill03 苏乐达派对 must summon 2x Bubble Hound (3002030)"
    );
    assert!(
        saw_toughness_protected,
        "Skill04 酬宾喷泉 must grant Toughness Protection"
    );
    assert!(
        saw_charge_expired,
        "Skill02 无限畅饮 must consume Charge and remove Toughness Protection"
    );
}

#[test]
fn sweet_gorilla_unshielded_does_not_bounce_back() {
    let plan = PreparedBattle::official_encounter(
        &[herta("ally.herta", 50_000_000, 40_000)],
        &[vec![enemy("enemy.ape", "3003020", 80)]],
        29,
        3,
    )
    .expect("valid encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    for _ in 0..3 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        act_basic(&mut battle, "ally.herta", "enemy.ape");
    }
    let self_bounce = battle.events().iter().any(|e| {
        e.source_id.as_deref() == Some("enemy.ape")
            && e.target_id.as_deref() == Some("enemy.ape")
            && (matches!(e.kind, EventKind::Damage { amount, .. } if amount > 0)
                || e.kind == EventKind::StatusApplied(StatusKind::DefenseDown))
    });
    assert!(
        !self_bounce,
        "Unshielded target must NOT trigger Sweet Gorilla soda bounce-back or self DEF Down"
    );
}

#[test]
fn tomorrow_in_harmonious_chords_alien_dream_skips_turn_heals_amplifies_damage_and_wakes_on_hit() {
    // 1 slow ally (60 SPD) vs Tomorrow in Harmonious Chords (3003040, Lv80 SPD 132, 2 actions/turn).
    // Turn 1: Skill01 光华射 (300% Imaginary) -> Skill02 万暗中 (120% ST Alien Dream 2t).
    // Ally turn arrives -> heals 35% Max HP and skips turn!
    // Turn 2: Skill03 救赎恩典 (420% Imaginary) hits sleeping ally with +50% vuln AND wakes them up!
    // Turn 2 Action 2: Skill04 圣善夜 (Charge -> EnemyEnhanced).
    let plan = PreparedBattle::official_encounter(
        &[herta("ally.herta", 60_000_000, 20_000)],
        &[vec![enemy("enemy.tomorrow", "3003040", 80)]],
        31,
        3,
    )
    .expect("valid encounter");
    let battle = Battle::start(&plan, LogMode::Detailed);
    let events = battle.events();

    let applied_sleep_idx = events
        .iter()
        .position(|e| {
            e.source_id.as_deref() == Some("enemy.tomorrow")
                && e.target_id.as_deref() == Some("ally.herta")
                && e.kind == EventKind::StatusApplied(StatusKind::AlienDream)
        })
        .expect("Turn 1 Action 2 Skill02 must apply AlienDream");

    // Check that Herta had a TurnStarted while asleep that healed her and skipped her decision!
    let sleep_turn_heal = events[applied_sleep_idx..].iter().any(|e| {
        e.source_id.as_deref() == Some("ally.herta")
            && e.target_id.as_deref() == Some("ally.herta")
            && matches!(e.kind, EventKind::Heal { amount } if amount > 0)
    });
    assert!(
        sleep_turn_heal,
        "Alien Dream must heal the sleeping ally at the start of their skipped turn"
    );

    // Compare Skill01 (300% on awake ally) vs Skill03 (420% on sleeping ally with +50% vuln):
    // Ratio should be (4.2 * 1.5) / 3.0 = 2.1x (vs 1.4x without Alien Dream vulnerability)!
    let direct_hits: Vec<u32> = events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("enemy.tomorrow")
                && e.target_id.as_deref() == Some("ally.herta") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .collect();
    assert!(
        direct_hits.len() >= 2,
        "expected Skill01 (Turn 1) and Skill03 (Turn 2) direct hits before ally acts"
    );
    let skill01_dmg = direct_hits[0];
    let skill03_dmg = direct_hits[1];
    // 4.2 * 1.5 / 3.0 = 2.1 -> skill03_dmg must be ~2.1x skill01_dmg (strictly > 1.9x).
    assert!(
        u64::from(skill03_dmg) * 10 > u64::from(skill01_dmg) * 19,
        "Alien Dream must amplify incoming hit damage by +50% (skill01={skill01_dmg}, skill03={skill03_dmg})"
    );

    // Skill03 hit must immediately wake Herta up (StatusExpired(AlienDream))!
    let woke_up = events[applied_sleep_idx..].iter().any(|e| {
        e.target_id.as_deref() == Some("ally.herta")
            && e.kind == EventKind::StatusExpired(StatusKind::AlienDream)
    });
    assert!(
        woke_up,
        "Being attacked must wake the ally from Alien Dream"
    );

    // And Skill04 圣善夜 (Turn 2 Action 2) must have entered Charge (EnemyEnhanced)!
    let saw_charge = events.iter().any(|e| {
        e.source_id.as_deref() == Some("enemy.tomorrow")
            && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    });
    assert!(
        saw_charge,
        "Turn 2 Action 2 Skill04 圣善夜 must enter Charge state"
    );
}

#[test]
fn tomorrow_in_harmonious_chords_break_cancels_charge_and_resets_rotation() {
    // Tomorrow (100 toughness, Lv80 SPD 132 -> T1 AV 75.75, T2 AV 151.51 [Skill04 Charge], T3 AV 227.27).
    // Allies at 100 / 98 / 96 SPD act at AV ~100..104 (whittling toughness to ~50-60) and again at AV ~200..208
    // right while Tomorrow is charging Skill04, breaking it before Turn 3!
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.arlan", 100_000_000, 30_000, 125),
            hook("ally.hook", 98_000_000, 30_000),
            serval("ally.serval", 96_000_000, 30_000, 1_500),
        ],
        &[vec![enemy("enemy.tomorrow", "3003040", 80)]],
        41,
        5,
    )
    .expect("valid encounter");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let mut broke_during_charge = false;

    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let actor = battle.ordinary_actor().unwrap().to_owned();
        let snap = battle.snapshot();
        let charging = battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.tomorrow")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }) && !battle.events().iter().any(|e| {
            e.target_id.as_deref() == Some("enemy.tomorrow")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        });

        if charging {
            // Break it aggressively while charging!
            if actor == "ally.arlan" {
                act_skill(&mut battle, "ally.arlan", Some("enemy.tomorrow"));
            } else if snap.skill_points > 0 {
                act_skill(&mut battle, &actor, Some("enemy.tomorrow"));
            } else {
                act_basic(&mut battle, &actor, "enemy.tomorrow");
            }
            if battle.events().iter().any(|e| {
                e.target_id.as_deref() == Some("enemy.tomorrow")
                    && e.kind == EventKind::WeaknessBroken
            }) {
                broke_during_charge = true;
                break;
            }
        } else {
            // Before Charge: use Skill once per ally (20 toughness each, at most 40-60 total) so it stays unbroken until Charge.
            if actor == "ally.arlan" {
                act_skill(&mut battle, "ally.arlan", Some("enemy.tomorrow"));
            } else if snap.skill_points > 0 {
                act_skill(&mut battle, &actor, Some("enemy.tomorrow"));
            } else {
                act_basic(&mut battle, &actor, "enemy.tomorrow");
            }
        }
    }

    assert!(
        broke_during_charge,
        "Team should break Tomorrow in Harmonious Chords while charging Skill04"
    );
    let charge_cancelled = battle.events().iter().any(|e| {
        e.target_id.as_deref() == Some("enemy.tomorrow")
            && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
    });
    assert!(
        charge_cancelled,
        "Breaking Tomorrow during Skill04 Charge must cancel Charge (EnemyEnhanced)"
    );
}
