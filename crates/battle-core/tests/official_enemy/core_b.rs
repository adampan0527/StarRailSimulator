//! Official enemy integration tests (core_b).

use super::core_a::*;
use star_rail_battle_core::{
    Action, Battle, Command, DamageKind, EventKind, LogMode, PreparedBattle, StatusKind,
    official_enemy_stats,
};

#[test]
fn searing_prowler_overheats_doubles_speed_detonates_burn_and_break_clears_overheat() {
    // Searing Prowler (1023010, Lv80 base SPD 132) acts 4 times before ultra-slow Arlan (SPD 30):
    // Turn 1: Skill06 (Burn), Turn 2: Skill07 (Blast + Melt), Turn 3: Skill01 (Overheat +100 SPD -> 232 SPD),
    // Turn 4: Skill02 (AoE + Additional Burn detonation!).
    let plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 30_000_000, 80_000, 100)],
        &[vec![enemy("enemy.prowler", "1023010", 80)]],
        7,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let snap = battle.snapshot();
    let base_speed = official_enemy_stats("1023010", 80).unwrap().speed_micros;
    assert_eq!(
        unit(&snap, "enemy.prowler").speed_micros,
        base_speed + 100_000_000,
        "Overheat must add +100 SPD to Searing Prowler"
    );
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && event.target_id.as_deref() == Some("enemy.prowler")
    }));
    assert!(battle.events().iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Damage {
                kind: DamageKind::Additional,
                amount,
                ..
            } if amount > 0
        ) && event.source_id.as_deref() == Some("enemy.prowler")
    }));

    // Verify Weakness Break clears Overheat (+100 SPD) back to base speed.
    // Searing Prowler has 100 toughness (300 raw), weak to Ice & Thunder.
    // Use 4 fast Thunder/Ice allies right after Turn 3 Overheat (250 AV) so they break all 100 toughness in one burst!
    let break_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a1", 38_000_000, 80_000, 100),
            serval("ally.s1", 38_000_000, 80_000),
            herta("ally.h1", 38_000_000, 80_000, 75),
            march_7th("ally.m1", 38_000_000, 80_000),
        ],
        &[vec![enemy("enemy.prowler", "1023010", 80)]],
        7,
        3,
    )
    .unwrap();
    let mut break_battle = Battle::start(&break_plan, LogMode::Detailed);
    assert_eq!(
        unit(&break_battle.snapshot(), "enemy.prowler").speed_micros,
        base_speed + 100_000_000
    );
    for _ in 0..8 {
        if unit(&break_battle.snapshot(), "enemy.prowler").toughness == 0 {
            break;
        }
        let cmd = break_battle
            .legal_actions()
            .into_iter()
            .find(|cmd| cmd.action == Action::Ultimate)
            .or_else(|| {
                break_battle
                    .legal_actions()
                    .into_iter()
                    .find(|cmd| cmd.action == Action::Skill)
            })
            .unwrap_or_else(|| break_battle.legal_actions()[0].clone());
        break_battle.apply(&cmd).unwrap();
    }
    assert_eq!(unit(&break_battle.snapshot(), "enemy.prowler").toughness, 0);
    assert_eq!(
        unit(&break_battle.snapshot(), "enemy.prowler").speed_micros,
        base_speed,
        "breaking Searing Prowler must strip Overheat +100 SPD"
    );
}

#[test]
fn stormbringer_locks_wind_sheared_allies_and_fires_charged_aoe() {
    // Stormbringer (8003050, Lv80 SPD 158.4) vs two slow allies (SPD 50):
    // Turn 1 (~63.1 AV): Skill03 (Blast + Wind Shear) -> Skill04 (locks all Wind Sheared allies, disables OneMore).
    // Turn 2 (~126.3 AV): Skill05 (hits locked allies for 450% Wind + grants passive ATK buff), restores OneMore.
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.left", 50_000_000, 80_000, 100),
            herta("ally.right", 50_000_000, 80_000, 100),
        ],
        &[vec![enemy("enemy.storm", "8003050", 80)]],
        19,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::TargetLock)
            && event.source_id.as_deref() == Some("enemy.storm")
    }));
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::TargetLock)
            && event.source_id.as_deref() == Some("enemy.storm")
    }));
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && event.target_id.as_deref() == Some("enemy.storm")
    }));
    assert!(unit(&battle.snapshot(), "ally.left").hp < 80_000);
    assert!(unit(&battle.snapshot(), "ally.right").hp < 80_000);
}

#[test]
fn aurumaton_spectral_envoy_locks_strong_reverberation_and_consumes_it_with_skyfall() {
    // Aurumaton Spectral Envoy (2013020, Lv80 SPD 158.4) vs slow Arlan (SPD 35):
    // Turn 1: Skill01 + Skill02 (70% Reverberation).
    // Turn 2: Skill02 upgrades Reverberation -> StrongReverberation (70% delay) -> arms Skyfall lock!
    // Next action: Skill04 Skyfall deals heavy 600% Physical (+20 energy) and consumes StrongReverberation.
    let mut observed_skyfall = false;
    for seed in 1..=20 {
        let plan = PreparedBattle::official_encounter(
            &[arlan("ally.arlan", 35_000_000, 80_000, 100)],
            &[vec![enemy("enemy.envoy", "2013020", 80)]],
            seed,
            3,
        )
        .unwrap();
        let battle = Battle::start(&plan, LogMode::Detailed);
        let applied_strong = battle.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::StrongReverberation)
                && event.target_id.as_deref() == Some("ally.arlan")
        });
        let locked = battle.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::TargetLock)
                && event.source_id.as_deref() == Some("enemy.envoy")
                && event.target_id.as_deref() == Some("ally.arlan")
        });
        let unlocked = battle.events().iter().any(|event| {
            event.kind == EventKind::StatusExpired(StatusKind::TargetLock)
                && event.source_id.as_deref() == Some("enemy.envoy")
                && event.target_id.as_deref() == Some("ally.arlan")
        });
        if applied_strong && locked && unlocked {
            observed_skyfall = true;
            break;
        }
    }
    assert!(
        observed_skyfall,
        "Aurumaton Spectral Envoy must lock on StrongReverberation and execute Skyfall"
    );
}

#[test]
fn malefic_ape_transfers_lock_to_last_ally_using_skill_and_buffs_then_slams() {
    // Malefic Ape (2023020, Lv80 SPD 190.08 -> Turn 1 at ~52.6 AV, Turn 2 at ~105.2 AV).
    // Two allies at SPD 120 (~83.3 AV) act right between Ape Turn 1 and Turn 2!
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.arlan", 120_000_000, 80_000, 100),
            herta("ally.herta", 120_000_000, 80_000, 100),
        ],
        &[vec![enemy("enemy.ape", "2023020", 80)]],
        9,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    // Turn 1: Ape used Skill04 (Fiery Roar) -> locked one ally and ended turn with 0 attacks!
    assert_eq!(
        battle
            .events()
            .iter()
            .filter(|event| event.kind == EventKind::EnemyAttack)
            .count(),
        0,
        "Malefic Ape Turn 1 must end after Skill04 lock without attacking"
    );
    let initial_locked = battle
        .events()
        .iter()
        .find_map(|event| {
            (event.kind == EventKind::StatusApplied(StatusKind::TargetLock))
                .then(|| event.target_id.clone())
                .flatten()
        })
        .expect("Malefic Ape Turn 1 must lock an ally");

    // Have the non-locked ally cast Skill so Gusto transfers TargetLock to them, and the other use Basic!
    let other_ally = if initial_locked == "ally.arlan" {
        "ally.herta"
    } else {
        "ally.arlan"
    };
    for _ in 0..2 {
        let snap = battle.snapshot();
        let actor_id = battle.legal_actions()[0].actor_id.clone();
        let action = if actor_id == other_ally {
            Action::Skill
        } else {
            Action::Basic
        };
        let target_id = if action == Action::Skill && actor_id == "ally.herta" {
            None
        } else {
            Some("enemy.ape".into())
        };
        battle
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id,
                action,
                target_id,
            })
            .unwrap();
    }

    // Ape Turn 2 (~105.2 AV): Skill03 (+20% DMG buff) + Skill01 Slam on `other_ally`!
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            && event.target_id.as_deref() == Some("enemy.ape")
    }));
    let slam_target = battle
        .events()
        .iter()
        .find_map(|event| {
            (event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.ape"))
            .then(|| event.target_id.clone())
            .flatten()
        })
        .expect("Malefic Ape Turn 2 must slam the monitored ally");
    assert_eq!(
        slam_target, other_ally,
        "Malefic Ape must redirect slam to the ally who cast Skill"
    );
    assert!(unit(&battle.snapshot(), other_ally).hp < 80_000);
}

fn decaying_shadow_verify_layer_strip() {
    // Two 100%-RES Ice allies at SPD 60 (~166.7 AV) act right between Turn 3 Charge (~145.4 AV) and Turn 4 Liberation (~193.8 AV).
    let mut strip_herta = herta("ally.herta", 60_000_000, 80_000, 100);
    strip_herta.stats.effect_resistance_bp = 10_000;
    let mut strip_march = march_7th("ally.march", 60_000_000, 80_000);
    strip_march.stats.effect_resistance_bp = 10_000;
    let strip_plan = PreparedBattle::official_encounter(
        &[strip_herta, strip_march],
        &[vec![enemy("enemy.decay", "8003040", 80)]],
        3,
        3,
    )
    .unwrap();
    let mut strip_battle = Battle::start(&strip_plan, LogMode::Detailed);
    // At ~166.7 AV Decaying Shadow has done Turn 1 (1 hit) + Turn 2 (2 hits) + Turn 3 (charge 9 layers).
    let hits_before_liberation = strip_battle
        .events()
        .iter()
        .filter(|event| {
            matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    ..
                }
            ) && event.source_id.as_deref() == Some("enemy.decay")
        })
        .count();
    assert_eq!(hits_before_liberation, 3);
    // Both Ice allies Basic-attack (Ice does NOT break Fire/Thunder/Wind weakness), stripping 2 layers -> 7 left!
    for idx in 0..2 {
        let actor_id = strip_battle.legal_actions()[0].actor_id.clone();
        strip_battle
            .apply(&Command {
                decision_index: idx,
                actor_id,
                action: Action::Basic,
                target_id: Some("enemy.decay".into()),
            })
            .unwrap();
    }
    // Count the exact Liberation direct hits emitted immediately after StatusExpired(EnemyEnhanced)
    // and before the next TurnStart (Decaying Shadow Turn 4 at ~193.8 AV).
    let liberation_start = strip_battle
        .events()
        .iter()
        .position(|event| {
            event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                && event.target_id.as_deref() == Some("enemy.decay")
        })
        .expect("Decaying Shadow must expire EnemyEnhanced when firing Liberation");
    let liberation_hits = strip_battle.events()[liberation_start + 1..]
        .iter()
        .take_while(|event| !matches!(event.kind, EventKind::TurnStarted))
        .filter(|event| {
            matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    ..
                }
            ) && event.source_id.as_deref() == Some("enemy.decay")
        })
        .count();
    assert_eq!(
        liberation_hits, 7,
        "2 ally attacks during 9-layer charge must reduce Liberation to exactly 7 hits"
    );
}

#[test]
fn decaying_shadow_charges_nine_layers_loses_layers_on_hit_fires_remaining_and_breaks_cleanly() {
    // Decaying Shadow (8003040, Lv80 SPD 206.4 -> Turn 1 ~48.4 AV, Turn 2 ~96.9 AV, Turn 3 ~145.4 AV charge, Turn 4 ~193.8 AV Liberation).
    // 1. Uninterrupted charge: slow Arlan (SPD 35, ~285.7 AV) lets Decaying Shadow take Turns 1-4 untouched.
    // Turn 1: Skill02 (1 hit), Turn 2: Skill03 (2 hits), Turn 3: Skill05 (charge 9 layers), Turn 4: Skill04 (9 hits) -> 12 direct hits!
    let mut saw_imprisoned = false;
    let mut full_hits = 0;
    for seed in 1..=20 {
        let plan = PreparedBattle::official_encounter(
            &[arlan("ally.arlan", 35_000_000, 80_000, 100)],
            &[vec![enemy("enemy.decay", "8003040", 80)]],
            seed,
            3,
        )
        .unwrap();
        let battle = Battle::start(&plan, LogMode::Detailed);
        let hits = battle
            .events()
            .iter()
            .filter(|event| {
                matches!(
                    event.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                ) && event.source_id.as_deref() == Some("enemy.decay")
            })
            .count();
        if seed == 1 {
            full_hits = hits;
            assert!(battle.events().iter().any(|event| {
                event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                    && event.target_id.as_deref() == Some("enemy.decay")
            }));
            assert!(battle.events().iter().any(|event| {
                event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                    && event.target_id.as_deref() == Some("enemy.decay")
            }));
        }
        if battle.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::Imprisoned)
                && event.target_id.as_deref() == Some("ally.arlan")
        }) {
            saw_imprisoned = true;
            break;
        }
    }
    assert!(
        full_hits >= 12,
        "uninterrupted Decaying Shadow Turns 1-4 must deal 1 + 2 + 9 = 12 hits (got {full_hits})"
    );
    assert!(
        saw_imprisoned,
        "Decaying Shadow Veil must be able to inflict Imprisoned on hit"
    );

    // 2. Attacking Decaying Shadow during charge strips Gauge Recollection layers 1-for-1.
    decaying_shadow_verify_layer_strip();

    // 3. Weakness Break during charge cancels Liberation and expires EnemyEnhanced immediately.
    // 3 Fire/Thunder allies at SPD 60 break 100 toughness between Turn 3 (~145.4 AV) and Turn 4 (~193.8 AV).
    let break_plan = PreparedBattle::official_encounter(
        &[
            hook("ally.hook", 60_000_000, 80_000),
            arlan("ally.arlan", 60_000_000, 80_000, 100),
            serval("ally.serval", 60_000_000, 80_000),
        ],
        &[vec![enemy("enemy.decay", "8003040", 80)]],
        3,
        5,
    )
    .unwrap();
    let mut break_battle = Battle::start(&break_plan, LogMode::Detailed);
    for _ in 0..8 {
        if unit(&break_battle.snapshot(), "enemy.decay").toughness == 0 {
            break;
        }
        let cmd = break_battle
            .legal_actions()
            .into_iter()
            .find(|cmd| cmd.action == Action::Ultimate)
            .or_else(|| {
                break_battle
                    .legal_actions()
                    .into_iter()
                    .find(|cmd| cmd.action == Action::Skill)
            })
            .unwrap_or_else(|| break_battle.legal_actions()[0].clone());
        break_battle.apply(&cmd).unwrap();
    }
    assert_eq!(unit(&break_battle.snapshot(), "enemy.decay").toughness, 0);
    assert!(break_battle.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            && event.target_id.as_deref() == Some("enemy.decay")
    }));
}

fn guardian_shadow_verify_tranquility_edict() {
    let mut tested_tranquility = false;
    for seed in 1..=20 {
        let plan = PreparedBattle::official_encounter(
            &[
                arlan("ally.arlan", 120_000_000, 80_000, 100),
                herta("ally.herta", 110_000_000, 80_000, 100),
            ],
            &[vec![
                enemy("enemy.guardian", "8003030", 80),
                enemy("enemy.flame", "8001010", 80),
            ]],
            seed,
            2,
        )
        .unwrap();
        let mut hit_guardian = Battle::start(&plan, LogMode::Detailed);
        let mut hit_flame = hit_guardian.clone();
        let before = hit_guardian
            .events()
            .iter()
            .filter(|event| {
                event.kind == EventKind::EnemyAttack
                    && event.source_id.as_deref() == Some("enemy.guardian")
            })
            .count();
        // Arlan uses Basic (does not violate BanSkill; only violates BanAttackCaster if Tranquility Edict was chosen!)
        hit_guardian
            .apply(&Command {
                decision_index: 0,
                actor_id: "ally.arlan".into(),
                action: Action::Basic,
                target_id: Some("enemy.guardian".into()),
            })
            .unwrap();
        let after_guardian = hit_guardian
            .events()
            .iter()
            .filter(|event| {
                event.kind == EventKind::EnemyAttack
                    && event.source_id.as_deref() == Some("enemy.guardian")
            })
            .count();
        if after_guardian == before + 1 {
            // Confirm attacking Flamespawn instead does NOT trigger Guardian's counter!
            hit_flame
                .apply(&Command {
                    decision_index: 0,
                    actor_id: "ally.arlan".into(),
                    action: Action::Basic,
                    target_id: Some("enemy.flame".into()),
                })
                .unwrap();
            let after_flame = hit_flame
                .events()
                .iter()
                .filter(|event| {
                    event.kind == EventKind::EnemyAttack
                        && event.source_id.as_deref() == Some("enemy.guardian")
                })
                .count();
            assert_eq!(
                after_flame, before,
                "attacking teammate under Tranquility Edict must not trigger Guardian counter"
            );
            tested_tranquility = true;
            break;
        }
    }
    assert!(
        tested_tranquility,
        "Guardian Shadow with teammate must select Tranquility Edict and counter only attacks on herself"
    );
}

#[test]
fn guardian_shadow_enforces_edicts_with_immediate_punishment_and_clears_on_break() {
    // 1. Solo Guardian Shadow (8003030, Lv80 SPD 158.4, 2 actions/turn) with SP=2 forces Skill05 (缄默禁令 = BanSkill)
    // on Turn 1 Action 2 (~63.1 AV).
    // Violating BanSkill (casting Skill) must trigger immediate Punishment counter (350% Thunder, +10 energy)!
    let violate_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 100_000_000, 80_000, 100)],
        &[vec![enemy("enemy.guardian", "8003030", 80)]],
        7,
        2,
    )
    .unwrap();
    let mut violate = Battle::start(&violate_plan, LogMode::Detailed);
    assert!(violate.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::Edict)
            && event.target_id.as_deref() == Some("ally.arlan")
    }));
    let attacks_before = violate
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::EnemyAttack)
        .count();
    assert_eq!(attacks_before, 1); // Turn 1 Action 1 Skill01
    let hp_before = unit(&violate.snapshot(), "ally.arlan").hp;
    // Arlan casts Skill (0 SP cost) -> violates BanSkill -> immediate Punishment counter!
    violate
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Skill,
            target_id: Some("enemy.guardian".into()),
        })
        .unwrap();
    let attacks_after_violate = violate
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::EnemyAttack)
        .count();
    assert!(
        attacks_after_violate > attacks_before,
        "violating Silence Edict (BanSkill) must trigger immediate Punishment counter"
    );
    assert!(unit(&violate.snapshot(), "ally.arlan").hp < hp_before);
    assert!(violate.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::Edict)
            && event.target_id.as_deref() == Some("ally.arlan")
    }));

    // 2. Obeying BanSkill (using Basic instead of Skill) must NOT trigger an immediate counter!
    let obey_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.arlan", 120_000_000, 80_000, 100),
            herta("ally.herta", 110_000_000, 80_000, 100),
        ],
        &[vec![enemy("enemy.guardian", "8003030", 80)]],
        7,
        2,
    )
    .unwrap();
    let mut obey = Battle::start(&obey_plan, LogMode::Detailed);
    // Arlan (~83.3 AV) acts before Herta (~90.9 AV) and before Guardian Turn 2 (~126.3 AV).
    let obey_attacks_before = obey
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::EnemyAttack)
        .count();
    obey.apply(&Command {
        decision_index: 0,
        actor_id: "ally.arlan".into(),
        action: Action::Basic,
        target_id: Some("enemy.guardian".into()),
    })
    .unwrap();
    let obey_attacks_after = obey
        .events()
        .iter()
        .filter(|event| event.kind == EventKind::EnemyAttack)
        .count();
    assert_eq!(
        obey_attacks_after, obey_attacks_before,
        "obeying Silence Edict with Basic must not trigger Punishment counter"
    );

    // 3. Tranquility Edict (宁静禁令 = BanAttackCaster) with a teammate enemy:
    // attacking Guardian Shadow triggers immediate counter, while attacking teammate does not.
    guardian_shadow_verify_tranquility_edict();
}

#[test]
fn the_ascended_applies_wind_shear_and_prana_siphon_reduces_max_hp_until_cleansed() {
    // The Ascended (2023030, Lv80 SPD 144.0, 2 actions/turn):
    // Turn 1 (~69.4 AV): Skill03 + Skill02 (Wind Shear)
    // Turn 2 (~138.9 AV): Skill01 (5-hit Wind Bounce) + Skill04 (Charge)
    // Turn 3 (~208.3 AV): Skill05 (AoE Prana Siphon -30% Max HP cap!) + Skill03.
    // Pair March (SPD 45 -> ~222.2 AV) with Arlan (SPD 44 -> ~227.3 AV) so we inspect immediately after March cleanses!
    let mut cleanser = march_7th("ally.march", 45_000_000, 50_000);
    cleanser.enabled_trace_ids.push("trace.1001101".into()); // Purify: Skill cleanses 1 debuff
    let plan = PreparedBattle::official_encounter(
        &[cleanser, arlan("ally.arlan", 44_000_000, 50_000, 100)],
        &[vec![enemy("enemy.ascended", "2023030", 80)]],
        5,
        3,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::PranaSiphon)
            && event.target_id.as_deref() == Some("ally.march")
    }));
    assert!(battle.events().iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                hp_loss,
                ..
            } if hp_loss > 0
        ) && event.target_id.as_deref() == Some("ally.march")
    }));
    // Max HP reduced by exact 30%: 50_000 -> 35_000!
    let snap_siphoned = battle.snapshot();
    assert_eq!(
        unit(&snap_siphoned, "ally.march").max_hp,
        35_000,
        "Prana Siphon must reduce ally effective Max HP by 30%"
    );
    assert!(unit(&snap_siphoned, "ally.march").hp <= 35_000);

    // March 7th Skill (with Purify trace) cleanses Prana Siphon and immediately restores Max HP cap to 50_000!
    battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.march".into(),
            action: Action::Skill,
            target_id: Some("ally.march".into()),
        })
        .unwrap();
    assert!(battle.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::PranaSiphon)
            && event.target_id.as_deref() == Some("ally.march")
    }));
    assert_eq!(
        unit(&battle.snapshot(), "ally.march").max_hp,
        50_000,
        "cleansing Prana Siphon must restore ally Max HP cap to full"
    );
}

fn howling_casket_verify_break_exits_moon_rage(base_speed: u64, expected_rage_speed: u64) {
    // 4 distinct allies with Thunder (weakness!) at SPD 55 (~181.8 AV) act right after Howling Casket enters Moon Rage (~138.9 AV).
    let break_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.arlan", 55_000_000, 80_000, 100),
            serval("ally.serval", 55_000_000, 80_000),
            hook("ally.hook", 55_000_000, 80_000),
            herta("ally.herta", 55_000_000, 80_000, 75),
        ],
        &[vec![enemy("enemy.casket", "2033010", 80)]],
        7,
        5,
    )
    .unwrap();
    let mut break_battle = Battle::start(&break_plan, LogMode::Detailed);
    assert_eq!(
        unit(&break_battle.snapshot(), "enemy.casket").speed_micros,
        expected_rage_speed
    );
    // Keep attacking until Thunder allies break all 120 toughness while in Moon Rage.
    for _ in 0..16 {
        if unit(&break_battle.snapshot(), "enemy.casket").toughness == 0 {
            break;
        }
        let cmd = break_battle
            .legal_actions()
            .into_iter()
            .find(|cmd| cmd.action == Action::Ultimate)
            .or_else(|| {
                break_battle
                    .legal_actions()
                    .into_iter()
                    .find(|cmd| cmd.action == Action::Skill)
            })
            .unwrap_or_else(|| break_battle.legal_actions()[0].clone());
        break_battle.apply(&cmd).unwrap();
    }
    assert_eq!(unit(&break_battle.snapshot(), "enemy.casket").toughness, 0);
    assert_eq!(
        unit(&break_battle.snapshot(), "enemy.casket").speed_micros,
        base_speed,
        "Weakness Break must exit Moon Rage and restore base speed"
    );
    assert!(
        !break_battle
            .action_order()
            .iter()
            .any(|entry| entry.unit_id == "countdown:moon_rage"),
        "exiting Moon Rage on break must remove countdown:moon_rage"
    );
}

#[test]
fn howling_casket_enters_moon_rage_applies_terrified_to_fear_counterplay_and_breaks_out() {
    // Howling Casket (2033010, Lv80 base SPD 144.0, 2 actions/turn normal) + Flamespawn (Lv80 SPD 109.56):
    // Together they reach 4 enemy attacks before Arlan (SPD 48, ~208.3 AV), triggering Moon Rage (+30% SPD = 187.2,
    // 1 action/turn, countdown:moon_rage) and Skill04 (AoE + Terrified)!
    let base_speed = official_enemy_stats("2033010", 80).unwrap().speed_micros;
    let expected_rage_speed = base_speed * 13 / 10;

    // 1. Verify Moon Rage entry (+30% SPD, countdown on action bar), Terrified application, and Fear escalation vs counterplay.
    let escalate_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 48_000_000, 80_000, 100)],
        &[vec![
            enemy("enemy.casket", "2033010", 80),
            enemy("enemy.flame", "8001010", 80),
        ]],
        7,
        5,
    )
    .unwrap();
    let mut escalate = Battle::start(&escalate_plan, LogMode::Detailed);
    assert_eq!(
        unit(&escalate.snapshot(), "enemy.casket").speed_micros,
        expected_rage_speed,
        "Moon Rage must increase Howling Casket speed by +30%"
    );
    assert!(
        escalate
            .action_order()
            .iter()
            .any(|entry| entry.unit_id == "countdown:moon_rage"),
        "entering Moon Rage must place countdown:moon_rage on the action bar"
    );
    assert!(escalate.events().iter().any(|event| {
        event.kind == EventKind::StatusApplied(StatusKind::Terrified)
            && event.target_id.as_deref() == Some("ally.arlan")
    }));
    // Clone before Arlan acts to also verify counterplay!
    let mut counterplay = escalate.clone();

    // Branch A (no attack on Howling Casket): Arlan attacks Flamespawn instead -> Howling Casket Skill05 deals bonus Additional dmg,
    // and at Arlan's Turn 2 start Terrified escalates into Fear and skips Turn 2!
    escalate
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Basic,
            target_id: Some("enemy.flame".into()),
        })
        .unwrap();
    assert!(escalate.events().iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Damage {
                kind: DamageKind::Additional,
                amount,
                ..
            } if amount > 0
        ) && event.source_id.as_deref() == Some("enemy.casket")
    }));
    assert!(
        escalate.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::Fear)
                && event.target_id.as_deref() == Some("ally.arlan")
        }),
        "failing to attack Howling Casket before Turn 2 must escalate Terrified into Fear"
    );

    // Branch B (counterplay): Arlan Basic-attacks Howling Casket on Turn 1 -> Terrified is immediately cleansed and Fear never triggers!
    counterplay
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.arlan".into(),
            action: Action::Basic,
            target_id: Some("enemy.casket".into()),
        })
        .unwrap();
    assert!(counterplay.events().iter().any(|event| {
        event.kind == EventKind::StatusExpired(StatusKind::Terrified)
            && event.target_id.as_deref() == Some("ally.arlan")
    }));
    assert!(
        !counterplay.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::Fear)
                && event.target_id.as_deref() == Some("ally.arlan")
        }),
        "attacking Howling Casket must dispel Terrified and prevent Fear"
    );

    // 2. Weakness Break immediately exits Moon Rage, restores base speed, and clears moon_rage countdown!
    howling_casket_verify_break_exits_moon_rage(base_speed, expected_rage_speed);
}
