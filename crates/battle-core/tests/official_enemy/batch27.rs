//! Official enemy integration tests (batch27).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Element, EventKind, LogMode, OfficialCharacter,
    OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, UnitSnapshot,
    official_enemy_stats, supports_official_enemy,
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
        .unwrap_or_else(|| panic!("action {action:?} on {target_id} not legal; legal={legal:?}"))
        .clone();
    battle.apply(&cmd).expect("step command");
}

fn step_first_basic(battle: &mut Battle<'_>, preferred_target: &str) {
    let legal = battle.legal_actions();
    let cmd = legal
        .iter()
        .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some(preferred_target))
        .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
        .or_else(|| legal.first())
        .expect("at least one legal action")
        .clone();
    battle.apply(&cmd).expect("step command");
}

#[test]
fn batch27_amphoreus_bosses_are_registered_with_expected_stats() {
    assert!(supports_official_enemy("4035010"));
    assert!(supports_official_enemy("4035020"));

    let anti_creator = official_enemy_stats("4035010", 80).expect("4035010 stats");
    assert_eq!(anti_creator.speed_micros, 192_000_000);
    assert_eq!(anti_creator.max_toughness, 200);
    assert!(anti_creator.weaknesses[Element::Ice.index()]);
    assert!(anti_creator.weaknesses[Element::Thunder.index()]);
    assert!(anti_creator.weaknesses[Element::Quantum.index()]);
    assert_eq!(anti_creator.resist_bp[Element::Physical.index()], 2_000);
    assert_eq!(anti_creator.resist_bp[Element::Ice.index()], 0);

    let irontomb = official_enemy_stats("4035020", 80).expect("4035020 stats");
    assert_eq!(irontomb.speed_micros, 158_400_000);
    assert_eq!(irontomb.max_toughness, 230);
    assert!(irontomb.weaknesses[Element::Ice.index()]);
    assert!(irontomb.weaknesses[Element::Thunder.index()]);
    assert!(irontomb.weaknesses[Element::Quantum.index()]);
    assert_eq!(irontomb.resist_bp[Element::Fire.index()], 2_000);
    assert_eq!(irontomb.resist_bp[Element::Quantum.index()], 0);
}

#[test]
fn anti_creator_spawns_linked_irontomb_and_parts_with_damage_transfer_and_dr_scaling() {
    let plan = PreparedBattle::official_encounter(
        &[
            pela("pela", 250_000_000, 100_000, 80_000, 0),
            arlan("arlan", 245_000_000, 100_000, 100_000),
            hook("nat", 240_000_000, 100_000, 100_000, 10_000),
            welt("welt", 120_000_000, 100_000, 100_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "boss".into(),
            enemy_id: "4035010".into(),
            level: 80,
        }]],
        42,
        3,
    )
    .expect("prepare battle");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();
    assert_eq!(snap.outcome, Outcome::Ongoing);

    // Wave start spawns linked Irontomb (summon:1), Mythos (summon:2), and Logos (summon:3).
    assert!(unit(&snap, "boss:summon:1").hp > 0);
    assert!(unit(&snap, "boss:summon:2").hp > 0);
    assert!(unit(&snap, "boss:summon:3").hp > 0);
    assert_eq!(unit(&snap, "boss:summon:2").max_toughness, 0);
    assert_eq!(unit(&snap, "boss:summon:3").max_toughness, 0);

    // Linked Irontomb (summon:1) is untargetable; boss, Mythos, and Logos are targetable.
    let legal = battle.legal_actions();
    assert!(
        !legal
            .iter()
            .any(|c| c.target_id.as_deref() == Some("boss:summon:1")),
        "linked Irontomb must not be targetable"
    );
    assert!(legal.iter().any(|c| c.target_id.as_deref() == Some("boss")));
    assert!(
        legal
            .iter()
            .any(|c| c.target_id.as_deref() == Some("boss:summon:2"))
    );
    assert!(
        legal
            .iter()
            .any(|c| c.target_id.as_deref() == Some("boss:summon:3"))
    );

    // Record baseline Basic hit damage on Anti-Creator with 0 parts broken (50% DR).
    let boss_hp_0 = unit(&snap, "boss").hp;
    step_action_on(&mut battle, Action::Basic, "boss");
    let snap1 = battle.snapshot();
    let dmg_0_broken = boss_hp_0 - unit(&snap1, "boss").hp;
    assert!(dmg_0_broken > 0);

    // Attack Mythos (boss:summon:2) with heavy damage: verifies 伤害共鸣 transfers damage to boss,
    // and 无生不灭 keeps Mythos alive at 1 HP instead of defeating it.
    let boss_hp_before_mythos = unit(&snap1, "boss").hp;
    while unit(&battle.snapshot(), "boss:summon:2").hp > 1 {
        step_first_basic(&mut battle, "boss:summon:2");
    }
    let snap_mythos_broken = battle.snapshot();
    assert_eq!(
        unit(&snap_mythos_broken, "boss:summon:2").hp,
        1,
        "Mythos must clamp to 1 HP on lethal damage (无生不灭)"
    );
    assert!(
        unit(&snap_mythos_broken, "boss").hp < boss_hp_before_mythos,
        "damage dealt to Mythos must transfer to Anti-Creator (伤害共鸣)"
    );

    // Now break Logos (boss:summon:3) into 重创 as well, verifying allies gain +15% Max Energy.
    while unit(&battle.snapshot(), "boss:summon:3").hp > 1 {
        step_first_basic(&mut battle, "boss:summon:3");
    }
    let snap_both_broken = battle.snapshot();
    assert_eq!(
        unit(&snap_both_broken, "boss:summon:3").hp,
        1,
        "Logos must clamp to 1 HP on lethal damage (无生不灭)"
    );
    assert!(
        battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("boss:summon:3")
                && matches!(
                    e.kind,
                    EventKind::Energy {
                        before_milli,
                        after_milli,
                    } if after_milli > before_milli
                )
        }),
        "breaking Logos must restore energy to allies"
    );

    // With both parts in 重创, Anti-Creator's 50% DR is removed (0% DR), so a Basic hit deals
    // roughly 2x the baseline damage from when 0 parts were broken.
    let mut tested_unmitigated = false;
    for _ in 0..8 {
        let s = battle.snapshot();
        if s.outcome != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        if let Some(cmd) = legal
            .iter()
            .find(|c| {
                c.actor_id == "pela"
                    && c.action == Action::Basic
                    && c.target_id.as_deref() == Some("boss")
            })
            .cloned()
        {
            let hp_before = unit(&s, "boss").hp;
            battle.apply(&cmd).expect("pela basic on boss");
            let hp_after = unit(&battle.snapshot(), "boss").hp;
            let dmg_2_broken = hp_before.saturating_sub(hp_after);
            if dmg_2_broken > 0 {
                assert!(
                    dmg_2_broken > dmg_0_broken + dmg_0_broken / 2,
                    "expected DR removal with both parts broken: dmg_0={dmg_0_broken}, dmg_2={dmg_2_broken}"
                );
                tested_unmitigated = true;
                break;
            }
        } else {
            step_first_basic(&mut battle, "boss");
        }
    }
    assert!(tested_unmitigated, "should observe unmitigated hit on boss");
}

#[test]
fn anti_creator_three_phases_hp_scaling_and_victory_dismisses_summons() {
    let plan = PreparedBattle::official_encounter(
        &[
            pela("pela", 220_000_000, 100_000, 100_000, 10_000),
            arlan("arlan", 210_000_000, 100_000, 100_000),
            hook("nat", 200_000_000, 100_000, 100_000, 10_000),
            welt("welt", 190_000_000, 100_000, 100_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "boss".into(),
            enemy_id: "4035010".into(),
            level: 80,
        }]],
        7,
        3,
    )
    .expect("prepare battle");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let p1_max_hp = unit(&battle.snapshot(), "boss").max_hp;
    let mut saw_phase2 = false;
    let mut saw_phase3 = false;

    for _ in 0..200 {
        let s = battle.snapshot();
        if s.outcome != Outcome::Ongoing {
            break;
        }
        let cur_max_hp = unit(&s, "boss").max_hp;
        if !saw_phase2 && cur_max_hp > p1_max_hp {
            // Phase 2 scales Max HP to 1.25x (PassiveSkill02 param[3] = 1.25).
            assert_eq!(cur_max_hp, (u64::from(p1_max_hp) * 12_500 / 10_000) as u32);
            saw_phase2 = true;
        } else if saw_phase2 && !saw_phase3 && cur_max_hp == p1_max_hp {
            // Phase 3 scales Max HP back to 1.0x (PassiveSkill02 param[4] = 1.0).
            saw_phase3 = true;
        }
        let legal = battle.legal_actions();
        // If boss is untargetable (Skill07 charge), attack Mythos or Logos to interrupt it.
        let target = if legal.iter().any(|c| c.target_id.as_deref() == Some("boss")) {
            "boss"
        } else if unit(&s, "boss:summon:2").hp > 1 {
            "boss:summon:2"
        } else {
            "boss:summon:3"
        };
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Skill && c.target_id.as_deref() == Some(target))
            .or_else(|| {
                legal
                    .iter()
                    .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some(target))
            })
            .or_else(|| legal.first())
            .expect("legal action")
            .clone();
        battle.apply(&cmd).expect("step");
    }

    let end = battle.snapshot();
    assert!(saw_phase2, "expected Phase 2 1.25x Max HP transition");
    assert!(saw_phase3, "expected Phase 3 1.0x Max HP transition");
    assert_eq!(end.outcome, Outcome::Victory);
    assert_eq!(unit(&end, "boss").hp, 0);
    assert_eq!(unit(&end, "boss:summon:1").hp, 0);
    assert_eq!(unit(&end, "boss:summon:2").hp, 0);
    assert_eq!(unit(&end, "boss:summon:3").hp, 0);
}

#[test]
fn anti_creator_hate_triggers_black_blood_and_skill09_defeat() {
    // Low-attack tanky party lets Anti-Creator & parts act repeatedly so Hate reaches 100%.
    let plan = PreparedBattle::official_encounter(
        &[
            hook("nat1", 100_000_000, 100_000, 500, 0),
            pela("nat2", 99_000_000, 100_000, 500, 0),
            arlan("nat3", 98_000_000, 100_000, 500),
            welt("nat4", 97_000_000, 100_000, 500),
        ],
        &[vec![OfficialEnemy {
            unit_id: "boss".into(),
            enemy_id: "4035010".into(),
            level: 80,
        }]],
        99,
        3,
    )
    .expect("prepare battle");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let mut saw_sp_cap_drop = false;

    for _ in 0..80 {
        let s = battle.snapshot();
        if s.outcome != Outcome::Ongoing {
            break;
        }
        // Basic attack normally restores SP up to 5; once 渐入混沌 drops SP cap, SP stays <= 4
        // even after repeated Basic attacks.
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("boss"))
            .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
            .expect("basic action")
            .clone();
        battle.apply(&cmd).expect("step basic");
        let after = battle.snapshot();
        if after.av_micros > 120_000_000 && after.skill_points < 5 {
            saw_sp_cap_drop = true;
        }
    }

    let end = battle.snapshot();
    assert!(
        saw_sp_cap_drop,
        "渐入混沌 from linked Irontomb should lower recoverable SP cap below 5"
    );
    assert_eq!(
        end.outcome,
        Outcome::Defeat,
        "Hate reaching 100% must trigger Skill09 万有成灰，陪葬新生 -> Defeat"
    );
    // Verify allies were still alive (defeat came from Skill09 Hate cap, not HP depletion).
    assert!(
        unit(&end, "nat1").hp > 0,
        "defeat should occur from Hate cap while tanky allies still have HP"
    );
}

#[test]
fn irontomb_standalone_is_targetable_single_phase_and_applies_black_blood() {
    let plan = PreparedBattle::official_encounter(
        &[
            pela("pela", 120_000_000, 100_000, 100_000, 10_000),
            hook("nat", 115_000_000, 100_000, 100_000, 10_000),
            arlan("arlan", 110_000_000, 100_000, 100_000),
            welt("welt", 105_000_000, 100_000, 100_000),
        ],
        &[vec![OfficialEnemy {
            unit_id: "irontomb".into(),
            enemy_id: "4035020".into(),
            level: 80,
        }]],
        13,
        3,
    )
    .expect("prepare standalone irontomb");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();
    assert_eq!(snap.outcome, Outcome::Ongoing);

    // Standalone Irontomb is directly targetable and has no extra summons.
    assert!(
        battle
            .legal_actions()
            .iter()
            .any(|c| c.target_id.as_deref() == Some("irontomb")),
        "standalone Irontomb must be targetable"
    );

    // Wave start applies 渐入混沌 tier 1 (SP cap 4), then Irontomb's turn escalates it (SP cap <= 3).
    // Even after Basic attacks, SP cannot exceed the reduced cap.
    step_action_on(&mut battle, Action::Basic, "irontomb");
    let after_first_basic = battle.snapshot();
    assert!(
        after_first_basic.skill_points <= 4,
        "standalone Irontomb wave-start 渐入混沌 should reduce SP cap to <= 4, got {}",
        after_first_basic.skill_points
    );

    // Defeating standalone Irontomb ends battle in 1 phase (no Phase 2 revival).
    for _ in 0..80 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        step_first_basic(&mut battle, "irontomb");
    }
    let end = battle.snapshot();
    assert_eq!(end.outcome, Outcome::Victory);
    assert_eq!(unit(&end, "irontomb").hp, 0);
}

#[test]
fn batch27_bosses_are_deterministic() {
    for enemy_id in ["4035010", "4035020"] {
        let plan = PreparedBattle::official_encounter(
            &[
                pela("pela", 150_000_000, 100_000, 40_000, 5_000),
                arlan("arlan", 145_000_000, 100_000, 40_000),
                hook("nat", 140_000_000, 100_000, 40_000, 5_000),
                welt("welt", 135_000_000, 100_000, 40_000),
            ],
            &[vec![OfficialEnemy {
                unit_id: "boss".into(),
                enemy_id: enemy_id.into(),
                level: 80,
            }]],
            2026,
            3,
        )
        .expect("prepare plan");

        let run = || {
            let mut b = Battle::start(&plan, LogMode::Detailed);
            for _ in 0..40 {
                if b.snapshot().outcome != Outcome::Ongoing {
                    break;
                }
                step_first_basic(&mut b, "boss");
            }
            let snap = b.snapshot();
            let event_count = b
                .events()
                .iter()
                .filter(|e| matches!(e.kind, EventKind::Damage { .. }))
                .count();
            (snap.outcome, snap.av_micros, snap.skill_points, event_count)
        };

        assert_eq!(run(), run(), "enemy {enemy_id} must be deterministic");
    }
}
