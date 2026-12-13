//! Official enemy integration tests (batch05_b).

use super::batch05_a::*;
use star_rail_battle_core::{
    Action, Battle, Command, DamageKind, EventKind, LogMode, PreparedBattle, StatusKind,
};

#[test]
fn present_inebriated_in_revelry_inflicts_dots_detonates_at_125_percent_and_cancels_on_cleanse_or_break()
 {
    present_inebriated_part1_detonate();
    present_inebriated_part2_cleanse();
    present_inebriated_part3_break();
}

fn present_inebriated_part1_detonate() {
    // Branch A: Slow ally lets 3003050 act Turn 1 (Skill02 + Skill04 -> Wind Shear + Shock + Charge)
    // and Turn 2 (Skill05 -> 125% DoT detonation + clears all DoTs).
    let plan_detonate = PreparedBattle::official_encounter(
        &[herta("ally.herta", 65_000_000, 80_000, 75)],
        &[vec![enemy("enemy.wine", "3003050", 80)]],
        53,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan_detonate, LogMode::Detailed);
    // Lv80 SPD of 3003050 = 158.4 -> Turn 1 AV 63.1, Turn 2 AV 126.3; Herta SPD 65 -> Turn 1 AV 153.8.
    // Count DoT detonation events occurring right before `StatusExpired(EnemyEnhanced)` (Skill05).
    let expire_idx = battle
        .events()
        .iter()
        .position(|event| {
            event.target_id.as_deref() == Some("enemy.wine")
                && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        })
        .expect("Skill05 must expire EnemyEnhanced");
    let detonation_hits: Vec<u32> = battle.events()[..expire_idx]
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                amount,
                ..
            } if event.target_id.as_deref() == Some("ally.herta") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        detonation_hits.len(),
        2,
        "Skill05 must detonate both Wind Shear and Shock DoTs applied by Turn 1 Skill02+Skill04"
    );
    // Because Skill02 applied 1 stack of Wind Shear or Shock and Skill04 applied 1 stack of each,
    // one DoT is at 2 stacks (2 * 120% * 125% = 300% ATK) and the other at 1 stack (120% * 125% = 150% ATK).
    let max_hit = *detonation_hits.iter().max().unwrap();
    let min_hit = *detonation_hits.iter().min().unwrap();
    assert!(
        (i64::from(max_hit) - i64::from(min_hit * 2)).abs() <= 2,
        "2-stack DoT detonation should be 2x the 1-stack DoT detonation ({detonation_hits:?})"
    );
}

fn present_inebriated_part2_cleanse() {
    // Branch B: Cleansing all ally DoTs after Skill04 immediately cancels DotChargeMonitor (no Skill05 detonation).
    // At SPD 260 vs 3003050's 158.4: Natasha acts at AV 38.5 (before Turn 1), AV 76.9 (cleanses DoT #1),
    // and AV 115.4 (cleanses DoT #2) before 3003050's Turn 2 at AV 126.3.
    let plan_cleanse_cancel = PreparedBattle::official_encounter(
        &[natasha("ally.nat", 260_000_000, 80_000, true)],
        &[vec![enemy("enemy.wine", "3003050", 80)]],
        61,
        5,
    )
    .unwrap();
    let mut cb = Battle::start(&plan_cleanse_cancel, LogMode::Detailed);
    cb.apply(&Command {
        decision_index: 0,
        actor_id: "ally.nat".into(),
        action: Action::Basic,
        target_id: Some("enemy.wine".into()),
    })
    .unwrap();
    assert!(cb.events().iter().any(|event| {
        event.target_id.as_deref() == Some("enemy.wine")
            && event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    }));
    let after_charge = cb.events().len();
    cb.apply(&Command {
        decision_index: 1,
        actor_id: "ally.nat".into(),
        action: Action::Skill,
        target_id: Some("ally.nat".into()),
    })
    .unwrap();
    cb.apply(&Command {
        decision_index: 2,
        actor_id: "ally.nat".into(),
        action: Action::Skill,
        target_id: Some("ally.nat".into()),
    })
    .unwrap();
    assert!(
        cb.events()[after_charge..].iter().any(|event| {
            event.target_id.as_deref() == Some("enemy.wine")
                && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }),
        "cleansing all ally DoTs must immediately cancel 3003050's charged detonation"
    );
}

fn present_inebriated_part3_break() {
    // Branch C: Weakness Break also cancels 3003050's charge.
    let plan_break = PreparedBattle::official_encounter(
        &[
            hook("ally.hook", 220_000_000, 80_000),
            natasha("ally.nat", 210_000_000, 80_000, false),
            herta("ally.herta", 200_000_000, 80_000, 75),
            pela("ally.pela", 190_000_000, 80_000),
        ],
        &[vec![enemy("enemy.wine", "3003050", 80)]],
        67,
        5,
    )
    .unwrap();
    let mut bb = Battle::start(&plan_break, LogMode::Detailed);
    // Whittle toughness (100) down with Hook Fire Skills (20) + Natasha Physical Basics (10) while keeping >0 before charge.
    let mut step = 0;
    while !bb.events().iter().any(|event| {
        event.target_id.as_deref() == Some("enemy.wine")
            && event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    }) {
        let actor = bb.ordinary_actor().unwrap().to_owned();
        let toughness = unit(&bb.snapshot(), "enemy.wine").toughness;
        let command = if actor == "ally.hook" && toughness > 20 && bb.snapshot().skill_points > 0 {
            Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Skill,
                target_id: Some("enemy.wine".into()),
            }
        } else if actor == "ally.nat" && toughness <= 20 && bb.snapshot().skill_points > 0 {
            Command {
                decision_index: step,
                actor_id: actor.clone(),
                action: Action::Skill,
                target_id: Some(actor),
            }
        } else {
            Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.wine".into()),
            }
        };
        bb.apply(&command).unwrap();
        step += 1;
    }
    let before_break = bb.events().len();
    while unit(&bb.snapshot(), "enemy.wine").toughness > 0 {
        let actor = bb.ordinary_actor().unwrap().to_owned();
        let action = if actor == "ally.hook" && bb.snapshot().skill_points > 0 {
            Action::Skill
        } else {
            Action::Basic
        };
        bb.apply(&Command {
            decision_index: step,
            actor_id: actor,
            action,
            target_id: Some("enemy.wine".into()),
        })
        .unwrap();
        step += 1;
    }
    assert!(bb.events()[before_break..].iter().any(|event| {
        event.target_id.as_deref() == Some("enemy.wine")
            && event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
    }));
}

#[test]
fn shell_of_faded_rage_safeguard_and_unmingled_flame_bounce_scaling_and_break_reset() {
    shell_of_faded_rage_part1_break_safeguard();
    shell_of_faded_rage_part2_bounce();
}

fn shell_of_faded_rage_part1_break_safeguard() {
    // Branch A: Safeguard (-60% unbroken DMG taken, +75% extra break delay, +50% broken vulnerability).
    let plan = PreparedBattle::official_encounter(
        &[
            herta("ally.herta", 200_000_000, 80_000, 75),
            arlan("ally.arlan", 195_000_000, 80_000, 100),
            serval("ally.serval", 190_000_000, 80_000),
            bailu("ally.bailu", 185_000_000, 80_000),
        ],
        &[vec![enemy("enemy.shell", "3013010", 80)]],
        71,
        5,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    assert_eq!(unit(&battle.snapshot(), "enemy.shell").vulnerability_bp, 0);

    // Step 0: Herta Ice Basic while Shell is unbroken (toughness 120, Safeguard -60% active).
    battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.shell".into()),
        })
        .unwrap();
    let dmg_unbroken = battle
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("ally.herta") => Some(amount),
            _ => None,
        })
        .expect("unbroken damage");

    // Break Shell (120 toughness) with Thunder allies (Arlan/Serval Skills = 20, Bailu Basic = 10).
    let mut step = 1;
    let mut break_event_start = 0;
    while unit(&battle.snapshot(), "enemy.shell").toughness > 0 {
        let actor = battle.ordinary_actor().unwrap().to_owned();
        if unit(&battle.snapshot(), "enemy.shell").toughness <= 20
            && matches!(actor.as_str(), "ally.arlan" | "ally.serval" | "ally.bailu")
        {
            break_event_start = battle.events().len();
        }
        let action = if matches!(actor.as_str(), "ally.arlan" | "ally.serval")
            && battle.snapshot().skill_points > 0
        {
            Action::Skill
        } else {
            Action::Basic
        };
        battle
            .apply(&Command {
                decision_index: step,
                actor_id: actor,
                action,
                target_id: Some("enemy.shell".into()),
            })
            .unwrap();
        step += 1;
    }

    assert_eq!(
        unit(&battle.snapshot(), "enemy.shell").vulnerability_bp,
        5_000
    );
    let total_break_delay: u64 = battle.events()[break_event_start..]
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::GaugeShifted {
                before_quanta,
                after_quanta,
            } if event.target_id.as_deref() == Some("enemy.shell")
                && after_quanta > before_quanta =>
            {
                Some(after_quanta - before_quanta)
            }
            _ => None,
        })
        .sum();
    assert_eq!(
        total_break_delay, 10_000_000_000_000_000,
        "Safeguard break must apply 25% base + 75% extra delay = 100% GAUGE_FULL"
    );
    shell_of_faded_rage_part1_broken_damage(battle, step, dmg_unbroken);
}

fn shell_of_faded_rage_part1_broken_damage(mut battle: Battle, mut step: u32, dmg_unbroken: u32) {
    // Next Herta Basic while Shell is broken (no 10% toughness reduction, no 60% Safeguard, +50% Vuln -> ~4.167x).
    while battle.ordinary_actor() != Some("ally.herta") {
        let actor = battle.ordinary_actor().unwrap().to_owned();
        battle
            .apply(&Command {
                decision_index: step,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.shell".into()),
            })
            .unwrap();
        step += 1;
    }
    let before_broken_herta = battle.events().len();
    battle
        .apply(&Command {
            decision_index: step,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.shell".into()),
        })
        .unwrap();
    let dmg_broken = battle.events()[before_broken_herta..]
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("ally.herta") => Some(amount),
            _ => None,
        })
        .expect("broken damage");
    let expected_broken = u32::try_from(u64::from(dmg_unbroken) * 150 / 36).unwrap();
    assert!(
        (i64::from(dmg_broken) - i64::from(expected_broken)).abs() <= 5,
        "broken damage {dmg_broken} should be ~4.167x unbroken damage {dmg_unbroken} (expected ~{expected_broken})"
    );
}

fn shell_of_faded_rage_part2_bounce() {
    // Branch B: 无明火 stacks scale Skill07 bounce hits (Turn 1: 4 hits, Turn 2: 5 hits, Turn 3: 8 hits)
    // and consecutive hits never repeat the same ally when 2 allies are alive.
    let bounce_plan = PreparedBattle::official_encounter(
        &[
            herta("ally.herta", 40_000_000, 100_000, 75),
            pela("ally.pela", 39_000_000, 100_000),
        ],
        &[vec![enemy("enemy.shell", "3013010", 80)]],
        73,
        3,
    )
    .unwrap();
    let bounce_battle = Battle::start(&bounce_plan, LogMode::Detailed);
    let mut enemy_attack_segments: Vec<Vec<String>> = Vec::new();
    for event in bounce_battle.events() {
        if event.source_id.as_deref() == Some("enemy.shell") {
            match event.kind {
                EventKind::EnemyAttack => enemy_attack_segments.push(Vec::new()),
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    ..
                } => {
                    if let Some(seg) = enemy_attack_segments.last_mut()
                        && let Some(target) = &event.target_id
                    {
                        seg.push(target.clone());
                    }
                }
                _ => {}
            }
        }
    }
    assert!(
        enemy_attack_segments.len() >= 5,
        "expected at least 5 enemy attack segments in 3 Shell turns, got {enemy_attack_segments:?}"
    );
    assert_eq!(
        enemy_attack_segments[0].len(),
        1,
        "Turn 1 Skill01 single hit"
    );
    assert_eq!(
        enemy_attack_segments[1].len(),
        4,
        "Turn 1 Skill07 = 3+1 hits"
    );
    assert_eq!(
        enemy_attack_segments[2].len(),
        2,
        "Turn 2 Skill06 AoE 2 allies"
    );
    assert_eq!(
        enemy_attack_segments[3].len(),
        5,
        "Turn 2 Skill07 = 3+2 hits"
    );
    assert_eq!(
        enemy_attack_segments[4].len(),
        8,
        "Turn 3 Skill07 = 3+5 hits"
    );
    for seg_idx in [1, 3, 4] {
        for pair in enemy_attack_segments[seg_idx].windows(2) {
            assert_ne!(
                pair[0], pair[1],
                "Skill07 consecutive hits must not repeat same target when >=2 allies live: {:?}",
                enemy_attack_segments[seg_idx]
            );
        }
    }
}
