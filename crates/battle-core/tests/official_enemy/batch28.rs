//! Official enemy integration tests (batch28).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, DamageKind, Element, EventKind, LogMode,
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

fn enemy_unit(unit_id: &str, enemy_id: &str, level: u16) -> OfficialEnemy {
    OfficialEnemy {
        unit_id: unit_id.into(),
        enemy_id: enemy_id.into(),
        level,
    }
}

fn unit_snapshot<'a>(snapshot: &'a Snapshot, unit_id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|unit| unit.unit_id == unit_id)
        .unwrap_or_else(|| panic!("missing unit {unit_id}"))
}

fn first_basic_on(battle: &Battle<'_>, target_id: &str) -> star_rail_battle_core::Command {
    let actions = battle.legal_actions();
    actions
        .iter()
        .find(|cmd| cmd.action == Action::Basic && cmd.target_id.as_deref() == Some(target_id))
        .or_else(|| actions.iter().find(|cmd| cmd.action == Action::Basic))
        .cloned()
        .expect("expected a Basic action")
}

#[test]
fn zandar_registered_and_stats_match_470() {
    assert!(supports_official_enemy("4044010"));
    let stats = official_enemy_stats("4044010", 80).expect("Zandar stats");
    assert_eq!(stats.max_toughness, 200);
    assert!(stats.weaknesses[Element::Physical.index()]);
    assert!(stats.weaknesses[Element::Ice.index()]);
    assert!(stats.weaknesses[Element::Wind.index()]);
    assert!(!stats.weaknesses[Element::Quantum.index()]);
    assert!(stats.hp > 500_000);
}

#[test]
fn zandar_form1_evolution_system_summons_and_switches_to_form2() {
    let team = vec![pela("ally.pela", 110_000_000, 100_000, 1_500, 0)];
    let waves = vec![vec![enemy_unit("enemy.zandar", "4044010", 50)]];
    let prepared =
        PreparedBattle::official_encounter(&team, &waves, 42, 3).expect("prepare Zandar battle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // Wave starts in Form 1 with 【神话生命演化系统】 on the action bar.
    assert!(
        battle
            .action_order()
            .iter()
            .any(|e| e.unit_id == "countdown:神话生命演化系统"),
        "Form 1 must spawn 【神话生命演化系统】 countdown"
    );

    // Measure baseline Basic damage to Zandar before any form switch.
    let cmd = first_basic_on(&battle, "enemy.zandar");
    let base_start = battle.events().len();
    battle.apply(&cmd).expect("baseline basic");
    let baseline_dmg: u32 = battle.events()[base_start..]
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage { amount, .. } if e.target_id.as_deref() == Some("enemy.zandar") => {
                Some(amount)
            }
            _ => None,
        })
        .sum();
    assert!(baseline_dmg > 0);

    // Step until 【神话生命演化系统】 triggers twice (4 spawns -> switches to Form 2).
    let mut saw_titan_summon = false;
    let mut saw_form2_countdown = false;
    let mut saw_black_tide = false;
    for _ in 0..24 {
        let snap = battle.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        if snap
            .units
            .iter()
            .any(|u| u.unit_id.starts_with("enemy.zandar:summon:") && u.hp > 0)
        {
            saw_titan_summon = true;
        }
        if battle
            .action_order()
            .iter()
            .any(|e| e.unit_id == "countdown:CALL _毁灭论证法")
        {
            saw_form2_countdown = true;
            if snap
                .units
                .iter()
                .filter(|u| u.unit_id.starts_with("enemy.zandar:summon:") && u.hp > 0)
                .count()
                >= 2
            {
                saw_black_tide = true;
            }
            break;
        }
        let cmd = first_basic_on(&battle, "enemy.zandar");
        battle.apply(&cmd).expect("step");
    }

    assert!(saw_titan_summon, "Form 1 countdown must summon 4012010");
    assert!(
        saw_form2_countdown,
        "4 spawns in Form 1 must switch Zandar to Form 2 (CALL _毁灭论证法)"
    );
    assert!(
        saw_black_tide,
        "Switching to Form 2 must summon Black Tide creatures"
    );

    // Verify 化形 (+50% vulnerability) increases Basic damage taken by Zandar.
    let vuln_start = battle.events().len();
    let cmd = first_basic_on(&battle, "enemy.zandar");
    battle.apply(&cmd).expect("post-switch basic");
    let vuln_dmg: u32 = battle.events()[vuln_start..]
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage { amount, .. } if e.target_id.as_deref() == Some("enemy.zandar") => {
                Some(amount)
            }
            _ => None,
        })
        .sum();
    assert!(
        vuln_dmg > baseline_dmg * 13 / 10,
        "Form switch 化形 (+50% vuln) must boost damage: baseline={baseline_dmg}, post_switch={vuln_dmg}"
    );
}

#[test]
fn zandar_antinomy_activates_ult_with_hp_cost_or_energy_restore() {
    let team = vec![pela("ally.pela", 80_000_000, 100_000, 1_500, 0)];
    let waves = vec![vec![enemy_unit("enemy.zandar", "4044010", 50)]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 7, 3)
        .expect("prepare Zandar Antinomy battle");

    // Run 1: ally casts Ultimate when Antinomy activates -> loses 50% Max HP (shield-first, non-lethal).
    let mut battle_ult = Battle::start(&prepared, LogMode::Detailed);
    let mut saw_ult_hp_spent = false;
    for _ in 0..20 {
        if battle_ult.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let actions = battle_ult.legal_actions();
        if let Some(ult) = actions
            .iter()
            .find(|cmd| cmd.action == Action::Ultimate)
            .cloned()
        {
            let before = battle_ult.events().len();
            battle_ult.apply(&ult).expect("cast Antinomy ult");
            let hp_spent: u32 = battle_ult.events()[before..]
                .iter()
                .filter_map(|e| match e.kind {
                    EventKind::HpSpent { amount }
                        if e.target_id.as_deref() == Some("ally.pela") =>
                    {
                        Some(amount)
                    }
                    _ => None,
                })
                .sum();
            if hp_spent >= 45_000 {
                saw_ult_hp_spent = true;
                break;
            }
        } else {
            let cmd = first_basic_on(&battle_ult, "enemy.zandar");
            battle_ult.apply(&cmd).expect("basic");
        }
    }
    assert!(
        saw_ult_hp_spent,
        "Casting Ult under 二律背反 must spend 50% Max HP"
    );

    // Run 2: 4-ally team so energy stays below max before Skill03; skipping Ult restores energy to pre-Antinomy level at turn end.
    let team_skip = vec![
        pela("ally.pela", 110_000_000, 100_000, 1_500, 0),
        march_7th("ally.march", 108_000_000, 100_000, 2_000),
        welt("ally.welt", 105_000_000, 100_000, 1_500),
        hook("ally.hook", 102_000_000, 100_000, 1_500),
    ];
    let prepared_skip = PreparedBattle::official_encounter(&team_skip, &waves, 7, 3)
        .expect("prepare Zandar Antinomy skip battle");
    let mut battle_skip = Battle::start(&prepared_skip, LogMode::Detailed);
    let mut saw_energy_restored_below_max = false;
    for _ in 0..40 {
        if battle_skip.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let ev_start = battle_skip.events().len();
        let cmd = first_basic_on(&battle_skip, "enemy.zandar");
        battle_skip.apply(&cmd).expect("skip ult with basic");
        let restored = battle_skip.events()[ev_start..].iter().any(|e| {
            matches!(
                e.kind,
                EventKind::Energy {
                    before_milli,
                    after_milli,
                } if after_milli < before_milli
            ) && e
                .target_id
                .as_deref()
                .is_some_and(|t| t.starts_with("ally."))
        });
        if restored {
            saw_energy_restored_below_max = true;
            break;
        }
    }
    assert!(
        saw_energy_restored_below_max,
        "Not casting Ult under 二律背反 must restore energy to pre-Antinomy level at turn end"
    );
}

#[test]
fn zandar_form2_defrag_and_first_cause_returns_to_form1_deterministically() {
    let run_once = || {
        let team = vec![
            pela("ally.pela", 130_000_000, 100_000, 15_000, 10_000),
            welt("ally.welt", 125_000_000, 100_000, 15_000),
            hook("ally.hook", 120_000_000, 100_000, 15_000),
            march_7th("ally.march", 115_000_000, 100_000, 2_000),
        ];
        let waves = vec![vec![enemy_unit("enemy.zandar", "4044010", 60)]];
        let prepared = PreparedBattle::official_encounter(&team, &waves, 123, 3)
            .expect("prepare Zandar Form 2 battle");
        let mut battle = Battle::start(&prepared, LogMode::Detailed);
        let mut entered_form2 = false;
        let mut returned_to_form1 = false;
        let mut defeats_in_form2 = 0_u32;
        for _ in 0..200 {
            let snap = battle.snapshot();
            if snap.outcome != Outcome::Ongoing {
                break;
            }
            if battle
                .action_order()
                .iter()
                .any(|e| e.unit_id == "countdown:CALL _毁灭论证法")
            {
                entered_form2 = true;
            } else if entered_form2
                && battle
                    .action_order()
                    .iter()
                    .any(|e| e.unit_id == "countdown:神话生命演化系统")
            {
                returned_to_form1 = true;
                break;
            }
            let ev_start = battle.events().len();
            let actions = battle.legal_actions();
            let chosen = actions
                .iter()
                .find(|cmd| {
                    cmd.action == Action::Basic
                        && cmd
                            .target_id
                            .as_deref()
                            .is_some_and(|t| t.starts_with("enemy.zandar:summon:"))
                })
                .or_else(|| {
                    actions.iter().find(|cmd| {
                        cmd.action == Action::Basic
                            && cmd.target_id.as_deref() == Some("enemy.zandar")
                    })
                })
                .or_else(|| actions.iter().find(|cmd| cmd.action == Action::Basic))
                .cloned()
                .expect("legal action");
            battle.apply(&chosen).expect("step");
            if entered_form2 {
                defeats_in_form2 += battle.events()[ev_start..]
                    .iter()
                    .filter(|e| matches!(e.kind, EventKind::UnitDefeated))
                    .count() as u32;
            }
        }
        (
            entered_form2,
            returned_to_form1,
            defeats_in_form2,
            battle.snapshot(),
        )
    };

    let (entered_a, returned_a, defeats_a, snap_a) = run_once();
    let (entered_b, returned_b, _defeats_b, snap_b) = run_once();
    assert!(entered_a, "Zandar must enter Form 2");
    assert!(
        returned_a,
        "Defeating 10 units in Form 2 must trigger Skill16 and return Zandar to Form 1 (outcome={:?}, defeats={defeats_a}, zandar_hp={})",
        snap_a.outcome,
        unit_snapshot(&snap_a, "enemy.zandar").hp
    );
    assert_eq!(entered_a, entered_b);
    assert_eq!(returned_a, returned_b);
    assert_eq!(snap_a, snap_b, "Zandar simulation must be deterministic");
}

#[test]
fn judge_of_oblivion_registered_stats_and_4_bar_toughness_break() {
    assert!(supports_official_enemy("4064010"));
    let stats = official_enemy_stats("4064010", 80).expect("Judge of Oblivion stats");
    assert_eq!(stats.max_toughness, 120);
    assert!(stats.weaknesses[Element::Physical.index()]);
    assert!(stats.weaknesses[Element::Ice.index()]);
    assert!(stats.weaknesses[Element::Imaginary.index()]);
    assert!(!stats.weaknesses[Element::Fire.index()]);

    let team = vec![
        pela("ally.pela", 200_000_000, 100_000, 1_500, 0),
        march_7th("ally.march", 195_000_000, 100_000, 2_000),
        welt("ally.welt", 190_000_000, 100_000, 1_500),
        hook("ally.hook", 185_000_000, 100_000, 1_500),
    ];
    let waves = vec![vec![enemy_unit("enemy.judge", "4064010", 60)]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 99, 3)
        .expect("prepare Judge break battle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let before = battle.events().len();
    let cmd = first_basic_on(&battle, "enemy.judge");
    battle.apply(&cmd).expect("unbroken basic");
    let unbroken_dmg: u32 = battle.events()[before..]
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage { amount, .. } if e.target_id.as_deref() == Some("enemy.judge") => {
                Some(amount)
            }
            _ => None,
        })
        .sum();
    assert!(unbroken_dmg > 0);

    let mut break_count = 0_u32;
    let mut saw_full_break_self_dmg = false;
    for _ in 0..80 {
        if battle.snapshot().outcome != Outcome::Ongoing {
            break;
        }
        let ev_start = battle.events().len();
        let actions = battle.legal_actions();
        let chosen = actions
            .iter()
            .find(|c| c.action == Action::Ultimate)
            .or_else(|| {
                actions.iter().find(|c| {
                    c.action == Action::Skill && c.target_id.as_deref() == Some("enemy.judge")
                })
            })
            .or_else(|| {
                actions.iter().find(|c| {
                    c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.judge")
                })
            })
            .or_else(|| actions.first())
            .cloned()
            .expect("action");
        battle.apply(&chosen).expect("step");
        for e in &battle.events()[ev_start..] {
            if matches!(e.kind, EventKind::WeaknessBroken)
                && e.target_id.as_deref() == Some("enemy.judge")
            {
                break_count += 1;
            }
            if matches!(
                e.kind,
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    amount,
                    ..
                } if amount > 10_000
            ) && e.source_id.as_deref() == Some("enemy.judge")
                && e.target_id.as_deref() == Some("enemy.judge")
            {
                saw_full_break_self_dmg = true;
            }
        }
        if saw_full_break_self_dmg {
            break;
        }
    }

    assert!(
        break_count >= 4,
        "Judge of Oblivion must require 4 toughness bar breaks (got {break_count})"
    );
    assert!(
        saw_full_break_self_dmg,
        "Full 4-bar Weakness Break must trigger 决狱从速 20% Max HP self Imaginary damage"
    );
}

#[test]
fn judge_of_oblivion_shield_self_toughness_and_execution_squad_death() {
    let team = vec![march_7th("ally.march", 200_000_000, 100_000, 3_000)];
    let waves = vec![vec![enemy_unit("enemy.judge", "4064010", 50)]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 11, 3)
        .expect("prepare Judge shield battle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // Turn 1: March 7th shields herself -> Judge acts (Skill03 + Skill01 on shielded March) -> Judge self-reduces toughness by 60 (120 -> 60), plus March counter (-10 -> 50)!
    let judge_before = unit_snapshot(&battle.snapshot(), "enemy.judge").toughness;
    assert_eq!(judge_before, 120);
    let skill_cmd = battle
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Skill)
        .expect("March 7th shield skill");
    battle.apply(&skill_cmd).expect("March shields herself");
    let snap_after_shield = battle.snapshot();
    let judge_after = unit_snapshot(&snap_after_shield, "enemy.judge").toughness;
    assert_eq!(
        judge_after, 50,
        "Hitting a shielded March 7th with Skill01 must reduce Judge's toughness by 60 (plus 10 from March counter: 120 -> 50)"
    );
    let saw_summon_4062010 = snap_after_shield
        .units
        .iter()
        .any(|u| u.unit_id.starts_with("enemy.judge:summon:") && u.hp > 0);
    assert!(
        saw_summon_4062010,
        "Judge of Oblivion Skill02 must summon 4062010 (金血忆灵•雉形)"
    );

    let team2 = vec![pela("ally.pela", 120_000_000, 100_000, 20_000, 10_000)];
    let waves2 = vec![vec![enemy_unit("enemy.judge", "4064010", 50)]];
    let prepared2 = PreparedBattle::official_encounter(&team2, &waves2, 12, 3)
        .expect("prepare Judge summon death battle");
    let mut battle2 = Battle::start(&prepared2, LogMode::Detailed);
    let mut verified_summon_death_toughness = false;
    for _ in 0..20 {
        let snap = battle2.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        if let Some(summon) = snap
            .units
            .iter()
            .find(|u| u.unit_id.starts_with("enemy.judge:summon:") && u.hp > 0)
        {
            let summon_id = summon.unit_id.clone();
            let judge_before = unit_snapshot(&snap, "enemy.judge").toughness;
            let cmd = first_basic_on(&battle2, &summon_id);
            battle2.apply(&cmd).expect("kill execution squad summon");
            let snap_after = battle2.snapshot();
            let summon_after = unit_snapshot(&snap_after, &summon_id);
            let judge_after = unit_snapshot(&snap_after, "enemy.judge").toughness;
            if summon_after.hp == 0 && judge_after < judge_before {
                verified_summon_death_toughness = true;
                break;
            }
        } else {
            let cmd = first_basic_on(&battle2, "enemy.judge");
            battle2.apply(&cmd).expect("step");
        }
    }
    assert!(
        verified_summon_death_toughness,
        "Defeating an Execution Squad 4062010 summon must reduce Judge of Oblivion's toughness"
    );
}

#[test]
fn judge_of_oblivion_phase2_indict_behead_and_determinism() {
    let run_once = || {
        let team = vec![
            pela("ally.pela", 140_000_000, 100_000, 20_000, 10_000),
            welt("ally.welt", 135_000_000, 100_000, 20_000),
        ];
        let waves = vec![vec![enemy_unit("enemy.judge", "4064010", 50)]];
        let prepared = PreparedBattle::official_encounter(&team, &waves, 2026, 3)
            .expect("prepare Judge P2 battle");
        let mut battle = Battle::start(&prepared, LogMode::Detailed);
        let mut saw_phase_transition = false;
        let mut saw_charge02 = false;
        let mut saw_sin_blood_dot = false;
        let mut prev_hp = unit_snapshot(&battle.snapshot(), "enemy.judge").hp;
        for _ in 0..40 {
            if battle.snapshot().outcome != Outcome::Ongoing {
                break;
            }
            let ev_start = battle.events().len();
            let cmd = first_basic_on(&battle, "enemy.judge");
            battle.apply(&cmd).expect("step");
            let snap = battle.snapshot();
            let cur_hp = unit_snapshot(&snap, "enemy.judge").hp;
            if cur_hp > prev_hp && prev_hp > 0 {
                saw_phase_transition = true;
            }
            prev_hp = cur_hp;
            if saw_phase_transition {
                for e in &battle.events()[ev_start..] {
                    if matches!(e.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced))
                        && e.target_id.as_deref() == Some("enemy.judge")
                    {
                        saw_charge02 = true;
                    }
                    if matches!(
                        e.kind,
                        EventKind::Damage {
                            kind: DamageKind::DamageOverTime,
                            ..
                        }
                    ) && e
                        .target_id
                        .as_deref()
                        .is_some_and(|t| t.starts_with("ally."))
                    {
                        saw_sin_blood_dot = true;
                    }
                }
            }
            if saw_phase_transition && saw_charge02 && saw_sin_blood_dot {
                break;
            }
        }
        (
            saw_phase_transition,
            saw_charge02,
            saw_sin_blood_dot,
            battle.snapshot(),
        )
    };

    let (p2_a, c2_a, dot_a, snap_a) = run_once();
    let (p2_b, c2_b, dot_b, snap_b) = run_once();
    assert!(
        p2_a,
        "Judge of Oblivion must transition from Phase 1 to Phase 2"
    );
    assert!(c2_a, "Phase 2 must cast Skill06 (指名祸首 / 备刑)");
    assert!(
        dot_a,
        "Phase 2 Skill07 (罪血枭首) must inflict 罪血腐蚀 Imaginary DoT on 首犯"
    );
    assert_eq!((p2_a, c2_a, dot_a), (p2_b, c2_b, dot_b));
    assert_eq!(
        snap_a, snap_b,
        "Judge of Oblivion simulation must be deterministic"
    );
}
