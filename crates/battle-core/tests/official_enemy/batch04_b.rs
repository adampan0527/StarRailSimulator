//! Official enemy integration tests (batch04_b).

use super::batch04_a::*;
use star_rail_battle_core::{
    Action, Battle, Command, DamageKind, EventKind, LogMode, PreparedBattle, StatusKind,
    official_enemy_stats,
};

#[test]
fn bubble_hound_stacks_soulglad_revelry_scales_damage_and_deathrattle_buffs_and_bleeds_adjacent() {
    bubble_hound_part1_soulglad_revelry_stacks();
    bubble_hound_part2_deathrattle_adjacent();
}

fn bubble_hound_part1_soulglad_revelry_stacks() {
    // Part 1: SoulGlad Revelry stacks on hit (up to 4) and scales Skill01 (250% + 30%/stack).
    let unstacked_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 60_000_000, 40_000, 1_000)],
        &[vec![enemy("enemy.dog", "3002030", 80)]],
        5,
        3,
    )
    .unwrap();
    let unstacked = Battle::start(&unstacked_plan, LogMode::Detailed);
    let dmg_at_0_stacks = unstacked
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.dog") => Some(amount),
            _ => None,
        })
        .expect("unstacked Bubble Hound attack damage");

    let stacked_plan = PreparedBattle::official_encounter(
        &[
            herta("ally.h1", 250_000_000, 40_000, 500),
            march_7th("ally.m1", 240_000_000, 40_000, 500),
        ],
        &[vec![enemy("enemy.dog", "3002030", 80)]],
        5,
        3,
    )
    .unwrap();
    let mut stacked = Battle::start(&stacked_plan, LogMode::Detailed);
    // Two fast allies hit Bubble Hound (2 stacks -> 250% + 60% = 310% ATK multiplier).
    for _ in 0..2 {
        let snap = stacked.snapshot();
        let actor_id = stacked.legal_actions()[0].actor_id.clone();
        stacked
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id,
                action: Action::Basic,
                target_id: Some("enemy.dog".into()),
            })
            .unwrap();
    }
    // Wait for Bubble Hound's attack.
    while !stacked.events().iter().any(|event| {
        event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.dog")
    }) {
        let snap = stacked.snapshot();
        let actor_id = stacked.legal_actions()[0].actor_id.clone();
        stacked
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id,
                action: Action::Basic,
                target_id: Some("enemy.dog".into()),
            })
            .unwrap();
    }
    let dmg_at_stacked = stacked
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.dog") => Some(amount),
            _ => None,
        })
        .expect("stacked Bubble Hound attack damage");
    assert!(
        dmg_at_stacked > dmg_at_0_stacks,
        "SoulGlad Revelry stacks must increase Bubble Hound Skill01 damage ({dmg_at_stacked} > {dmg_at_0_stacks})"
    );
}

fn bubble_hound_part2_deathrattle_adjacent() {
    // Part 2: Deathrattle 300203002 泼洒甜蜜 hits adjacent enemies (1% Max HP + 10 Physical toughness),
    // grants +30% SPD (2t), and inflicts `stacks` stacks of Bleed (2.5% target Max HP/stack, 2t).
    let left_base_speed = official_enemy_stats("1012010", 80).unwrap().speed_micros;
    let left_speed_up = left_base_speed + left_base_speed * 3_000 / 10_000;
    let boom_plan = PreparedBattle::official_encounter(
        &[
            hook("ally.poke1", 260_000_000, 60_000, 500),
            march_7th("ally.poke2", 250_000_000, 60_000, 500),
            arlan("ally.nuke", 240_000_000, 60_000, 90_000),
        ],
        &[vec![
            enemy("enemy.left", "1012010", 80), // Physical-weak Automaton Hound, 20 toughness -> loses 10 toughness!
            enemy("enemy.dog", "3002030", 80),
            enemy("enemy.right", "2023020", 80), // High HP elite to verify Bleed scales with target Max HP!
            enemy("enemy.far", "8001010", 80),
        ]],
        17,
        3,
    )
    .unwrap();
    let mut boom = Battle::start(&boom_plan, LogMode::Detailed);
    let left_hp_before = unit(&boom.snapshot(), "enemy.left").hp;
    let right_hp_before = unit(&boom.snapshot(), "enemy.right").hp;
    let far_hp_before = unit(&boom.snapshot(), "enemy.far").hp;
    // 2 light pokes + 1 lethal nuke = 3 stacks of SoulGlad Revelry!
    for _ in 0..3 {
        let snap = boom.snapshot();
        let actor_id = boom.legal_actions()[0].actor_id.clone();
        boom.apply(&Command {
            decision_index: snap.decision_index,
            actor_id,
            action: Action::Basic,
            target_id: Some("enemy.dog".into()),
        })
        .unwrap();
    }
    let after_boom = boom.snapshot();
    assert_eq!(unit(&after_boom, "enemy.dog").hp, 0);
    assert!(unit(&after_boom, "enemy.left").hp < left_hp_before);
    assert_eq!(
        unit(&after_boom, "enemy.left").toughness,
        10,
        "Bubble Hound deathrattle must deal 10 Physical toughness to Physical-weak adjacent enemy"
    );
    assert_eq!(
        unit(&after_boom, "enemy.left").speed_micros,
        left_speed_up,
        "Bubble Hound deathrattle must grant +30% SPD to adjacent enemies"
    );
    assert!(unit(&after_boom, "enemy.right").hp < right_hp_before);
    assert_eq!(
        unit(&after_boom, "enemy.far").hp,
        far_hp_before,
        "Bubble Hound deathrattle must NOT damage non-adjacent enemy.far"
    );
    // Advance until enemy.right takes its turn so the 3-stack Bleed (7.5% of elite Max HP) ticks!
    for _ in 0..6 {
        if boom.events().iter().any(|event| {
            matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    hp_loss,
                    ..
                } if hp_loss > 0
            ) && event.target_id.as_deref() == Some("enemy.right")
        }) {
            break;
        }
        let cmd = boom.legal_actions()[0].clone();
        boom.apply(&cmd).unwrap();
    }
    let bleed_tick = boom
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                amount,
                ..
            } if event.target_id.as_deref() == Some("enemy.right") => Some(amount),
            _ => None,
        })
        .expect("Bubble Hound deathrattle Bleed must tick on adjacent enemy.right");
    // 3 stacks * 2.5% = 7.5% of Malefic Ape Max HP (~120k) -> base ~9,000, after DEF/RES/toughness > 2,000!
    assert!(
        bleed_tick > 2_000,
        "3-stack Bubble Hound Bleed must scale with target Max HP (not capped by low ATK), got {bleed_tick}"
    );
}

#[test]
fn heartbreaker_safeguard_reduces_damage_then_break_delays_and_vulnerabilizes_until_recovery() {
    heartbreaker_part1_safeguard_and_break();
    heartbreaker_part2_recovery();
}

fn heartbreaker_part1_safeguard_and_break() {
    // Heartbreaker (3012020): weak to Ice/Thunder/Imaginary, 20 toughness (60 raw).
    // Safeguard: -60% DMG taken while unbroken; on Break: +75% extra action delay (+25% base = +100% total)
    // and +50% Vulnerability until toughness recovers!
    let plan = PreparedBattle::official_encounter(
        &[herta("ally.herta", 250_000_000, 40_000, 1_500)],
        &[vec![enemy("enemy.hb", "3012020", 80)]],
        7,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && event.target_id.as_deref() == Some("enemy.hb")
    }));

    // Attack 1 (Ice Basic, 10 toughness: 20 -> 10): Safeguard (-60% DMG) is active!
    battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.hb".into()),
        })
        .unwrap();
    let dmg_under_safeguard = battle
        .events()
        .iter()
        .rev()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.target_id.as_deref() == Some("enemy.hb") => Some(amount),
            _ => None,
        })
        .expect("unbroken damage under Safeguard");
    assert_eq!(unit(&battle.snapshot(), "enemy.hb").toughness, 10);
    assert_eq!(unit(&battle.snapshot(), "enemy.hb").vulnerability_bp, 0);

    // Attack 2 (Ice Basic, 10 toughness: 10 -> 0): Breaks Heartbreaker!
    let gauge_before_break = unit(&battle.snapshot(), "enemy.hb").gauge_quanta;
    let snap = battle.snapshot();
    battle
        .apply(&Command {
            decision_index: snap.decision_index,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.hb".into()),
        })
        .unwrap();
    let after_break = battle.snapshot();
    assert_eq!(unit(&after_break, "enemy.hb").toughness, 0);
    assert_eq!(
        unit(&after_break, "enemy.hb").vulnerability_bp,
        5_000,
        "Broken Heartbreaker must have +50% Vulnerability (5_000 bp)"
    );
    // Gauge jumped by ~100% of GAUGE_FULL (25% standard break + 75% Safeguard break delay) minus AV elapsed.
    assert!(
        unit(&after_break, "enemy.hb").gauge_quanta > gauge_before_break + 5_000_000_000_000,
        "Breaking Heartbreaker must apply 25% + 75% = 100% total action delay"
    );

    // Attack 3 (Ice Basic while broken): no 60% DR, no 0.9x unbroken penalty, +50% Vulnerability -> ~4.167x unbroken damage!
    battle
        .apply(&Command {
            decision_index: after_break.decision_index,
            actor_id: "ally.herta".into(),
            action: Action::Basic,
            target_id: Some("enemy.hb".into()),
        })
        .unwrap();
    let dmg_while_broken = battle
        .events()
        .iter()
        .rev()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.target_id.as_deref() == Some("enemy.hb") => Some(amount),
            _ => None,
        })
        .expect("broken direct damage");
    // Exact ratio: broken / safeguard = (1.0 * 1.5) / (0.9 * 0.4) = 1.5 / 0.36 = 4.1667x.
    assert!(
        dmg_while_broken * 10 > dmg_under_safeguard * 40
            && dmg_while_broken * 10 < dmg_under_safeguard * 43,
        "Broken Basic ({dmg_while_broken}) must be ~4.17x Safeguard Basic ({dmg_under_safeguard})"
    );
}

fn heartbreaker_part2_recovery() {
    // Wait for Heartbreaker to recover from Weakness Break (use low-attack Herta so it survives to recover).
    let recover_plan = PreparedBattle::official_encounter(
        &[herta("ally.herta", 130_000_000, 40_000, 300)],
        &[vec![enemy("enemy.hb", "3012020", 80)]],
        7,
        3,
    )
    .unwrap();
    let mut recover = Battle::start(&recover_plan, LogMode::Detailed);
    // Break Heartbreaker (2 Ice Basics: 20 -> 10 -> 0).
    for _ in 0..2 {
        let snap = recover.snapshot();
        recover
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id: "ally.herta".into(),
                action: Action::Basic,
                target_id: Some("enemy.hb".into()),
            })
            .unwrap();
    }
    assert_eq!(unit(&recover.snapshot(), "enemy.hb").toughness, 0);
    assert_eq!(
        unit(&recover.snapshot(), "enemy.hb").vulnerability_bp,
        5_000
    );
    // Keep passing turns with Basic until Heartbreaker's turn arrives and toughness recovers!
    for _ in 0..8 {
        if unit(&recover.snapshot(), "enemy.hb").toughness > 0 {
            break;
        }
        let snap = recover.snapshot();
        recover
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id: "ally.herta".into(),
                action: Action::Basic,
                target_id: Some("enemy.hb".into()),
            })
            .unwrap();
    }
    let recovered = recover.snapshot();
    assert_eq!(unit(&recovered, "enemy.hb").toughness, 20);
    assert_eq!(
        unit(&recovered, "enemy.hb").vulnerability_bp,
        0,
        "Toughness recovery must clear Safeguard Broken Vulnerability"
    );
    assert!(
        recover.events().iter().any(|event| {
            event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.hb")
        }),
        "Recovered Heartbreaker must execute Skill03 Repulse"
    );
}

#[test]
fn cloud_knights_patroller_inflicts_vulnerability_and_increases_follow_up_damage() {
    // Cloud Knights Patroller (2002010, Lv80 SPD 144) vs slow Arlan (SPD 45):
    // Turn 1 (~69.4 AV): Wind 250% (+15_000 energy) + 100% Vulnerability (+25% DMG taken, 2t).
    // Turn 2 (~138.9 AV): Wind 250% (+15_000 energy) hits vulnerable Arlan for ~1.25x Turn 1 damage!
    let plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 45_000_000, 40_000, 1_500)],
        &[vec![enemy("enemy.knight", "2002010", 80)]],
        3,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();
    assert_eq!(
        unit(&snap, "ally.arlan").vulnerability_bp,
        2_500,
        "Cloud Knights Patroller must inflict 25% Vulnerability (2_500 bp)"
    );
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::Vulnerability)
            && event.source_id.as_deref() == Some("enemy.knight")
            && event.target_id.as_deref() == Some("ally.arlan")
    }));
    let hits: Vec<u32> = battle
        .events()
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.knight") => Some(amount),
            _ => None,
        })
        .collect();
    assert!(
        hits.len() >= 2,
        "Patroller must act at least twice before SPD 45 ally"
    );
    assert_eq!(
        unit(&snap, "ally.arlan").energy_milli,
        55_000 + 15_000 * u32::try_from(hits.len()).unwrap(),
        "Each Cloud Knights Patroller hit must grant 15_000 energy"
    );
    // Turn 2 hit should be 1.25x Turn 1 hit (within integer truncation of 1).
    let expected_second = hits[0] * 125 / 100;
    assert!(
        hits[1].abs_diff(expected_second) <= 1,
        "Second hit ({}) under 25% Vulnerability must be ~1.25x first hit ({}, expected {expected_second})",
        hits[1],
        hits[0]
    );
}
