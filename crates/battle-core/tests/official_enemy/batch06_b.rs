//! Official enemy integration tests (batch06_b).

use super::batch06_a::*;
use star_rail_battle_core::{
    Action, Battle, Command, DamageKind, EventKind, LogMode, PreparedBattle, StatusKind,
};

#[test]
fn voidranger_distorter_locks_with_teammates_clears_on_skill02_or_death_and_skips_lock_when_solo() {
    // Case A: Solo 8012020 (0 teammates) skips Skill01 lock and fires 500% Quantum Skill02 directly (NO Entangled!).
    let solo_plan = PreparedBattle::official_encounter(
        &[
            herta("ally.a1", 50_000_000, 80_000, 1_000, 75),
            serval("ally.a2", 50_000_000, 80_000, 75),
        ],
        &[vec![enemy("enemy.distorter", "8012020", 80)]],
        11,
        3,
    )
    .unwrap();
    let solo_battle = Battle::start(&solo_plan, LogMode::Detailed);
    assert!(
        !solo_battle
            .events()
            .iter()
            .any(|event| event.kind == EventKind::StatusApplied(StatusKind::TargetLock)),
        "solo Distorter must not cast Skill01 lock when living_teammates == 0"
    );
    assert!(
        !solo_battle
            .events()
            .iter()
            .any(|event| event.kind == EventKind::StatusApplied(StatusKind::Entangled)),
        "4.7.0 Distorter Skill02 无影虚击 does not inflict Entanglement"
    );
    assert!(
        solo_battle.events().iter().any(|event| {
            event.source_id.as_deref() == Some("enemy.distorter")
                && matches!(
                    event.kind,
                    EventKind::Energy {
                        before_milli,
                        after_milli,
                    } if after_milli.saturating_sub(before_milli) == 15_000
                )
        }),
        "Skill02 无影虚击 must grant 15_000 energy"
    );

    // Case B: With a teammate and 2 allies: Turn 1 Skill01 locks -> Turn 2 Skill02 hits locked ally and clears lock.
    let pair_plan = PreparedBattle::official_encounter(
        &[
            herta("ally.a1", 35_000_000, 80_000, 1_000, 75),
            serval("ally.a2", 35_000_000, 80_000, 75),
        ],
        &[vec![
            enemy("enemy.distorter", "8012020", 80),
            enemy("enemy.baryon", "8011010", 80),
        ]],
        15,
        3,
    )
    .unwrap();
    let pair_battle = Battle::start(&pair_plan, LogMode::Detailed);
    let locked = pair_battle
        .events()
        .iter()
        .find_map(|event| {
            (event.source_id.as_deref() == Some("enemy.distorter")
                && event.kind == EventKind::StatusApplied(StatusKind::TargetLock))
            .then(|| event.target_id.clone())
            .flatten()
        })
        .expect("Distorter Turn 1 must apply TargetLock");
    assert!(
        pair_battle.events().iter().any(|event| {
            event.source_id.as_deref() == Some("enemy.distorter")
                && event.target_id.as_deref() == Some(locked.as_str())
                && event.kind == EventKind::StatusExpired(StatusKind::TargetLock)
        }),
        "Distorter Turn 2 Skill02 must clear its TargetLock after attacking"
    );

    // Case C: RemoveWhenCasterDead clears TargetLock immediately when Distorter dies.
    let kill_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.nuke", 100_000_000, 80_000, 90_000, 125),
            herta("ally.other", 90_000_000, 80_000, 1_000, 75),
        ],
        &[vec![
            enemy("enemy.distorter", "8012020", 80),
            enemy("enemy.baryon", "8011010", 80),
        ]],
        19,
        3,
    )
    .unwrap();
    let mut kill_battle = Battle::start(&kill_plan, LogMode::Detailed);
    let locked_on_open = kill_battle
        .events()
        .iter()
        .find_map(|event| {
            (event.source_id.as_deref() == Some("enemy.distorter")
                && event.kind == EventKind::StatusApplied(StatusKind::TargetLock))
            .then(|| event.target_id.clone())
            .flatten()
        })
        .expect("Distorter must lock before SPD 100 Arlan acts");
    let before_kill = kill_battle.events().len();
    kill_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.nuke".into(),
            action: Action::Basic,
            target_id: Some("enemy.distorter".into()),
        })
        .unwrap();
    assert_eq!(unit(&kill_battle.snapshot(), "enemy.distorter").hp, 0);
    assert!(
        kill_battle.events()[before_kill..].iter().any(|event| {
            event.source_id.as_deref() == Some("enemy.distorter")
                && event.target_id.as_deref() == Some(locked_on_open.as_str())
                && event.kind == EventKind::StatusExpired(StatusKind::TargetLock)
        }),
        "killing Distorter must immediately remove MMonster_AML_Minion03_00_Target"
    );
}

#[test]
fn voidranger_eliminator_3hit_cannon_applies_detonate_mark_overheats_and_detonates_on_subsequent_hits()
 {
    eliminator_part1_solo();
    eliminator_part2_cleanse();
    eliminator_part3_count();
}

fn eliminator_part1_solo() {
    // Part 1: Solo 8012030 vs slow ally:
    // Turn 1: Skill01 虚灼炮攻 (3 hits 33%/33%/34% of 400% Imaginary, SP 15) -> applies 起爆 (no self-detonate!) + 超负荷.
    // Turn 2: Skill02 热障阻塞 (clears 超负荷, 0 attacks).
    // Turn 3: Skill01 again -> triggers existing 起爆 (75% ATK Imaginary Additional DMG!) and refreshes 起爆.
    let plan = PreparedBattle::official_encounter(
        &[herta("ally.herta", 25_000_000, 80_000, 1_000, 75)],
        &[vec![enemy("enemy.elim", "8012030", 80)]],
        31,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    let attacks: Vec<_> = battle
        .events()
        .iter()
        .enumerate()
        .filter_map(|(idx, event)| {
            (event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.elim"))
            .then_some(idx)
        })
        .collect();
    assert_eq!(
        attacks.len(),
        2,
        "in 3 Eliminator turns (SPD 100 vs SPD 25), Turn 1 & Turn 3 attack while Turn 2 cools down via 热障阻塞"
    );
    let direct_total = eliminator_part1_turn1(&battle.events()[attacks[0]..attacks[1]]);
    eliminator_part1_turn3(&battle.events()[attacks[1]..], direct_total);
}

fn eliminator_part1_turn1(t1: &[star_rail_battle_core::Event]) -> u32 {
    // Turn 1: 3 direct hits, 15_000 energy, 0 additional damage, applies DetonateMark.
    let t1_direct: Vec<_> = t1
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.elim") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(t1_direct.len(), 3, "Skill01 must deal 3 projectile hits");
    assert_eq!(t1_direct[0], t1_direct[1], "hits 1 and 2 are both 33%");
    assert!(t1_direct[2] > t1_direct[0], "hit 3 (34%) exceeds hit 1");
    assert!(
        !t1.iter().any(|event| {
            matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    ..
                }
            )
        }),
        "applying 起爆 on hit 3 must not immediately self-detonate"
    );
    assert!(
        t1.iter().any(|event| {
            event.source_id.as_deref() == Some("enemy.elim")
                && event.kind == EventKind::StatusApplied(StatusKind::TargetLock)
        }),
        "Skill01 must apply 起爆 mark"
    );
    assert!(
        t1.iter().any(|event| {
            event.source_id.as_deref() == Some("enemy.elim")
                && matches!(
                    event.kind,
                    EventKind::Energy {
                        before_milli,
                        after_milli,
                    } if after_milli.saturating_sub(before_milli) == 15_000
                )
        }),
        "Skill01 must grant exact 15_000 energy"
    );
    t1_direct.iter().sum()
}

fn eliminator_part1_turn3(t3: &[star_rail_battle_core::Event], direct_total: u32) {
    // Turn 3: triggers 1 Imaginary Additional DMG (75% ATK) from existing 起爆!
    let t3_add: Vec<_> = t3
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Additional,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.elim") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        t3_add.len(),
        1,
        "attacking a target with 起爆 must trigger 1 instance of Imaginary Additional DMG"
    );
    let expected_add = u32::try_from(u64::from(direct_total) * 75 / 400).unwrap();
    assert!(
        t3_add[0].abs_diff(expected_add) <= 5,
        "起爆 Additional DMG (75% ATK) must match 75/400 of Skill01 total (direct={direct_total}, expected~{expected_add}, got={})",
        t3_add[0]
    );
}

fn eliminator_part2_cleanse() {
    // Part 2: Natasha cleanse removes 起爆 before a companion Baryon hits -> 0 Additional DMG!
    let cleanse_plan = PreparedBattle::official_encounter(
        &[natasha("ally.nat", 95_000_000, 80_000, true)],
        &[vec![
            enemy("enemy.elim", "8012030", 80), // SPD 100 acts before Natasha
            enemy("enemy.baryon", "8011010", 80), // SPD 83 acts after Natasha
        ]],
        37,
        3,
    )
    .unwrap();
    let mut cleanse_battle = Battle::start(&cleanse_plan, LogMode::Detailed);
    let before_cleanse = cleanse_battle.events().len();
    cleanse_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.nat".into(),
            action: Action::Skill,
            target_id: Some("ally.nat".into()),
        })
        .unwrap();
    let post_cleanse = &cleanse_battle.events()[before_cleanse..];
    assert!(
        post_cleanse.iter().any(|event| {
            event.target_id.as_deref() == Some("ally.nat")
                && event.kind == EventKind::StatusExpired(StatusKind::TargetLock)
        }),
        "Natasha cleanse must dispel 起爆"
    );
    assert!(
        post_cleanse.iter().any(|event| {
            event.source_id.as_deref() == Some("enemy.baryon")
                && event.kind == EventKind::EnemyAttack
        }),
        "Baryon must attack after Natasha's turn"
    );
    assert!(
        !post_cleanse.iter().any(|event| {
            matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    ..
                }
            )
        }),
        "cleansed 起爆 must not detonate when Baryon attacks"
    );
}

fn eliminator_part3_count() {
    // Part 3: 起爆 survives caster death (UseSnapshotEntity) and expires after 4 triggers (Count: 4).
    let count_plan = PreparedBattle::official_encounter(
        &[arlan("ally.arlan", 10_000_000, 80_000, 1_000, 125)],
        &[vec![
            enemy("enemy.elim", "8012030", 80),
            enemy("enemy.b1", "8011010", 80),
            enemy("enemy.b2", "8011010", 80),
            enemy("enemy.b3", "8011010", 80),
            enemy("enemy.b4", "8011010", 80),
        ]],
        41,
        3,
    )
    .unwrap();
    let count_battle = Battle::start(&count_plan, LogMode::Detailed);
    let first_mark_idx = count_battle
        .events()
        .iter()
        .position(|event| {
            event.source_id.as_deref() == Some("enemy.elim")
                && event.kind == EventKind::StatusApplied(StatusKind::TargetLock)
        })
        .expect("Eliminator must apply 起爆 on Turn 1");
    let first_expire_idx = count_battle.events()[first_mark_idx + 1..]
        .iter()
        .position(|event| {
            event.source_id.as_deref() == Some("enemy.elim")
                && event.kind == EventKind::StatusExpired(StatusKind::TargetLock)
        })
        .map(|offset| first_mark_idx + 1 + offset)
        .expect("起爆 must expire after 4 triggers");
    let detonations_before_expire = count_battle.events()[first_mark_idx..=first_expire_idx]
        .iter()
        .filter(|event| {
            event.source_id.as_deref() == Some("enemy.elim")
                && matches!(
                    event.kind,
                    EventKind::Damage {
                        kind: DamageKind::Additional,
                        ..
                    }
                )
        })
        .count();
    assert_eq!(
        detonations_before_expire, 4,
        "起爆 (Count: 4) must detonate exactly 4 times before expiring"
    );
}

#[test]
fn juvenile_sting_prefers_entangled_adds_extra_stack_and_deathrattle_explodes_with_stacking_vulnerability()
 {
    juvenile_sting_part1_active();
    juvenile_sting_part2_entangled();
    juvenile_sting_part3_first_death();
}

fn juvenile_sting_part1_active() {
    // Part 1: Active Skill01 角击 deals 2 equal Quantum hits (160% + 160% = 320%, SP 10).
    let active_plan = PreparedBattle::official_encounter(
        &[herta("ally.herta", 50_000_000, 40_000, 1_000, 75)],
        &[vec![enemy("enemy.sting", "8022030", 80)]],
        7,
        3,
    )
    .unwrap();
    let active_battle = Battle::start(&active_plan, LogMode::Detailed);
    let first_attack = active_battle
        .events()
        .iter()
        .position(|event| event.kind == EventKind::EnemyAttack)
        .expect("Sting must attack");
    let second_attack = active_battle.events()[first_attack + 1..]
        .iter()
        .position(|event| event.kind == EventKind::EnemyAttack)
        .map(|offset| first_attack + 1 + offset)
        .unwrap_or(active_battle.events().len());
    let sting_hits: Vec<_> = active_battle.events()[first_attack..second_attack]
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.sting") => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(sting_hits.len(), 2, "角击 must deal 2 equal Quantum hits");
    assert_eq!(sting_hits[0], sting_hits[1]);
    assert!(
        active_battle.events()[first_attack..second_attack]
            .iter()
            .any(|event| {
                event.source_id.as_deref() == Some("enemy.sting")
                    && matches!(
                        event.kind,
                        EventKind::Energy {
                            before_milli,
                            after_milli,
                        } if after_milli.saturating_sub(before_milli) == 10_000
                    )
            }),
        "角击 must grant exact 10_000 energy"
    );
}

fn juvenile_sting_part2_entangled() {
    // Part 2: Entanglement priority + extra stack:
    // Trampler (8013010) inflicts Entanglement on Turn 2 Action 1 (1 stack) + Blast (2 stacks);
    // Herta (SPD 79) immediately eliminates Trampler right after Turn 2 so ONLY the partner hits once
    // before the entangled ally's turn starts:
    // - Partner 8022030 (Sting, SPD 118) adds +2 stacks (1 normal + 1 extra) -> 4 stacks total!
    // - Partner 8002010 (Weaver, SPD 120) adds +1 stack -> 3 stacks total!
    let run_with_partner = |partner_id: &str| {
        let plan = PreparedBattle::official_encounter(
            &[
                arlan("ally.a1", 150_000_000, 80_000, 1_000, 500),
                herta("ally.nuke", 79_000_000, 80_000, 90_000, 100),
            ],
            &[vec![
                enemy("enemy.trampler", "8013010", 80),
                enemy("enemy.partner", partner_id, 80),
            ]],
            11,
            3,
        )
        .unwrap();
        let mut battle = Battle::start(&plan, LogMode::Detailed);
        let mut step = 0;
        while !battle
            .events()
            .iter()
            .any(|event| event.kind == EventKind::StatusExpired(StatusKind::Entangled))
            && step < 6
        {
            let actor = battle.ordinary_actor().unwrap().to_owned();
            let target = if unit(&battle.snapshot(), "enemy.trampler").hp > 0 {
                "enemy.trampler"
            } else {
                "enemy.partner"
            };
            battle
                .apply(&Command {
                    decision_index: step,
                    actor_id: actor,
                    action: Action::Basic,
                    target_id: Some(target.into()),
                })
                .unwrap();
            step += 1;
        }
        let entangled_idx = battle
            .events()
            .iter()
            .position(|event| event.kind == EventKind::StatusApplied(StatusKind::Entangled))
            .expect("Trampler must inflict Entanglement");
        let entangled_target = battle.events()[entangled_idx]
            .target_id
            .clone()
            .expect("entangled target");
        let partner_hit_target = battle.events()[entangled_idx..]
            .iter()
            .find_map(|event| {
                (event.source_id.as_deref() == Some("enemy.partner")
                    && event.kind == EventKind::EnemyAttack)
                    .then(|| event.target_id.clone())
                    .flatten()
            })
            .expect("partner must attack after Entanglement");
        let entangle_detonation = battle.events()[entangled_idx..]
            .iter()
            .find_map(|event| match event.kind {
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    amount,
                    ..
                } if event.target_id.as_deref() == Some(entangled_target.as_str()) => Some(amount),
                _ => None,
            })
            .expect("Entanglement must detonate at ally turn start");
        (entangled_target, partner_hit_target, entangle_detonation)
    };
    let (entangled_target, sting_target, sting_detonation) = run_with_partner("8022030");
    let (_, _, weaver_detonation) = run_with_partner("8002010");
    assert_eq!(
        sting_target, entangled_target,
        "Juvenile Sting must prioritize attacking the Entangled ally"
    );
    let expected_4_vs_3 = u32::try_from(u64::from(weaver_detonation) * 4 / 3).unwrap();
    assert!(
        sting_detonation.abs_diff(expected_4_vs_3) <= 5,
        "Juvenile Sting extra Entanglement stack must raise detonation from 3 stacks to 4 stacks (Sting={sting_detonation}, Weaver={weaver_detonation}, expected~{expected_4_vs_3})"
    );
}

fn juvenile_sting_part3_first_death() {
    // Part 3: Deathrattle 蚀亡语 explodes on all enemy teammates:
    // 60% Sting Max HP Quantum + 10 Quantum Toughness + stacking +10% Vulnerability (max 10, 3t).
    let boom_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.nuke1", 250_000_000, 50_000, 90_000, 125),
            serval("ally.probe", 240_000_000, 50_000, 75),
        ],
        &[vec![
            enemy("enemy.sting1", "8022030", 80),
            enemy("enemy.sting2", "8022030", 80),
            enemy("enemy.weaver", "8002010", 80), // Quantum-weak, 20 toughness -> 10 after 1st, 0 (broken!) after 2nd!
            enemy("enemy.distorter", "8012020", 80), // Wind/Imaginary-weak (NOT Quantum or Thunder), 20 toughness -> keeps 20 toughness!
        ]],
        5,
        5,
    )
    .unwrap();
    let mut boom = Battle::start(&boom_plan, LogMode::Detailed);
    let weaver_hp_0 = unit(&boom.snapshot(), "enemy.weaver").hp;
    let distorter_hp_0 = unit(&boom.snapshot(), "enemy.distorter").hp;

    // 1. Kill sting1 with ally.nuke1.
    boom.apply(&Command {
        decision_index: 0,
        actor_id: "ally.nuke1".into(),
        action: Action::Basic,
        target_id: Some("enemy.sting1".into()),
    })
    .unwrap();
    let snap_after_1 = boom.snapshot();
    assert_eq!(unit(&snap_after_1, "enemy.sting1").hp, 0);
    assert!(
        unit(&snap_after_1, "enemy.weaver").hp < weaver_hp_0,
        "蚀亡语 must damage enemy teammate Weaver"
    );
    assert!(
        unit(&snap_after_1, "enemy.distorter").hp < distorter_hp_0,
        "蚀亡语 must damage enemy teammate Distorter"
    );
    assert_eq!(
        unit(&snap_after_1, "enemy.weaver").toughness,
        10,
        "1st 蚀亡语 must deal 10 Quantum toughness to Quantum-weak Weaver (20 -> 10)"
    );
    assert_eq!(
        unit(&snap_after_1, "enemy.distorter").toughness,
        20,
        "蚀亡语 Quantum toughness must not reduce non-Quantum-weak Distorter toughness"
    );

    // 2. Measure Serval Basic damage on Distorter with 1 stack (+10% Vulnerability).
    let before_probe1 = boom.events().len();
    boom.apply(&Command {
        decision_index: 1,
        actor_id: "ally.probe".into(),
        action: Action::Basic,
        target_id: Some("enemy.distorter".into()),
    })
    .unwrap();
    let dmg_1_stack = boom.events()[before_probe1..]
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("ally.probe")
                && event.target_id.as_deref() == Some("enemy.distorter") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .expect("probe hit after 1st sting death");
    juvenile_sting_part3_second_death(boom, dmg_1_stack);
}

fn juvenile_sting_part3_second_death(mut boom: Battle, dmg_1_stack: u32) {
    // 3. Kill sting2 with ally.nuke1 -> breaks Weaver (10 -> 0) and stacks Vulnerability to 2 stacks (+20%) on Distorter!
    let mut step = 2;
    while boom.ordinary_actor() != Some("ally.nuke1") {
        let actor = boom.ordinary_actor().unwrap().to_owned();
        boom.apply(&Command {
            decision_index: step,
            actor_id: actor,
            action: Action::Basic,
            target_id: Some("enemy.weaver".into()),
        })
        .unwrap();
        step += 1;
    }
    boom.apply(&Command {
        decision_index: step,
        actor_id: "ally.nuke1".into(),
        action: Action::Basic,
        target_id: Some("enemy.sting2".into()),
    })
    .unwrap();
    step += 1;
    let snap_after_2 = boom.snapshot();
    assert_eq!(unit(&snap_after_2, "enemy.sting2").hp, 0);
    assert_eq!(
        unit(&snap_after_2, "enemy.weaver").toughness,
        0,
        "2nd 蚀亡语 must break Quantum-weak Weaver (10 -> 0)"
    );

    // 4. Measure Serval Basic damage on Distorter with 2 stacks (+20% Vulnerability > +10% Vulnerability).
    let before_probe2 = boom.events().len();
    boom.apply(&Command {
        decision_index: step,
        actor_id: "ally.probe".into(),
        action: Action::Basic,
        target_id: Some("enemy.distorter".into()),
    })
    .unwrap();
    let dmg_2_stacks = boom.events()[before_probe2..]
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("ally.probe")
                && event.target_id.as_deref() == Some("enemy.distorter") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .expect("probe hit after 2nd sting death");
    let expected_2_stacks = u32::try_from(u64::from(dmg_1_stack) * 12_000 / 11_000).unwrap();
    assert!(
        dmg_2_stacks.abs_diff(expected_2_stacks) <= 5,
        "2nd 蚀亡语 must stack Vulnerability from +10% to +20% (1-stack={dmg_1_stack}, 2-stack={dmg_2_stacks}, expected~{expected_2_stacks})"
    );
}
