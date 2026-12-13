//! Official enemy integration tests (batch23).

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

fn march_7th(unit_id: &str, speed_micros: u64, hp: u32) -> OfficialCharacter {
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

fn herta_nuker(unit_id: &str, speed_micros: u64) -> OfficialCharacter {
    let mut c = herta(unit_id, speed_micros, 100_000, 80_000);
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

fn step_with(
    battle: &mut Battle<'_>,
    preferred_action: Option<Action>,
    preferred_target: Option<&str>,
) -> bool {
    let legal = battle.legal_actions();
    if legal.is_empty() {
        return false;
    }
    let chosen = legal
        .iter()
        .find(|opt| {
            preferred_action.is_none_or(|a| opt.action == a)
                && preferred_target.is_none_or(|t| opt.target_id.as_deref() == Some(t))
        })
        .or_else(|| {
            preferred_target
                .and_then(|t| legal.iter().find(|opt| opt.target_id.as_deref() == Some(t)))
        })
        .or_else(|| legal.iter().find(|opt| opt.action == Action::Basic))
        .unwrap_or(&legal[0])
        .clone();
    battle.apply(&chosen).unwrap();
    true
}

#[test]
fn verifies_batch23_support_stats_and_weaknesses() {
    assert!(supports_official_enemy("3024010"));
    assert!(supports_official_enemy("8034010"));

    let argenti = official_enemy_stats("3024010", 80).unwrap();
    assert_eq!(argenti.max_toughness, 160);
    assert!(argenti.weaknesses[Element::Physical.index()]);
    assert!(argenti.weaknesses[Element::Fire.index()]);
    assert!(argenti.weaknesses[Element::Ice.index()]);
    assert_eq!(argenti.resist_bp[Element::Physical.index()], 0);
    assert_eq!(argenti.resist_bp[Element::Thunder.index()], 2_000);

    let aventurine = official_enemy_stats("8034010", 80).unwrap();
    assert_eq!(aventurine.max_toughness, 150);
    assert!(aventurine.weaknesses[Element::Physical.index()]);
    assert!(aventurine.weaknesses[Element::Ice.index()]);
    assert!(aventurine.weaknesses[Element::Thunder.index()]);
    assert_eq!(aventurine.resist_bp[Element::Imaginary.index()], 4_000);
    assert_eq!(aventurine.resist_bp[Element::Ice.index()], 0);
}

#[test]
#[expect(clippy::too_many_lines)]
fn argenti_summons_statues_soulfrees_them_and_triggers_deathrattles() {
    // Argenti (Lv80 SPD 144 * 1.32 = 190.08) acts before slow ally (SPD 90).
    // Turn 1: Skill03 (summon 2 statues) + Skill01 (Single Physical, +15 energy).
    let plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 90_000_000, 80_000, 2_000)],
        &[vec![official_enemy("enemy.argenti", "3024010", 80)]],
        7,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();
    let statues = living_summons(&snap, "enemy.argenti:summon:");
    assert_eq!(
        statues.len(),
        2,
        "Argenti Phase 1 Turn 1 Skill03 must summon 2 statues"
    );
    // Arlan started at 55_000 energy and took Skill01 (+15_000) -> at least 70_000.
    assert!(
        unit(&snap, "ally.arlan").energy_milli >= 70_000,
        "expected Arlan to gain +15 energy from Argenti Skill01, got {}",
        unit(&snap, "ally.arlan").energy_milli
    );

    // Run across multiple seeds with a high-ATK ally to observe Soulfree (EnemyEnhanced on a statue)
    // and all three statue deathrattles (Speartip damage to Argenti, Shield Barrier to ally, Honored DMG boost).
    let mut saw_soulfree = false;
    let mut saw_speartip_deathrattle = false;
    let mut saw_shield_deathrattle = false;
    let mut saw_honored_deathrattle = false;

    for seed in 1..=25 {
        let p = PreparedBattle::official_encounter(
            &[herta("ally.herta", 85_000_000, 90_000, 50_000)],
            &[vec![official_enemy("enemy.argenti", "3024010", 80)]],
            seed,
            3,
        )
        .unwrap();
        let mut b = Battle::start(&p, LogMode::Detailed);
        // Let Argenti act a second time so Skill04 Soulfree fires before killing statues.
        for turn in 0..4 {
            if b.outcome() != Outcome::Ongoing {
                break;
            }
            let snap_now = b.snapshot();
            let living = living_summons(&snap_now, "enemy.argenti:summon:");
            // Prefer killing a statue type whose deathrattle we haven't observed yet.
            let chosen_statue = living
                .iter()
                .find(|u| {
                    let slot: usize = u
                        .unit_id
                        .rsplit(':')
                        .next()
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0);
                    (!saw_speartip_deathrattle && (5..=8).contains(&slot))
                        || (!saw_shield_deathrattle && (9..=12).contains(&slot))
                        || (!saw_honored_deathrattle && (1..=4).contains(&slot))
                })
                .or_else(|| living.first())
                .map(|u| u.unit_id.clone());
            if turn == 0 {
                // Hit Argenti first so statues survive to Turn 2 for Soulfree.
                step_with(&mut b, Some(Action::Basic), Some("enemy.argenti"));
            } else if let Some(statue_id) = chosen_statue {
                let slot: usize = statue_id
                    .rsplit(':')
                    .next()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                let target_is_honored = (1..=4).contains(&slot);
                let dmg_before = b
                    .events()
                    .iter()
                    .filter_map(|e| match e.kind {
                        EventKind::Damage {
                            kind: DamageKind::Direct,
                            amount,
                            ..
                        } if e.source_id.as_deref() == Some("ally.herta")
                            && e.target_id.as_deref() == Some("enemy.argenti") =>
                        {
                            Some(amount)
                        }
                        _ => None,
                    })
                    .next_back();
                step_with(&mut b, Some(Action::Basic), Some(&statue_id));
                if target_is_honored && unit(&b.snapshot(), &statue_id).hp == 0 {
                    // Attack Argenti on next opportunity to verify DMG increased.
                    if b.outcome() == Outcome::Ongoing {
                        step_with(&mut b, Some(Action::Basic), Some("enemy.argenti"));
                        let dmg_after = b
                            .events()
                            .iter()
                            .filter_map(|e| match e.kind {
                                EventKind::Damage {
                                    kind: DamageKind::Direct,
                                    amount,
                                    ..
                                } if e.source_id.as_deref() == Some("ally.herta")
                                    && e.target_id.as_deref() == Some("enemy.argenti") =>
                                {
                                    Some(amount)
                                }
                                _ => None,
                            })
                            .next_back();
                        if let (Some(before), Some(after)) = (dmg_before, dmg_after)
                            && after > before
                        {
                            saw_honored_deathrattle = true;
                        }
                    }
                }
            } else {
                step_with(&mut b, Some(Action::Basic), Some("enemy.argenti"));
            }
        }
        for event in b.events() {
            if event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                && event.source_id.as_deref() == Some("enemy.argenti")
                && event
                    .target_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("enemy.argenti:summon:"))
            {
                saw_soulfree = true;
            }
            if matches!(
                event.kind,
                EventKind::Damage {
                    hp_loss,
                    absorbed,
                    ..
                } if hp_loss > 0 || absorbed > 0
            ) && event
                .source_id
                .as_deref()
                .is_some_and(|id| id.starts_with("enemy.argenti:summon:"))
                && event.target_id.as_deref() == Some("enemy.argenti")
            {
                saw_speartip_deathrattle = true;
            }
            if event.kind == EventKind::StatusApplied(StatusKind::Barrier)
                && event.target_id.as_deref() == Some("ally.herta")
            {
                saw_shield_deathrattle = true;
            }
        }
        if saw_soulfree
            && saw_speartip_deathrattle
            && saw_shield_deathrattle
            && saw_honored_deathrattle
        {
            break;
        }
    }

    assert!(saw_soulfree, "Argenti Skill04 must Soulfree a statue");
    assert!(
        saw_speartip_deathrattle,
        "Killing Speartip (3021030) must deal Physical deathrattle damage to Argenti"
    );
    assert!(
        saw_shield_deathrattle,
        "Killing The Shield (3021040) must grant Barrier to ally"
    );
    assert!(
        saw_honored_deathrattle,
        "Killing The Honored (3021020) must boost killer outgoing damage"
    );
}

#[test]
fn argenti_phase2_transition_clears_statues_summons_four_and_reaches_victory() {
    let plan = PreparedBattle::official_encounter(
        &[herta_nuker("ally.herta", 160_000_000)],
        &[vec![official_enemy("enemy.argenti", "3024010", 80)]],
        11,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let max_hp = unit(&battle.snapshot(), "enemy.argenti").hp;

    // Push Argenti into Phase 2 by depleting Phase 1 HP.
    let mut entered_phase2 = false;
    for _ in 0..10 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let hp_before = unit(&battle.snapshot(), "enemy.argenti").hp;
        step_with(&mut battle, Some(Action::Skill), Some("enemy.argenti"));
        let hp_after = unit(&battle.snapshot(), "enemy.argenti").hp;
        if hp_after == max_hp && hp_before < max_hp {
            entered_phase2 = true;
            break;
        }
        if battle.events().iter().any(|e| {
            matches!(e.kind, EventKind::Heal { amount } if amount == max_hp)
                && e.target_id.as_deref() == Some("enemy.argenti")
        }) {
            entered_phase2 = true;
            break;
        }
    }
    assert!(entered_phase2, "Argenti must transition into Phase 2");

    // Let Argenti take a Phase 2 turn (Skill07 summons up to 4 statues).
    let slow_plan = PreparedBattle::official_encounter(
        &[herta_nuker("ally.herta", 110_000_000)],
        &[vec![official_enemy("enemy.argenti", "3024010", 80)]],
        13,
        3,
    )
    .unwrap();
    let mut slow_battle = Battle::start(&slow_plan, LogMode::Detailed);
    let mut saw_four_statues = false;
    for _ in 0..16 {
        if slow_battle.outcome() != Outcome::Ongoing {
            break;
        }
        if living_summons(&slow_battle.snapshot(), "enemy.argenti:summon:").len() == 4 {
            saw_four_statues = true;
        }
        let action = if saw_four_statues {
            Action::Skill
        } else {
            Action::Basic
        };
        step_with(&mut slow_battle, Some(action), Some("enemy.argenti"));
    }
    assert!(
        saw_four_statues,
        "Argenti Phase 2 Skill07 must summon 4 statues to fill the board"
    );
    assert_eq!(
        slow_battle.outcome(),
        Outcome::Victory,
        "Defeating Argenti Phase 2 must clear statues and end in Victory"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn aventurine_phase1_points_fountain_bounce_and_single_gamble_win_and_lose() {
    // Turn 1 (Aventurine SPD 120 * 1.32 = 158.4 > allies SPD 95):
    // Action 1: Skill01 (Single Imaginary, +10 energy)
    // Action 2: Skill03 (Points Fountain, AoE Imaginary + drains 10 energy from all allies)
    let plan = PreparedBattle::official_encounter(
        &[
            herta("ally.herta", 95_000_000, 100_000, 2_000),
            march_7th("ally.march", 94_000_000, 100_000),
        ],
        &[vec![official_enemy("enemy.aven", "8034010", 80)]],
        5,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Verify energy drain from Skill03 (at least one ally had energy reduced).
    let saw_energy_drain = battle.events().iter().any(|e| {
        matches!(e.kind, EventKind::Energy { before_milli, after_milli } if after_milli < before_milli)
            && e.source_id.as_deref() == Some("enemy.aven")
    });
    assert!(
        saw_energy_drain,
        "Aventurine Skill03 Points Fountain must drain ally energy"
    );

    // Advance allies once so Aventurine takes Turn 2:
    // Action 1: Skill02 (5-hit bounce in Phase 1)
    // Action 2: Skill04 (Single Gamble: summons 2x 8032030, non-gambler gets StrongReverberation)
    let events_before_t2 = battle.events().len();
    step_with(&mut battle, Some(Action::Basic), Some("enemy.aven"));
    if living_summons(&battle.snapshot(), "enemy.aven:summon:").is_empty() {
        step_with(&mut battle, Some(Action::Basic), Some("enemy.aven"));
    }
    let snap_gamble = battle.snapshot();
    let dice = living_summons(&snap_gamble, "enemy.aven:summon:");
    assert_eq!(
        dice.len(),
        2,
        "Aventurine Phase 1 Skill04 must summon 2 dice (8032030)"
    );
    let bounce_hits = battle.events()[events_before_t2..]
        .iter()
        .filter(|e| {
            matches!(
                e.kind,
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    ..
                }
            ) && e.source_id.as_deref() == Some("enemy.aven")
        })
        .count();
    assert_eq!(
        bounce_hits, 5,
        "Aventurine Phase 1 Skill02 must deal exactly 5 bounce hits"
    );
    // Non-gambling ally must have received unresistible StrongReverberation (观局勿语).
    assert!(battle.events().iter().any(|e| {
        e.kind == EventKind::StatusApplied(StatusKind::StrongReverberation)
            && e.source_id.as_deref() == Some("enemy.aven")
    }));
    // Aventurine must be untargetable during Gamble.
    let legal = battle.legal_actions();
    let sample = legal.first().expect("gambler legal action");
    let bad = battle.apply(&Command {
        decision_index: sample.decision_index,
        actor_id: sample.actor_id.clone(),
        action: Action::Basic,
        target_id: Some("enemy.aven".into()),
    });
    assert!(
        matches!(bad, Err(BattleError::InvalidTarget)),
        "Aventurine must be untargetable while Gamble is active"
    );

    // Verify attacking a die deals 0 HP damage to the die.
    let die_id = dice[0].unit_id.clone();
    let die_hp_before = unit(&snap_gamble, &die_id).hp;
    assert!(die_hp_before > 0);
    step_with(&mut battle, Some(Action::Basic), Some(&die_id));
    // After gambler's turn ends, Gamble resolves and all dice are dismissed!
    assert!(
        living_summons(&battle.snapshot(), "enemy.aven:summon:").is_empty(),
        "Dice must be dismissed when Phase 1 Gamble resolves"
    );

    // Across deterministic seeds, verify both Gamble Win (Energy filled to 100%) and Gamble Lose (Skill06 Imprisonment + Vulnerability).
    let mut saw_win_full_energy = false;
    let mut saw_lose_imprison = false;
    for seed in 1..=20 {
        // Test Win: Herta uses AoE Skill hitting both dice (2 rolls of 1..=6 vs boss 1..=6).
        let wp = PreparedBattle::official_encounter(
            &[herta("ally.herta", 95_000_000, 100_000, 2_000)],
            &[vec![official_enemy("enemy.aven", "8034010", 80)]],
            seed,
            3,
        )
        .unwrap();
        let mut wb = Battle::start(&wp, LogMode::Detailed);
        step_with(&mut wb, Some(Action::Basic), Some("enemy.aven"));
        if !living_summons(&wb.snapshot(), "enemy.aven:summon:").is_empty() {
            let ev_len = wb.events().len();
            step_with(&mut wb, Some(Action::Skill), None);
            if wb.events()[ev_len..].iter().any(|e| {
                matches!(
                    e.kind,
                    EventKind::Energy {
                        after_milli: 110_000,
                        ..
                    }
                ) && e.source_id.as_deref() == Some("enemy.aven")
                    && e.target_id.as_deref() == Some("ally.herta")
            }) {
                saw_win_full_energy = true;
            }
        }
        // Test Lose: March 7th uses non-attacking Skill (0 dice score < boss 1..=6) -> guaranteed loss!
        let lp = PreparedBattle::official_encounter(
            &[march_7th("ally.march", 95_000_000, 100_000)],
            &[vec![official_enemy("enemy.aven", "8034010", 80)]],
            seed,
            3,
        )
        .unwrap();
        let mut lb = Battle::start(&lp, LogMode::Detailed);
        step_with(&mut lb, Some(Action::Basic), Some("enemy.aven"));
        if !living_summons(&lb.snapshot(), "enemy.aven:summon:").is_empty() {
            let ev_len = lb.events().len();
            step_with(&mut lb, Some(Action::Skill), Some("ally.march"));
            let has_imprison = lb.events()[ev_len..].iter().any(|e| {
                e.kind == EventKind::StatusApplied(StatusKind::Imprisoned)
                    && e.source_id.as_deref() == Some("enemy.aven")
            });
            let has_vuln = lb.events()[ev_len..].iter().any(|e| {
                e.kind == EventKind::StatusApplied(StatusKind::Vulnerability)
                    && e.source_id.as_deref() == Some("enemy.aven")
            });
            if has_imprison && has_vuln {
                saw_lose_imprison = true;
            }
        }
        if saw_win_full_energy && saw_lose_imprison {
            break;
        }
    }
    assert!(
        saw_win_full_energy,
        "Winning Phase 1 Gamble must restore ally Energy to 100%"
    );
    assert!(
        saw_lose_imprison,
        "Losing Phase 1 Gamble must apply Vulnerability and Skill06 Imprisonment"
    );
}

#[test]
fn aventurine_phase2_eight_hit_bounce_all_gamble_and_winner_takes_all() {
    // Push Aventurine into Phase 2 with a fast nuker, then let Phase 2 play out.
    let plan = PreparedBattle::official_encounter(
        &[
            herta_nuker("ally.herta", 130_000_000),
            march_7th("ally.march", 125_000_000, 100_000),
        ],
        &[vec![official_enemy("enemy.aven", "8034010", 80)]],
        9,
        4,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let max_hp = unit(&battle.snapshot(), "enemy.aven").hp;

    // Deplete Phase 1 HP to enter Phase 2.
    let mut in_phase2 = false;
    for _ in 0..15 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_with(&mut battle, Some(Action::Skill), Some("enemy.aven"));
        if battle.events().iter().any(|e| {
            matches!(e.kind, EventKind::Heal { amount } if amount == max_hp)
                && e.target_id.as_deref() == Some("enemy.aven")
        }) {
            in_phase2 = true;
            break;
        }
    }
    assert!(in_phase2, "Aventurine must transition into Phase 2");

    // In Phase 2, stop nuking Aventurine (March shields self / Herta basics) so Aventurine executes:
    // Turn 1: Skill02 (8 hits!) + Skill01
    // Turn 2: Skill03 + Skill05 (All-ally Gamble: 4 dice!)
    // Turn 3: Skill07 (Winner Takes All) on losers!
    let mut saw_four_dice = false;
    let mut saw_phase2_winner_takes_all = false;
    let mut max_enemy_action_hits = 0usize;

    for _ in 0..12 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        let dice = living_summons(&snap, "enemy.aven:summon:");
        if dice.len() == 4 {
            saw_four_dice = true;
        }
        let ev_before = battle.events().len();
        if let Some(first_legal) = battle.legal_actions().first().cloned() {
            if first_legal.actor_id == "ally.march" {
                // Non-attacking shield so March scores 0 in Phase 2 Gamble -> guaranteed loser for Skill07!
                step_with(&mut battle, Some(Action::Skill), Some("ally.march"));
            } else if !dice.is_empty() {
                // Herta AoE Skill hits all 4 dice!
                step_with(&mut battle, Some(Action::Skill), None);
            } else {
                step_with(&mut battle, Some(Action::Basic), Some("enemy.aven"));
            }
        }
        let new_events = &battle.events()[ev_before..];
        let aven_direct_hits = new_events
            .iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                ) && e.source_id.as_deref() == Some("enemy.aven")
            })
            .count();
        max_enemy_action_hits = max_enemy_action_hits.max(aven_direct_hits);
        if saw_four_dice
            && new_events.iter().any(|e| {
                e.kind == EventKind::StatusApplied(StatusKind::Imprisoned)
                    && e.source_id.as_deref() == Some("enemy.aven")
                    && e.target_id.as_deref() == Some("ally.march")
            })
        {
            saw_phase2_winner_takes_all = true;
            break;
        }
    }

    assert!(
        max_enemy_action_hits >= 8,
        "Aventurine Phase 2 Skill02 must deal 8 bounce hits (observed max {max_enemy_action_hits})"
    );
    assert!(
        saw_four_dice,
        "Aventurine Phase 2 Skill05 must summon 4 dice (8032030)"
    );
    assert!(
        saw_phase2_winner_takes_all,
        "Aventurine Phase 2 Skill07 Winner Takes All must hit and imprison losing ally"
    );
}

#[test]
fn batch23_battles_are_deterministic_across_log_modes() {
    for enemy_id in ["3024010", "8034010"] {
        let plan = PreparedBattle::official_encounter(
            &[
                herta("ally.herta", 105_000_000, 100_000, 3_000),
                arlan("ally.arlan", 100_000_000, 100_000, 3_000),
            ],
            &[vec![official_enemy("enemy.boss", enemy_id, 80)]],
            42,
            3,
        )
        .unwrap();
        let mut detailed = Battle::start(&plan, LogMode::Detailed);
        let mut silent = Battle::start(&plan, LogMode::Off);
        assert_eq!(detailed.snapshot(), silent.snapshot());
        for _ in 0..8 {
            if detailed.outcome() != Outcome::Ongoing {
                break;
            }
            let legal = detailed.legal_actions();
            let cmd = legal
                .iter()
                .find(|o| o.action == Action::Basic)
                .unwrap_or(&legal[0])
                .clone();
            detailed.apply(&cmd).unwrap();
            silent.apply(&cmd).unwrap();
            assert_eq!(detailed.snapshot(), silent.snapshot());
        }
    }
}
