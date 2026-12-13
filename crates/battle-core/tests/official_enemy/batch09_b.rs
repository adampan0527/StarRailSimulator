//! Official enemy integration tests (batch09_b).

use super::batch09_a::*;
use star_rail_battle_core::{
    Action, Battle, DamageKind, EventKind, LogMode, OfficialEnemy, Outcome, PreparedBattle,
    StatusKind,
};

#[test]
fn winder_goon_charge_alarm_advances_teammates_and_breaks_cleanly() {
    winder_goon_part1_charge_and_alarm();
    winder_goon_part2_break_interrupt();
}

fn winder_goon_part1_charge_and_alarm() {
    // Part 1: Pair Winder Goon (Lv80, 105.6 SPD -> Turn 1 at 94.7 AV, Turn 2 at 189.4 AV)
    // with a slower enemy (8001010 Lv1, 83 SPD -> Turn 1 at 120.5 AV, Turn 2 normally at 241.0 AV).
    let slow_ally = asta("ally.asta", 40_000_000, 50_000, 100, 100);
    let plan = PreparedBattle::official_encounter(
        &[slow_ally],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.clock".into(),
                enemy_id: "3002040".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.mate".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
        ]],
        13,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let clock_events: Vec<_> = battle
        .events()
        .iter()
        .filter(|ev| ev.source_id.as_deref() == Some("enemy.clock"))
        .collect();
    assert!(
        clock_events
            .iter()
            .any(|ev| ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)),
        "Winder Goon Turn 1 must cast 预定闹钟 (Charge)"
    );
    assert!(
        clock_events.iter().any(|ev| {
            ev.target_id.as_deref() == Some("enemy.mate")
                && matches!(
                    ev.kind,
                    EventKind::GaugeShifted {
                        after_quanta: 0,
                        ..
                    }
                )
        }),
        "Winder Goon Turn 2 Action 1 起床铃声 must advance teammate to 0 AV"
    );
    assert!(
        !clock_events.iter().any(|ev| {
            ev.target_id.as_deref() == Some("enemy.clock")
                && matches!(
                    ev.kind,
                    EventKind::GaugeShifted {
                        after_quanta: 0,
                        ..
                    }
                )
        }),
        "起床铃声 must NOT advance Winder Goon itself"
    );
    let clock_damage_hits = clock_events
        .iter()
        .filter(|ev| matches!(ev.kind, EventKind::Damage { .. }))
        .count();
    assert_eq!(
        clock_damage_hits, 1,
        "Winder Goon must deal damage exactly once across Turns 1-2 (Turn 2 Action 2 清醒铁拳)"
    );
    let mate_turns: Vec<u64> = battle
        .events()
        .iter()
        .filter(|ev| {
            ev.source_id.as_deref() == Some("enemy.mate") && ev.kind == EventKind::TurnStarted
        })
        .map(|ev| ev.av_micros)
        .collect();
    assert_eq!(mate_turns.len(), 2);
    assert!(
        mate_turns[1] < 215_000_000,
        "Teammate's 2nd turn must be advanced to ~208.33 AV (was {})",
        mate_turns[1]
    );
}

fn winder_goon_part2_break_interrupt() {
    // Part 2: Breaking Winder Goon while charging cancels Charge + OneMorePerTurn and resets AIFlag to 1!
    let s = serval("ally.serval", 90_000_000, 30_000, 100, 100);
    let a = arlan("ally.arlan", 89_000_000, 30_000, 100, 100);
    let plan2 = PreparedBattle::official_encounter(
        &[s, a],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.clock".into(),
                enemy_id: "3002040".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.mate".into(),
                enemy_id: "8001010".into(),
                level: 80,
            },
        ]],
        17,
        5,
    )
    .unwrap();
    let mut b2 = Battle::start(&plan2, LogMode::Detailed);
    act(&mut b2, "ally.serval", Action::Skill, Some("enemy.clock"));
    let before_break = b2.events().len();
    act(&mut b2, "ally.arlan", Action::Skill, Some("enemy.clock"));
    assert_eq!(unit(&b2.snapshot(), "enemy.clock").toughness, 0);
    assert!(b2.events()[before_break..].iter().any(|ev| {
        ev.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            && ev.target_id.as_deref() == Some("enemy.clock")
    }));
    let before_recovery = b2.events().len();
    for _ in 0..4 {
        let actor = b2.ordinary_actor().unwrap().to_string();
        act(&mut b2, &actor, Action::Basic, Some("enemy.mate"));
        let clock_acted = b2.events()[before_recovery..].iter().any(|ev| {
            ev.source_id.as_deref() == Some("enemy.clock")
                && ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        });
        if clock_acted {
            break;
        }
    }
    let post_recovery_clock: Vec<_> = b2.events()[before_recovery..]
        .iter()
        .filter(|ev| ev.source_id.as_deref() == Some("enemy.clock"))
        .collect();
    assert!(
        post_recovery_clock
            .iter()
            .any(|ev| ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)),
        "Broken Winder Goon must restart at Skill01 预定闹钟 after recovering"
    );
    assert!(
        !post_recovery_clock.iter().any(|ev| matches!(
            ev.kind,
            EventKind::GaugeShifted {
                after_quanta: 0,
                ..
            }
        )),
        "Broken Winder Goon must NOT cast 起床铃声 after break interrupt"
    );
    assert!(
        !post_recovery_clock
            .iter()
            .any(|ev| matches!(ev.kind, EventKind::Damage { .. })),
        "Broken Winder Goon must NOT take 2 actions (清醒铁拳) after break interrupt"
    );
}

#[test]
fn insatiable_vanity_possesses_highest_rank_heals_adds_weaknesses_break_vuln_and_self_destructs() {
    insatiable_vanity_part1_possession_and_heal();
    insatiable_vanity_part2_break_vuln();
    insatiable_vanity_part3_cleanse_and_self_destruct();
}

fn insatiable_vanity_part1_possession_and_heal() {
    // Part 1: Rank priority (Elite > Regular), Physical/Fire weakness implant, 35% post-attack heal.
    let nat = natasha("ally.nat", 150_000_000, 30_000, 2_000, 100);
    let ast = asta("ally.asta", 145_000_000, 30_000, 2_000, 100);
    let plan = PreparedBattle::official_encounter(
        &[nat, ast],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.regular".into(),
                enemy_id: "8001010".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.elite".into(),
                enemy_id: "1013020".into(), // 精英, weaknesses: Ice/Thunder/Imaginary (NO Physical/Fire!)
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.ghost".into(),
                enemy_id: "3012040".into(), // 198 SPD @ Lv80 -> acts first!
                level: 80,
            },
        ]],
        23,
        5,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let snap = battle.snapshot();
    assert_eq!(unit(&snap, "enemy.ghost").hp, 0);
    assert_eq!(
        unit(&snap, "ally.nat").energy_milli,
        45_000,
        "Ghost self-defeat must NOT grant kill energy"
    );
    assert!(battle.events().iter().any(|ev| {
        ev.source_id.as_deref() == Some("enemy.ghost")
            && ev.target_id.as_deref() == Some("enemy.elite")
            && ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    }));

    let elite_toughness_before = unit(&snap, "enemy.elite").toughness;
    let events_before = battle.events().len();
    act(&mut battle, "ally.nat", Action::Basic, Some("enemy.elite"));
    let snap_after_nat = battle.snapshot();
    assert_eq!(
        unit(&snap_after_nat, "enemy.elite").toughness,
        elite_toughness_before - 10,
        "虚骄冠冕 must grant Physical weakness to possessed enemy"
    );
    let direct_hp_loss: u32 = battle.events()[events_before..]
        .iter()
        .filter_map(|ev| match ev.kind {
            EventKind::Damage { hp_loss, .. } if ev.target_id.as_deref() == Some("enemy.elite") => {
                Some(hp_loss)
            }
            _ => None,
        })
        .sum();
    let heal_amount: u32 = battle.events()[events_before..]
        .iter()
        .filter_map(|ev| match ev.kind {
            EventKind::Heal { amount } if ev.target_id.as_deref() == Some("enemy.elite") => {
                Some(amount)
            }
            _ => None,
        })
        .sum();
    assert!(direct_hp_loss > 0);
    assert_eq!(
        heal_amount,
        (u64::from(direct_hp_loss) * 3_500 / 10_000) as u32,
        "Possessed enemy must heal exactly 35% of non-DoT/non-Break damage taken"
    );
}

fn insatiable_vanity_run_break_scenario(with_ghost: bool) -> (u32, u32, bool, u16) {
    let ast_b = asta("ally.asta", 120_000_000, 30_000, 500, 100);
    let nat_b = natasha("ally.nat", 115_000_000, 30_000, 500, 100);
    let mut wave = vec![OfficialEnemy {
        unit_id: "enemy.target".into(),
        enemy_id: "8001020".into(), // 霜晶造物: 10 toughness, weak to Fire/Wind (NOT Physical!)
        level: 80,
    }];
    if with_ghost {
        wave.push(OfficialEnemy {
            unit_id: "enemy.ghost".into(),
            enemy_id: "3012040".into(),
            level: 80,
        });
    }
    let plan_b = PreparedBattle::official_encounter(&[ast_b, nat_b], &[wave], 31, 5).unwrap();
    let mut b = Battle::start(&plan_b, LogMode::Detailed);
    // Asta Basic (10 Fire toughness -> 0/10 BREAK!) immediately breaks Frostspawn on Turn 1!
    let before_break = b.events().len();
    act(&mut b, "ally.asta", Action::Basic, Some("enemy.target"));
    let break_dmg = b.events()[before_break..]
        .iter()
        .filter_map(|ev| match ev.kind {
            EventKind::Damage {
                kind: DamageKind::WeaknessBreak,
                amount,
                ..
            } if ev.target_id.as_deref() == Some("enemy.target") => Some(amount),
            _ => None,
        })
        .sum::<u32>();
    let heal_on_break = b.events()[before_break..]
        .iter()
        .filter_map(|ev| match ev.kind {
            EventKind::Heal { amount } if ev.target_id.as_deref() == Some("enemy.target") => {
                Some(amount)
            }
            _ => None,
        })
        .sum::<u32>();
    let crown_expired = b.events()[before_break..].iter().any(|ev| {
        ev.target_id.as_deref() == Some("enemy.target")
            && ev.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
    });
    let mut toughness_after_post_recovery_physical = 0;
    for _ in 0..8 {
        if b.outcome() != Outcome::Ongoing {
            break;
        }
        let actor = b.ordinary_actor().unwrap().to_string();
        if actor == "ally.nat" && unit(&b.snapshot(), "enemy.target").toughness > 0 {
            let before_t = unit(&b.snapshot(), "enemy.target").toughness;
            act(&mut b, &actor, Action::Basic, Some("enemy.target"));
            let after_t = unit(&b.snapshot(), "enemy.target").toughness;
            toughness_after_post_recovery_physical = before_t - after_t;
            break;
        }
        if actor == "ally.nat" {
            act(&mut b, &actor, Action::Skill, Some("ally.nat"));
        } else {
            act(&mut b, &actor, Action::Basic, Some("enemy.target"));
        }
    }
    (
        break_dmg,
        heal_on_break,
        crown_expired,
        toughness_after_post_recovery_physical,
    )
}

fn insatiable_vanity_part2_break_vuln() {
    // Part 2: +100% Break DMG vulnerability AND Crown removal on Break (no heal on breaking attack!).
    let (base_break_dmg, _, _, _) = insatiable_vanity_run_break_scenario(false);
    let (crown_break_dmg, heal_on_break, crown_expired, post_recovery_phys_drop) =
        insatiable_vanity_run_break_scenario(true);
    assert!(base_break_dmg > 0);
    assert!(
        crown_break_dmg.abs_diff(base_break_dmg * 2) <= 1,
        "虚骄冠冕 must increase Break DMG taken by +100% (got {crown_break_dmg} vs 2x {base_break_dmg})"
    );
    assert_eq!(
        heal_on_break, 0,
        "Possessed enemy must NOT heal on the Weakness-Breaking attack"
    );
    assert!(
        crown_expired,
        "虚骄冠冕 must be removed upon Weakness Break"
    );
    assert_eq!(
        post_recovery_phys_drop, 0,
        "After 虚骄冠冕 is removed on Break, extra Physical weakness must be gone"
    );
}

fn insatiable_vanity_part3_cleanse_and_self_destruct() {
    // Part 2b: When a target is already Weakness Broken & Frozen before 3012040 acts,
    // 浮名加封 cleanses Frozen and immediately restores full Toughness!
    let fast_herta = herta("ally.herta", 250_000_000, 30_000, 200, 100);
    let plan_cc = PreparedBattle::official_encounter(
        &[fast_herta],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.target".into(),
                enemy_id: "8001010".into(), // 炎华造物: 10 toughness, Ice weakness -> Herta Skill breaks + freezes!
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.ghost".into(),
                enemy_id: "3012040".into(), // 180 SPD -> acts right after Herta (250 SPD)!
                level: 80,
            },
        ]],
        77,
        3,
    )
    .unwrap();
    let mut b_cc = Battle::start(&plan_cc, LogMode::Detailed);
    // Herta (250 SPD) breaks enemy.target (10 -> 0) before Ghost (180 SPD) acts!
    let before_herta = b_cc.events().len();
    act(&mut b_cc, "ally.herta", Action::Skill, None);
    // Ghost acted at 55.5 AV right after Herta's turn (40 AV) and possessed enemy.target:
    // verify enemy.target was broken by Herta and then restored to full 10/10 toughness by Ghost!
    assert!(b_cc.events()[before_herta..].iter().any(|ev| {
        ev.target_id.as_deref() == Some("enemy.target") && ev.kind == EventKind::WeaknessBroken
    }));
    assert_eq!(
        unit(&b_cc.snapshot(), "enemy.target").toughness,
        10,
        "浮名加封 must restore full toughness on a Broken teammate"
    );
    assert_eq!(unit(&b_cc.snapshot(), "enemy.ghost").hp, 0);

    // Part 3: Passive 本真沉沦 self-destructs 3012040 when the last non-3012040 enemy is defeated!
    let fast_killer = asta("ally.asta", 250_000_000, 10_000, 100_000, 100);
    let plan3 = PreparedBattle::official_encounter(
        &[fast_killer],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.spawn".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
            OfficialEnemy {
                unit_id: "enemy.ghost".into(),
                enemy_id: "3012040".into(),
                level: 80,
            },
        ]],
        41,
        3,
    )
    .unwrap();
    let mut b3 = Battle::start(&plan3, LogMode::Detailed);
    act(&mut b3, "ally.asta", Action::Basic, Some("enemy.spawn"));
    assert_eq!(b3.outcome(), Outcome::Victory);
    assert_eq!(unit(&b3.snapshot(), "enemy.ghost").hp, 0);
}

#[test]
fn wooden_lupus_summons_shadow_jackhyena_with_inherited_hp_delay_and_no_resummon() {
    wooden_lupus_part1_summon_and_attack();
    wooden_lupus_part2_full_field_fallback();
}

fn wooden_lupus_part1_summon_and_attack() {
    // Part 1: Fast ally damages Wooden Lupus (2022050) before its Turn 1.
    let ally = natasha("ally.nat", 150_000_000, 50_000, 2_000, 100);
    let plan = PreparedBattle::official_encounter(
        &[ally],
        &[vec![OfficialEnemy {
            unit_id: "enemy.lupus".into(),
            enemy_id: "2022050".into(),
            level: 80,
        }]],
        53,
        5,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let lupus_max_hp = unit(&battle.snapshot(), "enemy.lupus").max_hp;
    assert_eq!(unit(&battle.snapshot(), "enemy.lupus").max_toughness, 30);
    act(&mut battle, "ally.nat", Action::Basic, Some("enemy.lupus"));
    // Lupus took Turn 1 (啸聚) at ~75.76 AV! Next decision is Natasha's 2nd turn at 133.33 AV.
    let snap = battle.snapshot();
    let lupus = unit(&snap, "enemy.lupus");
    assert!(lupus.hp < lupus_max_hp);
    let living_summons: Vec<_> = snap
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("enemy.lupus:summon:") && u.hp > 0)
        .collect();
    assert_eq!(
        living_summons.len(),
        1,
        "Wooden Lupus Turn 1 must summon exactly 1 Shadow Jackhyena"
    );
    let clone = living_summons[0];
    assert_eq!(
        clone.hp, lupus.hp,
        "Shadow Jackhyena must inherit Wooden Lupus's current HP"
    );
    assert_eq!(
        clone.max_hp, lupus.max_hp,
        "Shadow Jackhyena must inherit Wooden Lupus's max HP"
    );
    assert_eq!(
        clone.max_toughness, 20,
        "Shadow Jackhyena must have 20 toughness (StanceBase=60)"
    );

    let clone_entry = battle
        .action_order()
        .into_iter()
        .find(|entry| entry.unit_id == clone.unit_id)
        .expect("clone on action bar");
    // Lupus acted at 83.333333 AV (120 SPD); clone spawned with DelayRatio=0.8 -> 66.666667 AV -> acts at 150.0 AV.
    // At Natasha's 2nd turn (133.333333 AV), remaining AV is 16.666667 AV (16_666_667 micros).
    assert_eq!(
        clone_entry.remaining_av_micros, 16_666_667,
        "Shadow Jackhyena with DelayRatio=0.8 must have exact remaining AV of 16.666667"
    );

    // Natasha uses Skill on self so both Clone Turn 1 and Lupus Turn 2 execute, and Shock ticks at Natasha's next turn start.
    let events_before = battle.events().len();
    act(&mut battle, "ally.nat", Action::Skill, Some("ally.nat"));
    let snap2 = battle.snapshot();
    let living_summons_after = snap2
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("enemy.lupus:summon:") && u.hp > 0)
        .count();
    assert_eq!(
        living_summons_after, 1,
        "Shadow Jackhyena must NEVER summon another clone, and Lupus Turn 2 casts 狼餐"
    );
    let clone_damaged = battle.events()[events_before..].iter().any(|ev| {
        ev.source_id.as_deref() == Some(clone.unit_id.as_str())
            && matches!(ev.kind, EventKind::Damage { .. })
    });
    let lupus_damaged = battle.events()[events_before..].iter().any(|ev| {
        ev.source_id.as_deref() == Some("enemy.lupus")
            && matches!(ev.kind, EventKind::Damage { .. })
    });
    let shock_dot_ticked = battle.events()[events_before..].iter().any(|ev| {
        ev.target_id.as_deref() == Some("ally.nat")
            && matches!(
                ev.kind,
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    ..
                }
            )
    });
    assert!(clone_damaged, "Shadow Jackhyena must attack with 狼餐");
    assert!(lupus_damaged, "Wooden Lupus Turn 2 must attack with 狼餐");
    assert!(
        shock_dot_ticked,
        "狼餐 must inflict Shock (100% base chance) that ticks for DoT damage at ally turn start"
    );
}

fn wooden_lupus_part2_full_field_fallback() {
    // Part 2: When field is already full (5 living enemies), Wooden Lupus Turn 1 uses 狼餐 instead of 啸聚!
    let slow_ally = natasha("ally.nat", 80_000_000, 50_000, 100, 100);
    let plan_full = PreparedBattle::official_encounter(
        &[slow_ally],
        &[vec![
            OfficialEnemy {
                unit_id: "enemy.lupus".into(),
                enemy_id: "2022050".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "enemy.m1".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
            OfficialEnemy {
                unit_id: "enemy.m2".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
            OfficialEnemy {
                unit_id: "enemy.m3".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
            OfficialEnemy {
                unit_id: "enemy.m4".into(),
                enemy_id: "8001010".into(),
                level: 1,
            },
        ]],
        61,
        3,
    )
    .unwrap();
    let battle_full = Battle::start(&plan_full, LogMode::Detailed);
    assert!(
        battle_full.events().iter().any(|ev| {
            ev.source_id.as_deref() == Some("enemy.lupus")
                && matches!(ev.kind, EventKind::Damage { .. })
        }),
        "Wooden Lupus must fall back to 狼餐 when 5 enemies are already on the field"
    );
}

#[test]
fn batch9_log_off_matches_detailed_deterministically() {
    let plan = PreparedBattle::official_encounter(
        &[
            asta("ally.asta", 130_000_000, 30_000, 1_500, 100),
            natasha("ally.nat", 125_000_000, 30_000, 1_000, 100),
        ],
        &[vec![
            OfficialEnemy {
                unit_id: "e.tv".into(),
                enemy_id: "3002010".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "e.seller".into(),
                enemy_id: "3002020".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "e.clock".into(),
                enemy_id: "3002040".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "e.ghost".into(),
                enemy_id: "3012040".into(),
                level: 80,
            },
            OfficialEnemy {
                unit_id: "e.lupus".into(),
                enemy_id: "2022050".into(),
                level: 80,
            },
        ]],
        99,
        3,
    )
    .unwrap();
    let mut detailed = Battle::start(&plan, LogMode::Detailed);
    let mut silent = Battle::start(&plan, LogMode::Off);
    for _ in 0..6 {
        if detailed.outcome() != Outcome::Ongoing {
            break;
        }
        let cmd = detailed.legal_actions()[0].clone();
        detailed.apply(&cmd).unwrap();
        silent.apply(&cmd).unwrap();
    }
    assert_eq!(detailed.snapshot(), silent.snapshot());
    assert!(silent.events().is_empty());
}
