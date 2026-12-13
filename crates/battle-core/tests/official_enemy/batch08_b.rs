//! Official enemy integration tests (batch08_b).

use super::batch08_a::*;
use star_rail_battle_core::{
    Battle, DamageKind, EventKind, LogMode, Outcome, PreparedBattle, StatusKind,
};

#[test]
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

    assert_sweet_gorilla_shield_bounce_cycle(&mut b_shield);
}

fn step_sweet_gorilla_turn(b_shield: &mut Battle, saw_toughness_protected: &mut bool) {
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
            act_skill(b_shield, "ally.march", Some(&unshielded));
        } else {
            act_basic(b_shield, "ally.march", "enemy.ape");
        }
    } else if charging && !*saw_toughness_protected {
        let ape_t_before = snap
            .units
            .iter()
            .find(|u| u.unit_id == "enemy.ape")
            .unwrap()
            .toughness;
        act_basic(b_shield, "ally.hook", "enemy.ape");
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
        *saw_toughness_protected = true;
    } else {
        act_basic(b_shield, "ally.hook", "enemy.ape");
    }
}

fn assert_sweet_gorilla_shield_bounce_cycle(b_shield: &mut Battle) {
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
        step_sweet_gorilla_turn(b_shield, &mut saw_toughness_protected);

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
