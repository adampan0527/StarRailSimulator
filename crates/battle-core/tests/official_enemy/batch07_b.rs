//! Official enemy integration tests (batch07_b).

use super::batch07_a::*;
use star_rail_battle_core::{
    Action, Battle, Command, DamageKind, EventKind, LogMode, Outcome, PreparedBattle, StatusKind,
};

#[test]
fn mara_struck_soldier_wind_shear_rebirth_once_and_dispel_prevents_revival() {
    mara_struck_soldier_part1_attack();
    mara_struck_soldier_part2_rebirth();
    mara_struck_soldier_part3_dispel();
}

fn mara_struck_soldier_part1_attack() {
    // Part 1: 3-hit Wind attack (25%/25%/50% of 200%, SP 15_000) + 2-stack Wind Shear (50% ATK each, 3t).
    let attack_plan = PreparedBattle::official_encounter(
        &[arlan("ally.tank", 90_000_000, 60_000, 100)],
        &[vec![enemy("enemy.mara", "2022010", 80)]],
        3,
        3,
    )
    .unwrap();
    let attack_battle = Battle::start(&attack_plan, LogMode::Detailed);
    let direct_hits: Vec<u32> = attack_battle
        .events()
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.mara") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        direct_hits.len(),
        3,
        "Mara-Struck Soldier 梢杀 must deal 3 Wind hits"
    );
    assert_eq!(
        direct_hits[0], direct_hits[1],
        "Hits 1 and 2 must both be 25% of 200% ATK"
    );
    assert!(
        direct_hits[2] >= direct_hits[0] * 198 / 100
            && direct_hits[2] <= direct_hits[0] * 202 / 100,
        "Hit 3 must be 50% of 200% ATK (2x Hit 1): {direct_hits:?}"
    );
    let energy_gain = attack_battle
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Energy {
                before_milli,
                after_milli,
            } if event.source_id.as_deref() == Some("enemy.mara") => {
                Some(after_milli - before_milli)
            }
            _ => None,
        })
        .expect("energy from 梢杀");
    assert_eq!(
        energy_gain, 15_000,
        "3-hit 梢杀 must grant 15_000 total energy"
    );
    // On ally's turn start (already reached by Battle::start), Wind Shear 2 stacks (2 * 50% = 100% ATK) ticked!
    let dot_dmg = attack_battle
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.mara") => Some(amount),
            _ => None,
        })
        .expect("Wind Shear DoT must tick on ally turn start");
    // 2 stacks of 50% ATK = 100% ATK = ~2x Hit 1 (50% ATK)
    assert!(
        dot_dmg >= direct_hits[0] * 195 / 100 && dot_dmg <= direct_hits[0] * 205 / 100,
        "2-stack Wind Shear (2 x 50% ATK) must match ~2x Hit 1 (50% ATK): dot={dot_dmg}, hit1={}",
        direct_hits[0]
    );
}

fn mara_struck_soldier_part2_rebirth() {
    // Part 2: Natural Rebirth (复起) revives ONCE at 50% Max HP, full toughness, +50% SPD; second lethal hit kills!
    let revive_plan = PreparedBattle::official_encounter(
        &[
            hook("ally.nuke1", 250_000_000, 40_000, 90_000), // Fire-weakness killer
            pela("ally.pela", 240_000_000, 40_000, 1_000),
            arlan("ally.nuke2", 230_000_000, 40_000, 90_000),
        ],
        &[vec![enemy("enemy.mara", "2022010", 80)]],
        7,
        3,
    )
    .unwrap();
    let mut revive_battle = Battle::start(&revive_plan, LogMode::Detailed);
    let mara_before = unit(&revive_battle.snapshot(), "enemy.mara").clone();
    let base_speed = mara_before.speed_micros;
    let hook_e_before = unit(&revive_battle.snapshot(), "ally.nuke1").energy_milli;

    // 1st lethal hit triggers Rebirth!
    revive_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.nuke1".into(),
            action: Action::Basic,
            target_id: Some("enemy.mara".into()),
        })
        .unwrap();

    let after_revive = revive_battle.snapshot();
    let mara_revived = unit(&after_revive, "enemy.mara");
    assert_eq!(
        mara_revived.hp,
        mara_before.max_hp / 2,
        "Rebirth must restore exact 50% Max HP"
    );
    assert_eq!(
        mara_revived.toughness, mara_before.max_toughness,
        "Rebirth must reset toughness to full max toughness"
    );
    assert_eq!(
        mara_revived.speed_micros,
        base_speed + base_speed / 2,
        "Rebirth must grant +50% SPD Accelerate buff"
    );
    assert_eq!(
        unit(&after_revive, "ally.nuke1").energy_milli,
        hook_e_before + 20_000,
        "Triggering Rebirth must NOT grant kill energy"
    );
    assert!(
        !revive_battle
            .events()
            .iter()
            .any(|event| event.kind == EventKind::UnitDefeated),
        "Triggering Rebirth must NOT emit UnitDefeated"
    );

    // Pela Skill dispels the post-revive Accelerate (+50% SPD) buff!
    let di_pela = after_revive.decision_index;
    revive_battle
        .apply(&Command {
            decision_index: di_pela,
            actor_id: "ally.pela".into(),
            action: Action::Skill,
            target_id: Some("enemy.mara".into()),
        })
        .unwrap();
    assert_eq!(
        unit(&revive_battle.snapshot(), "enemy.mara").speed_micros,
        base_speed,
        "Pela Skill must dispel post-revive Accelerate (+50% SPD)"
    );

    // 2nd lethal hit kills Mara-Struck Soldier permanently (once per battle)!
    let di_nuke2 = revive_battle.snapshot().decision_index;
    revive_battle
        .apply(&Command {
            decision_index: di_nuke2,
            actor_id: "ally.nuke2".into(),
            action: Action::Basic,
            target_id: Some("enemy.mara".into()),
        })
        .unwrap();
    assert_eq!(revive_battle.outcome(), Outcome::Victory);
    assert_eq!(unit(&revive_battle.snapshot(), "enemy.mara").hp, 0);
}

fn mara_struck_soldier_part3_dispel() {
    // Part 3: Dispelled Rebirth (Pela Skill BEFORE lethal hit) prevents revival completely!
    let dispel_plan = PreparedBattle::official_encounter(
        &[
            pela("ally.pela", 260_000_000, 40_000, 500),
            arlan("ally.nuke", 250_000_000, 40_000, 90_000),
        ],
        &[vec![enemy("enemy.mara", "2022010", 80)]],
        9,
        3,
    )
    .unwrap();
    let mut dispel_battle = Battle::start(&dispel_plan, LogMode::Detailed);
    dispel_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.pela".into(),
            action: Action::Skill,
            target_id: Some("enemy.mara".into()),
        })
        .unwrap();
    assert!(
        dispel_battle.events().iter().any(|event| {
            event.kind == EventKind::StatusCleared
                && event.source_id.as_deref() == Some("ally.pela")
                && event.target_id.as_deref() == Some("enemy.mara")
        }),
        "Pela Skill must dispel Rebirth buff on Mara-Struck Soldier"
    );
    let nuke_e_before = unit(&dispel_battle.snapshot(), "ally.nuke").energy_milli;
    let di_nuke = dispel_battle.snapshot().decision_index;
    dispel_battle
        .apply(&Command {
            decision_index: di_nuke,
            actor_id: "ally.nuke".into(),
            action: Action::Basic,
            target_id: Some("enemy.mara".into()),
        })
        .unwrap();
    assert_eq!(
        dispel_battle.outcome(),
        Outcome::Victory,
        "Dispelled Mara-Struck Soldier must die on the FIRST lethal hit without reviving"
    );
    assert_eq!(unit(&dispel_battle.snapshot(), "enemy.mara").hp, 0);
    assert_eq!(
        unit(&dispel_battle.snapshot(), "ally.nuke").energy_milli,
        nuke_e_before + 20_000 + 10_000,
        "First lethal hit after dispel must grant normal kill energy"
    );
}

#[test]
fn internal_alchemist_marks_up_to_two_detonates_on_death_and_cleanse_avoids_blast() {
    internal_alchemist_part1_marks_and_death();
    internal_alchemist_part2_turn3_fallback();
    internal_alchemist_part3_cleanse();
}

fn internal_alchemist_part1_marks_and_death() {
    // Part 1: Alchemist (2022020) marks 2 distinct allies over Turn 1 & Turn 2, then uses Skill02 (役雷) on Turn 3.
    // Killing it detonates 丹毁 (Thunder 450% ATK, SP 15) ONLY on the 2 marked allies!
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a1", 40_000_000, 60_000, 90_000),
            herta("ally.a2", 39_000_000, 60_000, 100),
            hook("ally.a3", 38_000_000, 60_000, 100),
        ],
        &[vec![enemy("enemy.alch", "2022020", 80)]],
        11,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Let Alchemist act 3 times (slow allies at 38-40 SPD vs 100 SPD Alchemist; Wait: Battle::start stops at a1's first turn after 2 Alchemist turns).
    // Let's take 1 turn with a1 attacking a dummy? Better: keep a1 low damage until after Turn 3, or check marks after 2 turns!
    let marked_ids: Vec<String> = battle
        .events()
        .iter()
        .filter_map(|event| {
            (event.kind == EventKind::StatusApplied(StatusKind::TargetLock)
                && event.source_id.as_deref() == Some("enemy.alch"))
            .then(|| event.target_id.clone())
            .flatten()
        })
        .collect();
    assert_eq!(
        marked_ids.len(),
        2,
        "Internal Alchemist must mark exactly 2 party targets over its first 2 turns: {marked_ids:?}"
    );
    assert_ne!(
        marked_ids[0], marked_ids[1],
        "Internal Alchemist must pick distinct unmarked party targets"
    );
    let unmarked = ["ally.a1", "ally.a2", "ally.a3"]
        .into_iter()
        .find(|id| !marked_ids.iter().any(|m| m == id))
        .expect("one unmarked ally");

    let before_snap = battle.snapshot();
    let hp_before: Vec<(&str, u32, u32)> = ["ally.a1", "ally.a2", "ally.a3"]
        .into_iter()
        .map(|id| {
            let u = unit(&before_snap, id);
            (id, u.hp, u.energy_milli)
        })
        .collect();

    // Kill Alchemist -> triggers Deathrattle 丹毁 on marked targets only!
    let di = battle.snapshot().decision_index;
    battle
        .apply(&Command {
            decision_index: di,
            actor_id: "ally.a1".into(),
            action: Action::Basic,
            target_id: Some("enemy.alch".into()),
        })
        .unwrap();
    assert_eq!(battle.outcome(), Outcome::Victory);
    let after = battle.snapshot();
    for (id, before_hp, before_e) in hp_before {
        let u = unit(&after, id);
        if id == unmarked {
            assert_eq!(
                u.hp, before_hp,
                "Unmarked ally {id} must NOT take 丹毁 deathrattle damage"
            );
        } else {
            assert!(
                u.hp < before_hp,
                "Marked ally {id} must take 丹毁 Thunder 450% deathrattle damage"
            );
            let expected_extra = if id == "ally.a1" {
                20_000 + 10_000 + 15_000
            } else {
                15_000
            };
            assert_eq!(
                u.energy_milli,
                before_e + expected_extra,
                "Marked ally {id} must gain 15_000 energy from 丹毁"
            );
        }
    }
}

fn internal_alchemist_part2_turn3_fallback() {
    // Part 2: Turn 3 fallback to Skill02 (役雷, Thunder 250%, SP 10) when AttackCount == 2.
    let turn3_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a1", 25_000_000, 60_000, 100),
            herta("ally.a2", 24_000_000, 60_000, 100),
            hook("ally.a3", 23_000_000, 60_000, 100),
        ],
        &[vec![enemy("enemy.alch", "2022020", 80)]],
        11,
        3,
    )
    .unwrap();
    let turn3_battle = Battle::start(&turn3_plan, LogMode::Detailed);
    let mark_count = turn3_battle
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::StatusApplied(StatusKind::TargetLock))
        .count();
    assert_eq!(
        mark_count, 2,
        "Alchemist must stop casting 种丹 after AttackCount reaches 2"
    );
    assert!(
        turn3_battle.events().iter().any(|event| {
            event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.alch")
        }),
        "Alchemist must switch to Skill02 (役雷) once AttackCount reaches 2"
    );
}

fn internal_alchemist_part3_cleanse() {
    // Part 3: Cleansing the mark (Natasha Skill with cleanse trace) prevents 丹毁 damage on death!
    let cleanse_plan = PreparedBattle::official_encounter(
        &[
            natasha("ally.nat", 70_000_000, 50_000, true),
            arlan("ally.nuke", 65_000_000, 50_000, 90_000),
        ],
        &[vec![enemy("enemy.alch", "2022020", 80)]],
        1,
        3,
    )
    .unwrap();
    let mut cleanse_battle = Battle::start(&cleanse_plan, LogMode::Detailed);
    // Alchemist (100 SPD) acted once before Natasha (70 SPD) and marked 1 ally.
    let marked_ally = cleanse_battle
        .events()
        .iter()
        .find_map(|event| {
            (event.kind == EventKind::StatusApplied(StatusKind::TargetLock)
                && event.source_id.as_deref() == Some("enemy.alch"))
            .then(|| event.target_id.clone())
            .flatten()
        })
        .expect("Alchemist must mark an ally on Turn 1");
    let di_nat = cleanse_battle.snapshot().decision_index;
    cleanse_battle
        .apply(&Command {
            decision_index: di_nat,
            actor_id: "ally.nat".into(),
            action: Action::Skill,
            target_id: Some(marked_ally.clone()),
        })
        .unwrap();
    let nat_hp_before = unit(&cleanse_battle.snapshot(), "ally.nat").hp;
    let nuke_hp_before = unit(&cleanse_battle.snapshot(), "ally.nuke").hp;
    let di_nuke = cleanse_battle.snapshot().decision_index;
    cleanse_battle
        .apply(&Command {
            decision_index: di_nuke,
            actor_id: "ally.nuke".into(),
            action: Action::Basic,
            target_id: Some("enemy.alch".into()),
        })
        .unwrap();
    assert_eq!(cleanse_battle.outcome(), Outcome::Victory);
    assert_eq!(
        unit(&cleanse_battle.snapshot(), "ally.nat").hp,
        nat_hp_before,
        "Cleansed party must take 0 丹毁 deathrattle damage (Natasha)"
    );
    assert_eq!(
        unit(&cleanse_battle.snapshot(), "ally.nuke").hp,
        nuke_hp_before,
        "Cleansed party must take 0 丹毁 deathrattle damage (Arlan)"
    );
}

#[test]
fn mara_struck_warden_wrath_uses_two_hit_slash_and_dispel_downgrades_to_single_hit() {
    // Part 1: Starts with 嗔恚 -> uses Skill02 锯恶•斩 (2 Wind hits: 200% + 240% ATK, total SP 20_000).
    let wrath_plan = PreparedBattle::official_encounter(
        &[arlan("ally.tank", 80_000_000, 60_000, 100)],
        &[vec![enemy("enemy.warden", "2022110", 80)]],
        2,
        3,
    )
    .unwrap();
    let wrath_battle = Battle::start(&wrath_plan, LogMode::Detailed);
    let wrath_hits: Vec<u32> = wrath_battle
        .events()
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.warden") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        wrath_hits.len(),
        2,
        "Mara-Struck Warden with 嗔恚 must use 2-hit 锯恶•斩"
    );
    // Hit 1 = 200% ATK, Hit 2 = 240% ATK -> ratio 1.20
    assert!(
        wrath_hits[1] >= wrath_hits[0] * 119 / 100 && wrath_hits[1] <= wrath_hits[0] * 121 / 100,
        "锯恶•斩 Hit 2 (240%) must be 1.2x Hit 1 (200%): {wrath_hits:?}"
    );
    let wrath_energy = wrath_battle
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Energy {
                before_milli,
                after_milli,
            } if event.source_id.as_deref() == Some("enemy.warden") => {
                Some(after_milli - before_milli)
            }
            _ => None,
        })
        .expect("energy from 锯恶•斩");
    assert_eq!(
        wrath_energy, 20_000,
        "2-hit 锯恶•斩 must grant 20_000 total energy"
    );

    // Part 2: Pela Skill dispels 嗔恚 -> Warden downgrades to Skill01 锯恶•斫 (1 Wind hit 200% ATK, SP 10_000).
    let dispel_plan = PreparedBattle::official_encounter(
        &[pela("ally.pela", 160_000_000, 60_000, 300)],
        &[vec![enemy("enemy.warden", "2022110", 80)]],
        2,
        3,
    )
    .unwrap();
    let mut dispel_battle = Battle::start(&dispel_plan, LogMode::Detailed);
    dispel_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.pela".into(),
            action: Action::Skill,
            target_id: Some("enemy.warden".into()),
        })
        .unwrap();
    assert!(
        dispel_battle.events().iter().any(|event| {
            event.kind == EventKind::StatusCleared
                && event.source_id.as_deref() == Some("ally.pela")
                && event.target_id.as_deref() == Some("enemy.warden")
        }),
        "Pela Skill must dispel 嗔恚 from Mara-Struck Warden"
    );
    // Warden acts right after Pela's single Skill (Pela at 85_000 < 110_000 cap).
    assert!(
        dispel_battle.events().iter().any(|event| {
            event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.warden")
        }),
        "Warden must act immediately after Pela's turn"
    );
    let dispelled_hits: Vec<u32> = dispel_battle
        .events()
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.warden") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        dispelled_hits.len(),
        1,
        "Dispelled Mara-Struck Warden must use 1-hit 锯恶•斫"
    );
    assert_eq!(
        dispelled_hits[0], wrath_hits[0],
        "锯恶•斫 (200% ATK) must match Hit 1 of 锯恶•斩 (200% ATK)"
    );
    let dispelled_energy = dispel_battle
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Energy {
                before_milli,
                after_milli,
            } if event.source_id.as_deref() == Some("enemy.warden") => {
                Some(after_milli - before_milli)
            }
            _ => None,
        })
        .expect("energy from 锯恶•斫");
    assert_eq!(
        dispelled_energy, 10_000,
        "1-hit 锯恶•斫 must grant 10_000 energy"
    );
}
